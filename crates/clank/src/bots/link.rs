use crate::bots::Status;
use crate::faults::Step;
use crate::robot::Shared;
use crate::state::Sender;
use anyhow::Result;
use axum::extract::{Request, State};
use axum::http::{StatusCode, header::AUTHORIZATION, header::HOST, header::ORIGIN};
use axum::middleware::{Next, from_fn, from_fn_with_state};
use axum::response::Response;
use axum::routing::post;
use axum::{Json, Router};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::transport::streamable_http_server::session::never::NeverSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use rmcp::{ServerHandler, tool, tool_handler, tool_router};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use subtle::ConstantTimeEq;

const UNKNOWN_JOB: &str = "Clank is not waiting for that job, so nothing was shown.";
const FULL: &str = "Too many messages are waiting, so this one was not shown.";
const NOT_SAVED: &str = "Clank could not save that. Try again.";

#[derive(Deserialize, JsonSchema)]
struct JobNews {
    #[schemars(description = "The job id from the request Clank sent")]
    job: String,
    #[schemars(description = "Short, plain words to be read aloud")]
    words: String,
}

#[derive(Serialize, Deserialize, JsonSchema)]
pub struct Note {
    pub title: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    #[schemars(description = "Read it aloud. Only if it matters right now")]
    pub aloud: bool,
}

#[derive(Clone)]
struct Tools {
    robot: Arc<Shared>,
}

impl Tools {
    fn change(&self, job: &str, status: Status, done: &str) -> String {
        match self.robot.job_changed(job, status) {
            Ok(true) => done.into(),
            Ok(false) => UNKNOWN_JOB.into(),
            Err(problem) => {
                self.robot.faults.failed(Step::Memory, &problem);
                NOT_SAVED.into()
            }
        }
    }
}

fn brief(words: &str) -> String {
    words.chars().take(600).collect()
}

#[tool_router]
impl Tools {
    #[tool(description = "Finish a job Clank sent you. Clank shows the answer and says it aloud.")]
    async fn answer_job(&self, Parameters(news): Parameters<JobNews>) -> String {
        self.change(&news.job, Status::Done(brief(&news.words)), "Clank will say it.")
    }

    #[tool(description = "Ask the person something you need for a job. Their reply arrives as a new request.")]
    async fn ask_about_job(&self, Parameters(news): Parameters<JobNews>) -> String {
        self.change(&news.job, Status::Asking(brief(&news.words)), "Clank will ask. End this run now.")
    }

    #[tool(description = "Show quiet progress on a job, in a few words.")]
    async fn update_job(&self, Parameters(news): Parameters<JobNews>) -> String {
        self.change(&news.job, Status::Working(brief(&news.words)), "Shown.")
    }

    #[tool(description = "Show a short notification on Clank's screen.")]
    async fn show_card(&self, Parameters(card): Parameters<Note>) -> String {
        let shown = self.robot.card(Sender::Bot, &card.title, &card.text, card.aloud);
        if shown { "Clank will show it.".into() } else { FULL.into() }
    }

    #[tool(description = "See what Clank is doing and how many jobs are open.")]
    async fn status(&self) -> String {
        let view = self.robot.view();
        serde_json::json!({"doing": view.phase.word(), "muted": view.muted, "open_jobs": self.robot.bots.open_jobs().len()})
            .to_string()
    }
}

#[tool_handler]
impl ServerHandler for Tools {}

async fn needs_key(State(key): State<Arc<str>>, request: Request, next: Next) -> Result<Response, StatusCode> {
    let given = request.headers().get(AUTHORIZATION).map_or(&[][..], |value| value.as_bytes());
    let allowed = bool::from(given.ct_eq(format!("Bearer {key}").as_bytes()));
    if allowed { Ok(next.run(request).await) } else { Err(StatusCode::UNAUTHORIZED) }
}

pub fn for_bots(robot: Arc<Shared>, key: &str) -> Router {
    behind_a_key(Tools { robot }, key)
}

pub fn behind_a_key<T: ServerHandler + Clone + Sync>(tools: T, key: &str) -> Router {
    let config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .disable_allowed_hosts();
    let service =
        StreamableHttpService::new(move || Ok(tools.clone()), Arc::new(NeverSessionManager::default()), config);
    Router::new().nest_service("/mcp", service).layer(from_fn_with_state(Arc::<str>::from(key), needs_key))
}

async fn notify(State(robot): State<Arc<Shared>>, Json(card): Json<Note>) -> StatusCode {
    let shown = robot.card(Sender::App, &card.title, &card.text, card.aloud);
    if shown { StatusCode::NO_CONTENT } else { StatusCode::TOO_MANY_REQUESTS }
}

async fn no_web_pages(request: Request, next: Next) -> Result<Response, StatusCode> {
    let host = request.headers().get(HOST).and_then(|host| host.to_str().ok()).unwrap_or_default();
    let host = host.rsplit_once(':').map_or(host, |(name, _)| name);
    let local = matches!(host, "127.0.0.1" | "localhost") && !request.headers().contains_key(ORIGIN);
    if local { Ok(next.run(request).await) } else { Err(StatusCode::FORBIDDEN) }
}

