use anyhow::Result;
use clank::audio::ears::Ears;
use clank::audio::sound::Meter;
use clank::audio::voice::Voice;
use clank::brain::Brain;
use clank::brain::ai::{Ai, Ais, Choice};
use clank::character::Character;
use clank::robot::{Eyes, Mind, Robot, Shared};
use clank::sight::camera::{Camera, Frames};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const A_LOOK: Duration = Duration::from_millis(100);

pub type Lines = Arc<Mutex<Vec<&'static str>>>;

struct Script(Lines);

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
        let (never, wait) = channel::<()>();
        Ok(Box::new(std::iter::repeat_with(move || {
            let _held = &never;
            let _ = wait.recv_timeout(A_LOOK);
            image::RgbImage::new(64, 48)
        })))
    }
}

pub fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

pub fn robot(home: &Path, ai: Arc<dyn Ai>, shared: &Arc<Shared>, script: Lines, said: Sender<String>) -> Robot {
    let character = Character::read("name: Clank\nvoice: x\ncolor: #000000\n\nx").unwrap();
    let ais = Ais::open(vec![Choice { name: "Test".into(), ai }], home.join("ai.json")).unwrap();
    Robot {
        brain: Brain::new(ais, shared.bots.clone(), character, home).unwrap(),
        ears: Box::new(Script(script)),
        voice: Box::new(Loud(said)),
        eyes: Eyes::new(Box::new(Blind), shared.clone(), home, false).unwrap(),
        shared: shared.clone(),
        chimes: false,
        follow: false,
        notice: false,
        wake: false,
        chat: false,
        quiet: None,
        power_off: Box::new(|| Ok(())),
        mind: Mind::default(),
    }
}
