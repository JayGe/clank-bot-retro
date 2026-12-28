use clank::audio::ears::Whisper;
use clank::audio::voice::Speaker;
use clank::bots::{Bots, Web};
use clank::brain::memory::Memory;
use clank::brain::{self, Brain};
use clank::config::{Config, HOME};
use clank::robot::{Robot, Shared};
use clank::sight::camera::Lens;
use clank::state::Mood;
use std::sync::{Arc, mpsc::channel};

fn main() -> anyhow::Result<()> {
    let config = Config::load(HOME.as_ref());
    let folder = tempfile::tempdir()?;
    let (events, waiting) = channel();
    let bots = Arc::new(Bots::open(Box::new(Vec::new), Box::new(Web), folder.path().join("jobs.json"))?);
    let shared = Arc::new(Shared::new(bots.clone(), events));
    let memory = Memory::open(folder.path().join("memory.json"))?;
    let robot = Robot {
        brain: Brain { ai: brain::choose(&config), memory, bots, character: String::new() },
        ears: Box::new(Whisper::new(&config)),
        voice: Box::new(Speaker::new(&config)),
        camera: Box::new(Lens { flipped: false }),
        shared: shared.clone(),
        chimes: false,
        follow: false,
    };
    let working = std::thread::spawn(move || robot.run(&waiting));
    while shared.view().mood != Mood::Happy {
        std::thread::yield_now();
    }
    println!("awake");
    shared.quit();
    anyhow::ensure!(working.join().is_ok(), "Clank stopped unexpectedly");
    println!("asleep");
    Ok(())
}
