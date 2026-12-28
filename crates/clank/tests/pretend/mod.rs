use anyhow::{Context, Result, ensure};
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use axum::{Json, Router};
use serde_json::{Value, json};
use std::sync::Arc;

pub struct PretendBot {
    pub key: String,
    pub clank: String,
    pub clank_key: String,
}

impl PretendBot {
    fn call(&self, method: &str, params: &Value) -> Result<Value> {
        let mut answer = ureq::post(format!("{}/mcp", self.clank))
            .header("Authorization", format!("Bearer {}", self.clank_key))
            .header("Accept", "application/json, text/event-stream")
            .send_json(json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}))?;
        Ok(answer.body_mut().read_json()?)
    }

    fn tool(&self, name: &str, job: &Value, words: &str) -> Result<()> {
        let answer = self.call("tools/call", &json!({"name": name, "arguments": {"job": job, "words": words}}))?;
        println!("{name}: {words} -> {}", answer["result"]["content"][0]["text"]);
        Ok(())
    }

    fn work(&self, request: &Value) -> Result<()> {
        let client = json!({"name": "pretend", "version": "1"});
        let hello = json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": client});
        let version = &self.call("initialize", &hello)?["result"]["protocolVersion"];
        ensure!(version == "2025-06-18", "Clank speaks {version}");
        let tools = self.call("tools/list", &json!({}))?["result"]["tools"].to_string();
        let how = request["how_to_answer"].as_str().context("no how_to_answer")?;
        for tool in ["update_job", "ask_about_job", "answer_job"] {
            ensure!(how.contains(tool) && tools.contains(tool), "{tool} is not explained or not offered");
        }
        let (job, task) = (&request["job"], request["task"].as_str().context("no task")?);
        if let Some(reply) = request["their_reply"].as_str() {
            self.tool("answer_job", job, &format!("Lunch is booked for {reply}."))
        } else if task.contains("unch") {
            self.tool("update_job", job, "finding a table")?;
            self.tool("ask_about_job", job, "Noon or one o'clock?")
        } else {
            self.tool("answer_job", job, "Hello from your pretend Bot.")
        }
    }

    pub fn routes(self) -> Router {
        Router::new().route("/routine", post(accept)).with_state(Arc::new(self))
    }
}

async fn accept(State(bot): State<Arc<PretendBot>>, headers: HeaderMap, Json(request): Json<Value>) -> StatusCode {
    if headers.get("authorization").is_none_or(|given| given != &format!("Bearer {}", bot.key)) {
        return StatusCode::UNAUTHORIZED;
    }
    std::thread::spawn(move || {
        if let Err(problem) = bot.work(&request) {
            eprintln!("The pretend Bot had a problem: {problem:#}");
        }
    });
    StatusCode::OK
}
