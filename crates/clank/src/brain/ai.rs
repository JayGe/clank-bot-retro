use crate::Plain;
use crate::brain::memory::{Role, Turn};
use crate::config::{Config, Key, Provider};
use crate::{speech, store};
use anyhow::Result;
use base64::{Engine, prelude::BASE64_STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::time::Duration;

const GUEST_RULES: &str = "Your words are spoken aloud by a small desk robot, so answer in one to three short sentences \
of plain speech, with no lists, markdown, links or emoji.";

pub trait Ai: Send + Sync {
    fn model(&self) -> &str;
    fn ask(&self, system: &str, turns: &[Turn], photo: Option<&[u8]>) -> Result<String>;
}

fn post(url: &str, headers: &[(&str, &str)], body: &Value) -> Result<Value> {
    let mut request =
        ureq::post(url).config().timeout_global(Some(Duration::from_secs(60))).http_status_as_error(false).build();
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let mut answer = request.send_json(body).map_err(|problem| {
        eprintln!("AI: {problem}");
        Plain::error("I can't reach my AI. Is the internet working?")
    })?;
    match answer.status().as_u16() {
        200 => Ok(answer.body_mut().read_json()?),
        401 | 403 => Err(Plain::error("My AI key was not accepted.")),
        429 => Err(Plain::error("My AI account is out of credit or too busy.")),
        other => anyhow::bail!("the AI answered with status {other}"),
    }
}

fn messages(turns: &[Turn], picture: Option<Value>, text_type: &str) -> Vec<Value> {
    let mut messages: Vec<Value> = turns.iter().map(|turn| json!(turn)).collect();
    if let (Some(picture), Some(last)) = (picture, messages.last_mut()) {
        last["content"] = json!([picture, {"type": text_type, "text": last["content"]}]);
    }
    messages
}

struct Responses {
    url: &'static str,
    key: Key,
    model: String,
    effort: &'static str,
}

impl Responses {
    fn body(&self, system: &str, turns: &[Turn], photo: Option<&[u8]>) -> Value {
        let picture = photo.map(|photo| {
            let data = BASE64_STANDARD.encode(photo);
            json!({"type": "input_image", "image_url": format!("data:image/jpeg;base64,{data}")})
        });
        json!({
            "model": self.model, "instructions": system, "input": messages(turns, picture, "input_text"),
            "store": false, "reasoning": {"effort": self.effort},
        })
    }
}

fn joined(parts: &Value) -> String {
    let parts = parts.as_array().into_iter().flatten();
    parts.filter_map(|part| part["text"].as_str()).collect()
}

fn last_message(answer: &Value) -> String {
    let mut items = answer["output"].as_array().into_iter().flatten();
    items.rfind(|item| item["type"] == "message").map(|item| joined(&item["content"])).unwrap_or_default()
}

impl Ai for Responses {
    fn model(&self) -> &str {
        &self.model
    }

    fn ask(&self, system: &str, turns: &[Turn], photo: Option<&[u8]>) -> Result<String> {
        let key = self.key.bearer();
        Ok(last_message(&post(self.url, &[("Authorization", &key)], &self.body(system, turns, photo))?))
    }
}

struct Claude {
    key: Key,
    model: String,
}

impl Ai for Claude {
    fn model(&self) -> &str {
        &self.model
    }

    fn ask(&self, system: &str, turns: &[Turn], photo: Option<&[u8]>) -> Result<String> {
        let picture = photo.map(|photo| {
            let source = json!({"type": "base64", "media_type": "image/jpeg", "data": BASE64_STANDARD.encode(photo)});
            json!({"type": "image", "source": source})
        });
        let messages = messages(turns, picture, "text");
        let body = json!({"model": self.model, "max_tokens": 1024, "system": system, "messages": messages});
        let headers = [("x-api-key", self.key.reveal()), ("anthropic-version", "2023-06-01")];
        Ok(joined(&post("https://api.anthropic.com/v1/messages", &headers, &body)?["content"]))
    }
}

struct Demo;

impl Ai for Demo {
    fn model(&self) -> &str {
        "a demo with no AI connected"
    }

    fn ask(&self, _: &str, turns: &[Turn], photo: Option<&[u8]>) -> Result<String> {
        let said = turns.last().map_or("", |turn| turn.content.as_str());
        let wants_eyes =
            ["look", "what is this", "what's this"].iter().any(|words| said.to_lowercase().contains(words));
        Ok(match (photo, wants_eyes) {
            (Some(_), _) => "[surprised] I took a photo, but I need an AI key to tell you what it shows.".into(),
            (None, true) => "[look]".into(),
            (None, false) => format!("[happy] I heard you say: \"{said}\". Add an AI key and I can really answer."),
        })
    }
}

struct OwnServer {
    url: String,
    key: Option<Key>,
    model: String,
}

impl Ai for OwnServer {
    fn model(&self) -> &str {
        &self.model
    }

    fn ask(&self, system: &str, turns: &[Turn], photo: Option<&[u8]>) -> Result<String> {
        let picture = photo.map(|photo| {
            let data = BASE64_STANDARD.encode(photo);
            json!({"type": "image_url", "image_url": {"url": format!("data:image/jpeg;base64,{data}")}})
        });
        let mut all = vec![json!({"role": "system", "content": system})];
        all.extend(messages(turns, picture, "text"));
        let key = self.key.as_ref().map(Key::bearer);
        let headers: Vec<_> = key.iter().map(|key| ("Authorization", key.as_str())).collect();
        let url = format!("{}/chat/completions", self.url.trim_end_matches('/'));
        let answer = post(&url, &headers, &json!({"model": self.model, "messages": all}))?;
        Ok(without_thoughts(answer["choices"][0]["message"]["content"].as_str().unwrap_or_default()).into())
    }
}

fn connect(config: &Config, provider: &Provider) -> Option<Box<dyn Ai>> {
    let chosen = config.model.clone().filter(|_| *provider == config.provider);
    let model = |usual: &str| chosen.clone().unwrap_or_else(|| usual.into());
    Some(match provider {
        Provider::Grok => Box::new(Responses {
            url: "https://api.x.ai/v1/responses",
            key: config.grok_key.clone()?,
            model: model("grok-4.3"),
            effort: if chosen.is_some() { "low" } else { "none" },
        }),
        Provider::OpenAi => Box::new(Responses {
            url: "https://api.openai.com/v1/responses",
            key: config.openai_key.clone()?,
            model: model("gpt-6-luna"),
            effort: "low",
        }),
        Provider::Claude => Box::new(Claude { key: config.claude_key.clone()?, model: model("claude-haiku-5-5") }),
        Provider::Own => {
            let own = config.own.clone()?;
            Box::new(OwnServer { url: own.url, key: own.key, model: model(&own.model) })
        }
        Provider::Demo => Box::new(Demo),
    })
}

pub struct Choice {
    pub name: String,
    pub ai: Box<dyn Ai>,
}

#[derive(Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    chosen: String,
    instead_of: String,
}

