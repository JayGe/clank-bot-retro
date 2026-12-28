use crate::Plain;
use crate::audio::ears::{Ears, Whisper};
use crate::audio::sound::{Microphone, chime, loudness};
use crate::audio::voice::{Speaker, Voice};
use crate::brain;
use crate::brain::memory::{Role, Turn};
use crate::config::{Config, Provider};
use crate::sight::camera::{Camera, Lens};
use anyhow::Result;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

fn microphone() -> Result<String> {
    let microphone = Microphone::open()?;
    let mut sound = Vec::new();
    while sound.len() < microphone.rate as usize {
        sound.extend(microphone.next()?);
    }
    let level = loudness(&sound);
    if level == 0.0 {
        return Err(Plain::error("It is connected but completely silent. Check that it isn't muted or blocked."));
    }
    Ok(format!("heard the room at {:.1} percent", level * 100.0))
}

fn talking(config: &Config) -> Result<String> {
    chime(true)?;
    Speaker::new(config).say("This is my voice.", &AtomicBool::new(false), &Arc::default())?;
    Ok("played a chime and one sentence; did you hear both?".into())
}

fn hearing(config: &Config) -> Result<String> {
    Whisper::new(config).load()?;
    Ok("speech model ready".into())
}

fn camera(config: &Config) -> Result<String> {
    let photo = Lens { flipped: config.camera_flipped }.photo()?;
    Ok(format!("took a {} by {} photo and threw it away", photo.width(), photo.height()))
}

fn motors() -> Result<String> {
    let found = crate::neck::motors::find().map(|_| "board found; run clank motors try to move the head".into());
    found.ok_or_else(|| Plain::error("No motor board. Check its USB cable, and that Clank's program is on it."))
}

fn thinking(config: &Config) -> Result<String> {
    if config.provider == Provider::Demo {
        return Err(Plain::error("No AI key yet. Add one to .env."));
    }
    let ai = brain::choose(config);
    ai.ask("Answer with one word.", &[Turn::new(Role::User, "Ready?")], None)?;
    Ok(format!("{} answered", ai.model()))
}

fn bots(config: &Config) -> Result<String> {
    if config.bots.is_empty() {
        return Err(Plain::error("None connected yet. The README shows how."));
    }
    let names: Vec<_> = config.bots.iter().map(|bot| bot.name.as_str()).collect();
    Ok(format!("{}; run clank bots try NAME to test one", names.join(", ")))
}

fn line(name: &str, result: Result<String>) -> String {
    match result {
        Ok(words) => format!("ok       {name}: {words}"),
        Err(problem) => format!("PROBLEM  {name}: {problem:#}"),
    }
}

pub fn run(config: &Config) {
    println!("{}", line("Microphone", microphone()));
    println!("{}", line("Speaker", talking(config)));
    println!("{}", line("Hearing", hearing(config)));
    println!("{}", line("Camera", camera(config)));
    println!("{}", line("Motors", motors()));
    println!("{}", line("AI", thinking(config)));
    println!("{}", line("Grok Bots", bots(config)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_part_reads_as_a_problem() {
        assert_eq!(line("Motors", Err(Plain::error("No board."))), "PROBLEM  Motors: No board.");
        assert_eq!(line("Camera", Ok("fine".into())), "ok       Camera: fine");
    }
}
