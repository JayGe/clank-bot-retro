#![cfg(test)]

use anyhow::Result;
use clank::audio::ears::Ears;
use clank::audio::sound::Meter;
use clank::audio::voice::Voice;
use clank::bots::link;
use clank::bots::{Bots, NewLink, Web};
use clank::brain::Brain;
use clank::brain::ai::{Ai, Ais, Choice};
use clank::brain::memory::Turn;
use clank::character::Character;
use clank::config::{Config, Settings};
use clank::robot::{Event, Eyes, Mind, Robot, Shared};
use clank::sight::camera::{Camera, Frames};
use pretend::PretendBot;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

mod pretend;

const SOON: Duration = Duration::from_secs(10);

struct Script(Arc<Mutex<Vec<&'static str>>>);

impl Ears for Script {
    fn load(&mut self) -> Result<()> {
        Ok(())
    }
    fn hears_name(&mut self) -> Result<bool> {
        Ok(false)
    }
    fn rest(&mut self) {}
    fn record(&mut self, _: f32, _: &AtomicBool, _: &Meter) -> Result<Vec<f32>> {
        Ok(Vec::new())
    }
    fn transcribe(&mut self, _: &[f32]) -> Result<String> {
        Ok(self.0.lock().unwrap().remove(0).into())
    }
}

struct Loud(Sender<String>);

impl Voice for Loud {
    fn say(&mut self, spoken: &str, _: f32, _: &AtomicBool, _: &Arc<Meter>) -> Result<()> {
        Ok(self.0.send(spoken.into())?)
    }
}

struct Blind;

impl Camera for Blind {
    fn photo(&mut self) -> Result<image::RgbImage> {
        anyhow::bail!("no camera")
    }
    fn watch(&mut self) -> Result<Frames> {
        anyhow::bail!("no camera")
    }
}

struct Obedient;

impl Ai for Obedient {
    fn model(&self) -> &str {
        "obedient"
    }
    fn ask(&self, _: &str, turns: &[Turn], _: Option<&[u8]>) -> Result<String> {
        let content = &turns.last().unwrap().content;
        let said = content.split("\n\n").last().unwrap();
        if said.starts_with("Put me through") {
            return Ok("[smug] Fine. [call: chief of staff]".into());
        }
        let waiting = content.lines().find(|line| line.contains("waiting for the person to answer: \"Noon"));
        let Some(job) = waiting.and_then(|line| line.split_whitespace().nth(2)) else {
            return Ok(format!("[smug] My staff will handle it. [bot: chief of staff | {said}]"));
        };
        Ok(format!("[happy] Telling them. [reply: {job} | {said}]"))
    }
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

#[test]
fn a_spoken_job_reaches_a_bot_and_its_question_and_answer_are_spoken_back() {
    let folder = tempfile::tempdir().unwrap();
    let (settings, home) = (folder.path().join(".env"), folder.path().to_path_buf());
    let (port, bot_port, (events, waiting), (said, heard)) = (free_port(), free_port(), channel(), channel());
    let links = move || {
        let text = std::fs::read_to_string(home.join(".env")).unwrap_or_default();
        Config::from_settings(&home, &Settings::parse(&text)).bots
    };
    let bots = Arc::new(Bots::open(Box::new(links), Box::new(Web), folder.path().join("jobs.json")).unwrap());
    let shared = Arc::new(Shared::new(bots.clone(), events));
    let bot = PretendBot {
        key: "routine-key".into(),
        clank: format!("http://127.0.0.1:{port}"),
        clank_key: "clank-key".into(),
    };
    let doors = vec![
        link::Door::private(port, link::for_bots(shared.clone(), "clank-key")),
        link::Door::private(bot_port, bot.routes()),
    ];
    let _server = link::serve(doors).unwrap();
    let script = Arc::new(Mutex::new(vec![
        "Book lunch.",
        "Book lunch.",
        "Noon.",
        "Put me through to my chief of staff.",
        "Hello?",
        "Book lunch.",
        "One.",
        "Goodbye.",
        "Book lunch.",
    ]));
    let character = Character::read("name: Clank\nvoice: x\ncolor: #000000\n\nx").unwrap();
    let ais = vec![Choice { name: "Test".into(), ai: Arc::new(Obedient) }];
    let ais = Ais::open(ais, folder.path().join("ai.json")).unwrap();
    let mut clank = Robot {
        brain: Brain::new(ais, bots.clone(), character, folder.path()).unwrap(),
        ears: Box::new(Script(script)),
        voice: Box::new(Loud(said)),
        eyes: Eyes::new(Box::new(Blind), shared.clone(), folder.path(), false).unwrap(),
        shared: shared.clone(),
        chimes: false,
        follow: false,
        notice: false,
        wake: false,
        chat: false,
        quiet: None,
        power_off: Box::new(|| Ok(())),
        mind: Mind::default(),
    };
    let spoken = || heard.recv_timeout(SOON).unwrap();
    let mut next = |event: Option<Event>, waiting: &Receiver<Event>| {
        clank.handle(event.unwrap_or_else(|| waiting.recv_timeout(SOON).expect("the Bot never came back")));
        spoken()
    };

    assert!(next(Some(Event::Talk), &waiting).contains("no Grok Bot is connected"));
    let url = format!("http://127.0.0.1:{bot_port}/routine");
    NewLink::read("chief of staff", &url, "wrong").unwrap().save(&settings).unwrap();
    assert!(bots.send("chief of staff", "x").is_err_and(|problem| problem.to_string().contains("key")));
    NewLink::read("chief of staff", &url, "routine-key").unwrap().save(&settings).unwrap();

    assert_eq!(next(Some(Event::Talk), &waiting), "My staff will handle it.");
    assert_eq!(next(None, &waiting), "Chief of staff asks. Noon or one o'clock?");
    assert_eq!(shared.view().staff, "Chief of staff needs you");
    assert_eq!(next(Some(Event::Talk), &waiting), "Telling them.");
    assert_eq!(next(None, &waiting), "Chief of staff. Lunch is booked for Noon..");
    assert_eq!(next(Some(Event::Talk), &waiting), "Fine.");
    assert_eq!(shared.view().staff, "You're talking to Chief of staff");

    for (you, them) in [("Hello?", "Hello from your pretend Bot."), ("Book lunch.", "Noon or one o'clock?")] {
        clank.handle(Event::Talk);
        assert_eq!(shared.view().caption, format!("You: {you}"));
        clank.handle(waiting.recv_timeout(SOON).unwrap());
        assert!(spoken().ends_with(them));
    }
    clank.handle(Event::Talk);
    clank.handle(waiting.recv_timeout(SOON).unwrap());
    assert_eq!(spoken(), "Lunch is booked for One..");
    clank.handle(Event::Talk);
    assert_eq!(spoken(), "It's me again.");
    assert!(shared.view().line.is_none() && shared.view().staff.is_empty());
    clank.handle(Event::Talk);
    assert_eq!(spoken(), "My staff will handle it.");
}
