use crate::audio::ears::Ears;
use crate::audio::sound::{Meter, chime};
use crate::audio::voice::Voice;
use crate::bots::{Bots, Job, Status};
use crate::brain::Brain;
use crate::sight::camera::{Camera, to_jpeg};
use crate::sight::follow::Follower;
use crate::state::{Mood, Phase, View};
use crate::{Plain, lock};
use anyhow::Result;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use tiny_skia::{Pixmap, PremultipliedColorU8};

const BACK_AGAIN: &str = "It's me again.";

pub enum Event {
    Talk,
    Rival(&'static str),
    Card { title: String, text: String, aloud: bool },
    Quit,
}

impl From<&'static str> for Event {
    fn from(rival: &'static str) -> Self {
        Self::Rival(rival)
    }
}

pub struct Shared {
    pub bots: Arc<Bots>,
    pub meter: Arc<Meter>,
    events: Sender<Event>,
    view: Mutex<View>,
    stop: AtomicBool,
    leaving: AtomicBool,
    person: Mutex<Option<(f32, f32)>>,
}

fn title(name: &str) -> String {
    let mut letters = name.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

fn short(text: &str, most: usize) -> String {
    text.chars().take(most).collect()
}

impl Shared {
    pub fn new(bots: Arc<Bots>, events: Sender<Event>) -> Self {
        Self {
            bots,
            meter: Arc::default(),
            events,
            view: Mutex::default(),
            stop: AtomicBool::new(false),
            leaving: AtomicBool::new(false),
            person: Mutex::default(),
        }
    }

    pub fn change(&self, change: impl FnOnce(&mut View)) {
        change(&mut lock(&self.view));
    }

    pub fn view(&self) -> View {
        let mut view = lock(&self.view).clone();
        view.loudness = self.meter.get();
        let staff = self.bots.open_jobs();
        view.staff = match &view.line {
            Some(bot) if staff.is_empty() => format!("You're talking to {}", title(bot)),
            _ => staff.iter().map(staff_line).collect::<Vec<_>>().join(", "),
        };
        view
    }

    pub fn person(&self) -> Option<(f32, f32)> {
        lock(&self.person).take()
    }

    pub fn clear(&self) {
        self.change(|view| (view.card, view.photo, view.caption) = (None, None, String::new()));
    }

    pub fn touch(&self) {
        let covered = {
            let view = lock(&self.view);
            view.phase == Phase::Idle && (view.card.is_some() || view.photo.is_some())
        };
        if covered { self.clear() } else { self.press_talk() }
    }

    pub fn press_talk(&self) {
        let (phase, muted) = {
            let view = lock(&self.view);
            (view.phase, view.muted)
        };
        match phase {
            Phase::Speaking | Phase::Listening => self.stop.store(true, Ordering::Relaxed),
            Phase::Idle if !muted => self.tell(Event::Talk),
            _ => {}
        }
    }

    pub fn toggle_mute(&self) {
        let mut view = lock(&self.view);
        view.muted = !view.muted;
        if view.muted && view.phase == Phase::Listening {
            self.stop.store(true, Ordering::Relaxed);
        }
    }

    pub fn quit(&self) {
        self.leaving.store(true, Ordering::Relaxed);
        self.stop.store(true, Ordering::Relaxed);
        self.tell(Event::Quit);
    }

    fn leaving(&self) -> bool {
        self.leaving.load(Ordering::Relaxed)
    }

    fn tell(&self, event: Event) {
        if self.events.send(event).is_err() {
            eprintln!("Clank has stopped listening to events.");
        }
    }

    pub fn card(&self, title: &str, text: &str, aloud: bool) {
        self.tell(Event::Card { title: short(title, 60), text: short(text, 600), aloud });
    }

    pub fn job_changed(&self, id: &str, status: Status) -> Result<bool> {
        let Some(job) = self.bots.set(id, status)? else { return Ok(false) };
        match &job.status {
            Status::Working(_) => {}
            Status::Asking(question) => self.card(&format!("{} asks", title(&job.bot)), question, true),
            Status::Done(answer) => self.card(&title(&job.bot), answer, true),
        }
        Ok(true)
    }
}

fn is_goodbye(said: &str) -> bool {
    let kept =
        said.chars().filter(|letter| letter.is_alphabetic() || *letter == ' ').collect::<String>().to_lowercase();
    let words: Vec<_> = kept.split_whitespace().collect();
    let short = words.len() <= 4 && words.iter().any(|word| matches!(*word, "goodbye" | "bye"));
    short || matches!(words.as_slice(), ["hang", "up", ..] | ["back", "to", "clank", ..])
}

fn staff_line(job: &Job) -> String {
    let name = title(&job.bot);
    match &job.status {
        Status::Asking(_) => format!("{name} needs you"),
        Status::Working(note) if !note.is_empty() => format!("{name}: {}", short(note, 24)),
        _ => format!("{name} is working"),
    }
}

fn picture(photo: &image::RgbImage) -> Option<Pixmap> {
    let mut picture = Pixmap::new(photo.width(), photo.height())?;
    for (to, from) in picture.pixels_mut().iter_mut().zip(photo.pixels()) {
        *to = PremultipliedColorU8::from_rgba(from[0], from[1], from[2], 255)?;
    }
    Some(picture)
}

struct Watching {
    follower: Option<Follower>,
    shared: Arc<Shared>,
}

impl Watching {
    fn new(follower: Follower, shared: Arc<Shared>) -> Self {
        shared.change(|view| view.watching = true);
        Self { follower: Some(follower), shared }
    }
}

impl Drop for Watching {
    fn drop(&mut self) {
        drop(self.follower.take());
        self.shared.change(|view| view.watching = false);
    }
}

pub struct Robot {
    pub brain: Brain,
    pub ears: Box<dyn Ears>,
    pub voice: Box<dyn Voice>,
    pub camera: Box<dyn Camera>,
    pub shared: Arc<Shared>,
    pub chimes: bool,
    pub follow: bool,
}

impl Robot {
    pub fn run(mut self, events: &Receiver<Event>) {
        self.shared.change(|view| view.caption = "Waking up. The first time takes a few minutes.".into());
        let awake = self.ears.load();
        self.shared.change(|view| (view.caption.clear(), view.mood = Mood::Happy).1);
        self.excuse(awake);
        while let Ok(event) = events.recv()
            && !self.shared.leaving()
        {
            self.handle(event);
        }
    }

    pub fn handle(&mut self, event: Event) {
        self.shared.stop.store(self.shared.leaving(), Ordering::Relaxed);
        let done = match event {
            Event::Quit => Ok(()),
            Event::Talk => self.converse(),
            Event::Rival(rival) => self.resent(rival),
            Event::Card { title, text, aloud } => self.show_card(title, text, aloud),
        };
        self.excuse(done);
        self.shared.change(|view| view.phase = Phase::Idle);
    }

    fn excuse(&self, done: Result<()>) {
        let Err(problem) = done else { return };
        eprintln!("Clank had a problem: {problem:#}");
        let words = problem.downcast_ref::<Plain>().map(Plain::to_string);
        let words = words.unwrap_or_else(|| "Something went wrong. Please try again.".into());
        self.shared.change(|view| (view.caption, view.mood) = (words, Mood::Sad));
    }

    fn converse(&mut self) -> Result<()> {
        self.shared.change(|view| {
            *view = View { phase: Phase::Listening, muted: view.muted, line: view.line.take(), ..View::default() };
        });
        self.chime(true)?;
        let mut watching = self.watch();
        let sound = self.ears.record(&self.shared.stop, &self.shared.meter)?;
        if lock(&self.shared.view).muted {
            return Ok(());
        }
        self.shared.stop.store(false, Ordering::Relaxed);
        self.shared.change(|view| view.phase = Phase::Thinking);
        self.chime(false)?;
        let said = self.ears.transcribe(&sound)?;
        if said.is_empty() {
            self.shared.change(|view| (view.caption, view.mood) = ("I didn't catch that.".into(), Mood::Curious));
            return Ok(());
        }
        self.shared.change(|view| view.caption = format!("You: {said}"));
        let line = lock(&self.shared.view).line.clone();
        match line {
            Some(_) if is_goodbye(&said) => {
                self.shared.change(|view| (view.line, view.mood) = (None, Mood::Happy));
                self.speak(BACK_AGAIN, BACK_AGAIN)
            }
            Some(bot) => self.brain.bots.talk(&bot, &said),
            None => self.respond(&said, None, &mut watching),
        }
    }

    fn watch(&mut self) -> Option<Watching> {
        if !self.follow {
            return None;
        }
        let shared = self.shared.clone();
        let seen = move |place| *lock(&shared.person) = Some(place);
        match self.camera.watch().and_then(|frames| Follower::start(frames, seen)) {
            Ok(follower) => Some(Watching::new(follower, self.shared.clone())),
            Err(problem) => {
                eprintln!("Clank can't follow your face: {problem:#}");
                None
            }
        }
    }

    fn chime(&self, rising: bool) -> Result<()> {
        if self.chimes { chime(rising) } else { Ok(()) }
    }

    fn respond(&mut self, said: &str, mood: Option<Mood>, watching: &mut Option<Watching>) -> Result<()> {
        let (camera, shared) = (&mut self.camera, &self.shared);
        let reply = self.brain.answer(said, || {
            drop(watching.take());
            shared.change(|view| view.phase = Phase::Looking);
            let photo = camera.photo()?;
            let shown = picture(&photo).map(Arc::new);
            shared.change(|view| (view.phase, view.photo) = (Phase::Thinking, shown));
            to_jpeg(&photo)
        })?;
        self.shared.change(|view| {
            view.mood = mood.unwrap_or(reply.mood);
            view.line = reply.call.or(view.line.take());
        });
        self.speak(&reply.text, &reply.spoken)
    }

    fn resent(&mut self, rival: &str) -> Result<()> {
        self.shared.change(|view| view.phase = Phase::Thinking);
        let noticed = format!(
            "(Nobody spoke. You just detected a rival nearby on the home network: {rival}. React in one line.)"
        );
        self.respond(&noticed, Some(Mood::Offended), &mut None)
    }

    fn show_card(&mut self, title: String, text: String, aloud: bool) -> Result<()> {
        let on_the_line = lock(&self.shared.view).line.as_ref().is_some_and(|bot| self::title(bot) == title);
        let words = if on_the_line { text.clone() } else { format!("{title}. {text}") };
        self.shared.change(|view| {
            (view.card, view.photo, view.mood) = (Some((title, text)), None, Mood::Curious);
            view.caption.clear();
        });
        if aloud { self.speak("", &crate::speech::plain(&words)) } else { Ok(()) }
    }

    fn speak(&mut self, shown: &str, spoken: &str) -> Result<()> {
        if self.shared.leaving() {
            return Ok(());
        }
        self.shared.change(|view| (view.phase, view.caption) = (Phase::Speaking, shown.into()));
        self.voice.say(spoken, &self.shared.stop, &self.shared.meter)
    }
}

#[cfg(test)]
pub mod tests;