pub fn for_this_computer(robot: Arc<Shared>) -> Router {
    Router::new().route("/notify", post(notify)).with_state(robot).layer(from_fn(no_web_pages))
}

pub struct Door {
    port: u16,
    routes: Router,
    whole_home: bool,
}

impl Door {
    pub fn private(port: u16, routes: Router) -> Self {
        Self { port, routes, whole_home: false }
    }

    pub fn for_the_home(port: u16, routes: Router) -> Self {
        Self { port, routes, whole_home: true }
    }
}

pub fn serve(doors: Vec<Door>) -> Result<tokio::runtime::Runtime> {
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build()?;
    for Door { port, routes, whole_home } in doors {
        let place = if whole_home { "0.0.0.0" } else { "127.0.0.1" };
        let listener = runtime
            .block_on(tokio::net::TcpListener::bind((place, port)))
            .map_err(|problem| anyhow::anyhow!("port {port} is busy. Is Clank already running? ({problem})"))?;
        runtime.spawn(async move { axum::serve(listener, routes).await });
    }
    Ok(runtime)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::robot::Event;
    use crate::robot::tests::robot;
    use serde_json::{Value, json};
    use std::sync::atomic::{AtomicU16, Ordering};

    pub fn free_port() -> u16 {
        static NEXT: AtomicU16 = AtomicU16::new(20_000);
        let mut ports = std::iter::repeat_with(|| NEXT.fetch_add(1, Ordering::Relaxed));
        ports.find(|port| std::net::TcpListener::bind(("127.0.0.1", *port)).is_ok()).unwrap()
    }

    fn call(port: u16, key: &str, method: &str, params: Value) -> (u16, Value) {
        let body = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
        let request = ureq::post(format!("http://127.0.0.1:{port}/mcp"));
        let mut answer = request
            .config()
            .http_status_as_error(false)
            .build()
            .header("Authorization", format!("Bearer {key}"))
            .header("Accept", "application/json, text/event-stream")
            .header("Host", "x.trycloudflare.com")
            .send_json(&body)
            .unwrap();
        (answer.status().as_u16(), answer.body_mut().read_json().unwrap_or(Value::Null))
    }

    #[test]
    fn bots_need_the_key_and_a_real_job() {
        let folder = tempfile::tempdir().unwrap();
        let (clank, events, _, _) = robot(&folder, "");
        clank.shared.bots.send("finance", "spending?").unwrap();
        let id = clank.shared.bots.open_jobs()[0].id.clone();
        let port = free_port();
        let _server = serve(vec![Door::private(port, for_bots(clank.shared.clone(), "secret"))]).unwrap();
        assert_eq!(call(port, "wrong", "tools/list", json!({})).0, 401);
        let tools = call(port, "secret", "tools/list", json!({})).1;
        let mut names: Vec<_> = tools["result"]["tools"].as_array().unwrap().iter().map(|t| &t["name"]).collect();
        names.sort_by_key(|name| name.to_string());
        assert_eq!(json!(names), json!(["answer_job", "ask_about_job", "show_card", "status", "update_job"]));
        let answer = |job: &str| {
            let arguments = json!({"job": job, "words": "Forty dollars."});
            let said = call(port, "secret", "tools/call", json!({"name": "answer_job", "arguments": arguments})).1;
            said["result"]["content"][0]["text"].as_str().unwrap().to_owned()
        };
        assert_eq!(answer("made-up"), UNKNOWN_JOB);
        let status = call(port, "secret", "tools/call", json!({"name": "status", "arguments": {}})).1.to_string();
        assert!(status.contains("open_jobs") && !status.contains(&id) && !status.contains("spending"), "{status}");
        assert!(events.try_recv().is_err());
        assert_eq!(answer(&id), "Clank will say it.");
        assert!(
            matches!(events.try_recv(), Ok(Event::Card { card, aloud: true, job: Some(_) }) if card.title == "Finance" && card.from == Sender::Bot)
        );
    }

    #[test]
    fn a_web_page_cannot_post_a_notification() {
        let folder = tempfile::tempdir().unwrap();
        let (clank, events, _, _) = robot(&folder, "");
        let port = free_port();
        let _server = serve(vec![Door::private(port, for_this_computer(clank.shared.clone()))]).unwrap();
        let url = format!("http://127.0.0.1:{port}/notify");
        assert!(ureq::post(&url).content_type("text/plain").send("{\"title\":\"x\"}").is_err());
        assert!(events.try_recv().is_err());
        for (header, value) in [("Host", "evil.example:8765"), ("Origin", "http://evil.example")] {
            assert!(ureq::post(&url).header(header, value).send_json(json!({"title": "Your bank"})).is_err());
        }
        assert!(events.try_recv().is_err());
        ureq::post(&url).send_json(json!({"title": "Tea"})).unwrap();
        assert!(
            matches!(events.try_recv(), Ok(Event::Card { card, aloud: false, job: None }) if card.from == Sender::App)
        );
    }
}
