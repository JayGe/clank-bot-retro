#![cfg(test)]

use anyhow::Result;
use clank::bots::link;
use clank::bots::{Bots, NewLink, Web};
use clank::brain::ai::Ai;
use clank::brain::memory::Turn;
use clank::config::{Config, Settings};
use clank::robot::{Event, Shared};
use pretend::PretendBot;
use stage::{free_port, robot};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

mod pretend;
mod stage;

const SOON: Duration = Duration::from_secs(10);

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
    let mut clank = robot(folder.path(), Arc::new(Obedient), &shared, script, said);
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