pub struct Ais {
    all: Vec<Choice>,
    usual: String,
    saved: Saved,
    path: PathBuf,
}

fn simple(name: &str) -> String {
    name.chars().filter(|letter| letter.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn usual_name(wanted: &str) -> &str {
    match wanted {
        "openai" | "gpt" => "chatgpt",
        "anthropic" => "claude",
        "xai" => "grok",
        other => other,
    }
}

fn is_ready(choice: &Choice) -> Result<String> {
    choice.ai.ask("Answer with one word.", &[Turn::new(Role::User, "Ready?")], None)
}

fn without_thoughts(answer: &str) -> &str {
    match answer.rsplit_once("</think>") {
        Some((_, said)) => said.trim_start(),
        None if answer.trim_start().starts_with("<think>") => "",
        None => answer,
    }
}

impl Ais {
    pub fn open(all: Vec<Choice>, path: PathBuf) -> Result<Self> {
        let usual = all.first().map(|choice| choice.name.clone()).unwrap_or_default();
        Ok(Self { all, usual, saved: store::load(&path)?, path })
    }

    pub fn from_config(config: &Config) -> Result<Self> {
        let others = [Provider::Grok, Provider::OpenAi, Provider::Claude, Provider::Own];
        let others = others.into_iter().filter(|provider| *provider != config.provider);
        let all = std::iter::once(config.provider).chain(others);
        let connected = all.filter_map(|one| Some(Choice { name: config.ai_name(one), ai: connect(config, &one)? }));
        Self::open(connected.collect(), config.data("ai.json"))
    }

    pub fn now(&self) -> Result<&Choice> {
        let chosen = self.all.iter().find(|one| self.saved.instead_of == self.usual && one.name == self.saved.chosen);
        chosen.or(self.all.first()).ok_or_else(|| Plain::error("I have no AI yet. Add a key to my settings."))
    }

    pub fn first_answer(&self, ask: impl Fn(&Choice) -> Result<String>) -> Result<String> {
        let now = self.now()?;
        let mut answer = ask(now);
        for other in self.all.iter().filter(|other| other.name != now.name) {
            let Err(problem) = &answer else { break };
            eprintln!("{} can't answer ({problem}), so {} is asked.", now.name, other.name);
            answer = ask(other).or(answer);
        }
        answer
    }

    pub fn find(&self, name: &str) -> Option<&Choice> {
        let wanted = simple(name);
        let named = |wanted: &str| self.all.iter().find(|choice| !wanted.is_empty() && simple(&choice.name) == wanted);
        named(&wanted).or_else(|| named(usual_name(&wanted)))
    }

    pub fn names(&self) -> String {
        self.all.iter().map(|choice| choice.name.as_str()).collect::<Vec<_>>().join(", ")
    }

    pub fn switch(&mut self, name: &str) -> Result<()> {
        let choice = self.known(name)?;
        let chosen = choice.name.clone();
        if let Err(problem) = is_ready(choice) {
            return Err(Plain::error(format!("But {chosen} doesn't work right now, so I'm not switching. {problem}")));
        }
        let saved = Saved { chosen, instead_of: self.usual.clone() };
        store::update(&self.path, &mut self.saved, |now| *now = saved)
    }

    fn known(&self, name: &str) -> Result<&Choice> {
        self.find(name).ok_or_else(|| Plain::error(format!("I can't reach {name}. I can use: {}.", self.names())))
    }

    pub fn guest(&self, name: &str, talk: &[Turn]) -> Result<String> {
        let choice = self.known(name)?;
        let words = speech::plain(&choice.ai.ask(GUEST_RULES, talk, None)?);
        if words.is_empty() { Err(Plain::error(format!("{} had nothing to say.", choice.name))) } else { Ok(words) }
    }

    pub fn try_all(&self) -> Vec<(String, Result<String>)> {
        let ask = |choice: &Choice| {
            (choice.name.clone(), is_ready(choice).map(|_| format!("{} answered", choice.ai.model())))
        };
        self.all.iter().map(ask).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_and_answers_have_the_right_shape() {
        let grok = Responses { url: "", key: Key::new("k"), model: "m".into(), effort: "none" };
        let body = grok.body("s", &[Turn::new(Role::User, "what?")], Some(&[1]));
        assert_eq!(body["store"], false);
        assert_eq!(body["input"][0]["role"], "user");
        assert_eq!(body["input"][0]["content"][0]["type"], "input_image");
        assert_eq!(body["input"][0]["content"][1]["text"], "what?");
        let answer = json!({"output": [{"type": "message", "content": [{"text": "Draft."}]}, {"type": "reasoning"},
            {"type": "message", "content": [{"text": "Fi"}, {"text": "nal."}]}]});
        assert_eq!(last_message(&answer), "Final.");
    }

    #[test]
    fn your_own_server_is_asked_in_the_usual_way() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/v1/", listener.local_addr().unwrap());
        let served = std::thread::spawn(move || {
            use std::io::{Read, Write};
            let (mut stream, _) = listener.accept().unwrap();
            let mut asked = String::new();
            let whole = |asked: &str| {
                let count = |sign: char| asked.matches(sign).count();
                count('{') > 0 && count('{') == count('}')
            };
            while !whole(&asked) {
                let mut some = [0; 2048];
                let read = stream.read(&mut some).unwrap();
                asked += std::str::from_utf8(&some[..read]).unwrap();
            }
            let answer = r#"{"choices":[{"message":{"content":"<think>No [off] here.</think>[happy] Hi."}}]}"#;
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{answer}", answer.len()).unwrap();
            asked
        });
        let own = OwnServer { url, key: None, model: "llama".into() };
        assert_eq!(own.ask("s", &[Turn::new(Role::User, "hi")], None).unwrap(), "[happy] Hi.");
        let asked = served.join().unwrap();
        assert!(asked.starts_with("POST /v1/chat/completions ") && !asked.to_lowercase().contains("authorization"));
        let body: Value = serde_json::from_str(&asked[asked.find('{').unwrap()..]).unwrap();
        let messages = json!([{"role": "system", "content": "s"}, {"role": "user", "content": "hi"}]);
        assert_eq!(body, json!({"model": "llama", "messages": messages}));
    }
}
