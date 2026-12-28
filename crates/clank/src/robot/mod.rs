mod eyes;
mod mind;
mod phrases;
pub mod shared;

use crate::audio::ears::Ears;
use crate::audio::name::without_name;
use crate::audio::sound::chime;
use crate::audio::voice::Voice;
use crate::brain::Brain;
pub use crate::robot::eyes::Eyes;
pub use crate::robot::mind::Mind;
use crate::robot::phrases::{is_enough, is_for_him, is_goodbye, is_yes};
use crate::robot::shared::title;
pub use crate::robot::shared::{Event, Shared};
use crate::sight::camera::to_jpeg;
use crate::state::{Card, Mood, Phase, Rest, Sender, View};
use crate::{Plain, lock};
use anyhow::Result;
use jiff::ZonedDateTime;
use jiff::civil::Time;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};
use tiny_skia::{Pixmap, PremultipliedColorU8};

const PATIENCE: f32 = 6.0;
const CHAT_PATIENCE: f32 = 4.0;
const TRY_MICROPHONE_AGAIN: Duration = Duration::from_secs(10);
const LOOK_AROUND: Duration = Duration::from_millis(300);
const RINGS: usize = 3;
const BACK_AGAIN: &str = "It's me again.";
const WATCHING_IS_OFF: &str = "But noticing people is off in my settings.";
const REALLY_OFF: &str = "Shall I really turn myself off? Say yes.";
const TURNING_OFF: &str = "Good night. Wait until my screen is dark before you unplug me.";

#[derive(Clone, Copy)]
enum Start {
    Pressed,
    Called,
    OnlyName,
    Chat,
}

fn picture(photo: &image::RgbImage) -> Option<Pixmap> {
    let mut picture = Pixmap::new(photo.width(), photo.height())?;
    for (to, from) in picture.pixels_mut().iter_mut().zip(photo.pixels()) {
        *to = PremultipliedColorU8::from_rgba(from[0], from[1], from[2], 255)?;
    }
    Some(picture)
}

pub struct Robot {
    pub brain: Brain,
    pub ears: Box<dyn Ears>,
    pub voice: Box<dyn Voice>,
    pub eyes: Eyes,
    pub shared: Arc<Shared>,
    pub chimes: bool,
    pub wake: bool,
    pub chat: bool,
    pub follow: bool,
    pub notice: bool,
    pub quiet: Option<(Time, Time)>,
    pub power_off: Box<dyn FnMut() -> Result<()> + Send>,
    pub mind: Mind,
}

fn is_night(quiet: Option<(Time, Time)>, now: Time) -> bool {
    quiet.is_some_and(|(from, to)| if from <= to { from <= now && now < to } else { from <= now || now < to })
}

impl Robot {
    pub fn run(mut self, events: &Receiver<Event>) {
        self.shared.change(|view| view.caption = "Waking up. The first time takes a few minutes.".into());
        let awake = self.ears.load();
        self.shared.change(|view| (view.caption.clear(), view.mood = Mood::Happy).1);
        self.excuse(awake);
        while let Some(event) = self.next(events)
            && !self.shared.leaving()
        {
            if !matches!(event, Event::Called) {
                self.ears.rest();
            }
            self.handle(event);
        }
    }

    fn next(&mut self, events: &Receiver<Event>) -> Option<Event> {
        let mut deaf: Option<Instant> = None;
        loop {
            if let Some(ring) = self.keep_time() {
                return Some(ring);
            }
            self.watch(false);
            while let Ok(event) = events.try_recv() {
                self.mind.queue(event);
            }
            let showing = lock(&self.shared.view).card.is_some();
            if let Some(event) = self.mind.next(showing) {
                return Some(event);
            }
            let listening = self.wake && !lock(&self.shared.view).muted;
            if !listening {
                self.ears.rest();
            }
            let listening = listening && deaf.is_none_or(|since| since.elapsed() > TRY_MICROPHONE_AGAIN);
            let pause = if listening { Duration::ZERO } else { LOOK_AROUND };
            match events.recv_timeout(pause) {
                Ok(event) => {
                    self.mind.queue(event);
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => return None,
                Err(RecvTimeoutError::Timeout) if !listening => continue,
                Err(RecvTimeoutError::Timeout) => {}
            }
            match self.ears.hears_name() {
                Ok(true) => return Some(Event::Called),
                Ok(false) => deaf = None,
                Err(problem) => {
                    if deaf.replace(Instant::now()).is_none() {
                        eprintln!("Clank can't listen for his name: {problem:#}");
                    }
                }
            }
        }
    }

    fn keep_time(&mut self) -> Option<Event> {
        let now = ZonedDateTime::now();
        let night = is_night(self.quiet, now.time());
        if self.mind.line_went_quiet() {
            self.mind.expect(None);
            self.shared.change(|view| view.line = None);
        }
        let (rest, showing) = {
            let view = lock(&self.shared.view);
            (view.rest, view.card.is_some() || view.photo.is_some())
        };
        match rest {
            Rest::Awake if night && self.mind.should_sleep(rest, showing) => {
                self.shared.change(|view| view.rest = Rest::Night)
            }
            Rest::Night if !night => self.wake_up(),
            _ => {}
        }
        self.due().map(Event::Ring)
    }

    fn due(&mut self) -> Option<String> {
        let due = self.brain.timers.due(&ZonedDateTime::now());
        due.inspect_err(|problem| eprintln!("timers: {problem:#}")).ok().flatten()
    }

    fn wake_up(&mut self) {
        self.shared.change(|view| view.rest = Rest::Awake);
        for event in self.mind.release() {
            self.shared.tell(event);
        }
    }

    pub fn handle(&mut self, event: Event) {
        self.shared.stop.store(self.shared.leaving(), Ordering::Relaxed);
        let rest = lock(&self.shared.view).rest;
        let resting = rest != Rest::Awake;
        self.mind.acted = Some(Instant::now());
        if matches!(event, Event::Card { .. }) {
            self.shared.card_taken();
        } else {
            self.mind.hushed = false;
        }
        let done = match event {
            Event::Card { .. } if resting => {
                self.mind.hold(event);
                Ok(())
            }
            Event::Ring(words) if resting => {
                self.shared.change(|view| view.rest = Rest::Awake);
                self.ring(&words);
                self.shared.change(|view| view.rest = rest);
                Ok(())
            }
            Event::Rival(_) | Event::Back if resting => Ok(()),
            event => {
                self.wake_up();
                self.act(event)
            }
        };
        self.excuse(done);
        while std::mem::take(&mut self.mind.interrupted) && !self.shared.leaving() {
            self.shared.stop.store(false, Ordering::Relaxed);
            self.wake_up();
            let done = self.converse(Start::Called);
            self.excuse(done);
        }
        self.shared.change(|view| view.phase = Phase::Idle);
        self.watch(false);
    }

    fn act(&mut self, event: Event) -> Result<()> {
        match event {
            Event::Quit => Ok(()),
            Event::Talk => self.converse(Start::Pressed),
            Event::Called => self.converse(Start::Called),
            Event::Ring(words) => {
                self.ring(&words);
                Ok(())
            }
            Event::Rival(rival) => self.resent(rival),
            Event::Back => {
                self.greet();
                Ok(())
            }
            Event::Card { card, aloud, job } => self.show_card(card, aloud, job.as_deref()),
        }
    }

    fn ring(&mut self, words: &str) {
        let card = Card { title: words.into(), text: String::new(), from: Sender::Clank };
        self.shared.change(|view| {
            (view.card, view.photo, view.mood) = (Some(card), None, Mood::Surprised);
            view.caption.clear();
        });
        for _ in 0..RINGS {
            if self.shared.stop.load(Ordering::Relaxed) {
                break;
            }
            self.chime(true);
            self.speak("", words);
        }
    }

    fn excuse(&mut self, done: Result<()>) {
        let Err(problem) = done else { return };
        eprintln!("Clank had a problem: {problem:#}");
        let words = problem.downcast_ref::<Plain>().map(Plain::to_string);
        let words = words.unwrap_or_else(|| "Something went wrong. Please try again.".into());
        self.shared.change(|view| (view.caption, view.mood) = (words.clone(), Mood::Sad));
        self.speak(&words, &words);
    }

    fn converse(&mut self, start: Start) -> Result<()> {
        let mut next = Ok(Some(start));
        while let Ok(Some(start)) = next {
            if let Some(words) = self.due() {
                self.ring(&words);
            }
            next = self.exchange(start);
        }
        self.mind.asked_to_turn_off = false;
        next.map(drop)
    }

    fn exchange(&mut self, start: Start) -> Result<Option<Start>> {
        match start {
            Start::Pressed | Start::Called => self.mind.person_began(),
            Start::OnlyName => {}
            Start::Chat if self.mind.may_go_on() => {}
            Start::Chat => return Ok(None),
        }
        if lock(&self.shared.view).muted {
            return Ok(None);
        }
        self.shared.change(|view| match start {
            Start::Chat => view.phase = Phase::Listening,
            Start::Pressed | Start::Called | Start::OnlyName => {
                *view = View {
                    phase: Phase::Listening,
                    muted: view.muted,
                    line: view.line.take(),
                    wake: view.wake.take(),
                    watching: view.watching,
                    company: view.company,
                    ..View::default()
                };
            }
        });
        if matches!(start, Start::Pressed | Start::OnlyName) {
            self.chime(true);
        }
        let patience = if matches!(start, Start::Chat) { CHAT_PATIENCE } else { PATIENCE };
        self.watch(true);
        let sound = self.ears.record(patience, &self.shared.stop, &self.shared.meter)?;
        if lock(&self.shared.view).muted || self.shared.leaving() {
            return Ok(None);
        }
        if matches!(start, Start::Chat) && (sound.is_empty() || self.shared.stop.load(Ordering::Relaxed)) {
            return Ok(None);
        }
        self.shared.stop.store(false, Ordering::Relaxed);
        self.shared.change(|view| view.phase = Phase::Thinking);
        let began = Instant::now();
        let heard = self.ears.transcribe(&sound)?;
        println!("heard in {:.1}s", began.elapsed().as_secs_f32());
        let name = &self.brain.character.name;
        let said = if matches!(start, Start::Called) { without_name(&heard, name) } else { heard.as_str() };
        match start {
            Start::Called if said.is_empty() => return Ok(Some(Start::OnlyName)),
            Start::Chat if said.is_empty() => return Ok(None),
            Start::Chat | Start::Called if is_enough(said) => return Ok(None),
            _ => {}
        }
        if said.is_empty() {
            self.shared.change(|view| (view.caption, view.mood) = ("I didn't catch that.".into(), Mood::Curious));
            return Ok(None);
        }
        self.mind.talked = Some(Instant::now());
        self.shared.change(|view| {
            view.caption = format!("You: {said}");
            (view.card, view.photo) = (None, None);
        });
        if std::mem::take(&mut self.mind.asked_to_turn_off) && is_yes(said) {
            self.speak(TURNING_OFF, TURNING_OFF);
            (self.power_off)()?;
            return Ok(None);
        }
        let waiting = self.route(said, matches!(start, Start::Called))?;
        Ok((!waiting && self.may_chat()).then_some(Start::Chat))
    }

    fn route(&mut self, said: &str, called: bool) -> Result<bool> {
        let line = lock(&self.shared.view).line.clone();
        let name = &self.brain.character.name;
        match line {
            Some(_) if is_goodbye(said, name) => {
                self.shared.change(|view| (view.line, view.mood) = (None, Mood::Happy));
                self.speak(BACK_AGAIN, BACK_AGAIN);
            }
            Some(line) if !called && !is_for_him(said, name) => {
                if !self.brain.is_ai(&line) {
                    let job = self.brain.bots.talk(&line, said)?;
                    self.mind.expect(Some(job));
                    return Ok(true);
                }
                let words = self.brain.talk_to(&line, said)?;
                self.shared.change(|view| view.mood = Mood::Neutral);
                self.speak(&words, &words);
            }
            _ => self.respond(said, None)?,
        }
        Ok(false)
    }

    fn may_chat(&self) -> bool {
        (self.chat || self.mind.asked_to_turn_off)
            && lock(&self.shared.view).rest == Rest::Awake
            && !self.shared.stop.load(Ordering::Relaxed)
            && !lock(&self.shared.view).muted
    }

    fn watch(&mut self, talking: bool) {
        let (awake, muted) = {
            let view = lock(&self.shared.view);
            (view.rest == Rest::Awake, view.muted)
        };
        let wanted = self.notice || talking && self.follow;
        if wanted && awake && !muted && self.brain.dials.watching() { self.eyes.open() } else { self.eyes.close() }
    }

    fn greet(&mut self) {
        let hello = &self.brain.character.hello;
        let words = hello.get(self.mind.greeted % hello.len().max(1)).cloned().unwrap_or_default();
        self.mind.greeted += 1;
        self.shared.change(|view| view.mood = Mood::Happy);
        self.speak(&words, &words);
    }

    fn chime(&self, rising: bool) {
        if self.chimes
            && let Err(problem) = chime(rising, self.brain.dials.volume())
        {
            eprintln!("Clank couldn't chime: {problem:#}");
        }
    }

    fn respond(&mut self, said: &str, mood: Option<Mood>) -> Result<()> {
        let (eyes, shared, began) = (&mut self.eyes, &self.shared, Instant::now());
        let reply = self.brain.answer(said, || {
            shared.change(|view| view.phase = Phase::Looking);
            let photo = eyes.photo()?;
            let shown = picture(&photo).map(Arc::new);
            shared.change(|view| (view.phase, view.photo) = (Phase::Thinking, shown));
            to_jpeg(&photo)
        })?;
        println!("answered in {:.1}s", began.elapsed().as_secs_f32());
        self.shared.change(|view| {
            view.mood = mood.unwrap_or(reply.mood);
            view.line = reply.call.or(view.line.take());
        });
        self.speak(&reply.text, &reply.spoken);
        if reply.watch == Some(true) && !self.notice {
            self.speak(WATCHING_IS_OFF, WATCHING_IS_OFF);
        }
        if reply.off {
            self.mind.asked_to_turn_off = true;
            self.speak(REALLY_OFF, REALLY_OFF);
        }
        if reply.sleep {
            self.eyes.close();
            self.shared.change(|view| {
                *view = View { rest: Rest::Asked, muted: view.muted, wake: view.wake.take(), ..View::default() };
            });
        }
        Ok(())
    }

    fn resent(&mut self, rival: &str) -> Result<()> {
        self.shared.change(|view| view.phase = Phase::Thinking);
        let noticed = format!(
            "(Nobody spoke. You just detected a rival nearby on the home network: {rival}. React in one line.)"
        );
        self.respond(&noticed, Some(Mood::Offended))
    }

    fn show_card(&mut self, card: Card, aloud: bool, job: Option<&str>) -> Result<()> {
        let line = lock(&self.shared.view).line.clone();
        let expected = self.mind.was_expecting(job) && line.is_some();
        let words = if expected && line.is_some_and(|bot| title(&bot) == card.title) {
            card.text.clone()
        } else {
            format!("{}. {}", card.title, card.text)
        };
        self.shared.change(|view| {
            (view.card, view.photo, view.mood) = (Some(card), None, Mood::Curious);
            view.caption.clear();
        });
        if let Some(job) = job {
            self.brain.bots.told(job)?;
        }
        self.mind.shown = (!aloud).then(Instant::now);
        if aloud && !self.mind.hushed {
            self.speak("", &crate::speech::plain(&words));
            self.mind.hushed = self.shared.stop.load(Ordering::Relaxed);
        }
        if aloud && expected && self.may_chat() { self.converse(Start::Chat) } else { Ok(()) }
    }

    fn speak(&mut self, shown: &str, spoken: &str) {
        if self.shared.leaving() {
            return;
        }
        self.shared.change(|view| (view.phase, view.caption) = (Phase::Speaking, shown.into()));
        if let Err(problem) = self.say(spoken) {
            eprintln!("Clank couldn't speak: {problem:#}");
            let why = problem.downcast_ref::<Plain>().map_or("I can't speak right now.".into(), Plain::to_string);
            let words = if shown.is_empty() { crate::speech::plain(spoken) } else { shown.into() };
            self.shared.change(|view| view.caption = format!("{why} {words}"));
        }
    }

    fn say(&mut self, spoken: &str) -> Result<()> {
        let (volume, stop, meter) = (self.brain.dials.volume(), &self.shared.stop, &self.shared.meter);
        if !self.wake || lock(&self.shared.view).muted {
            return self.voice.say(spoken, volume, stop, meter);
        }
        let muted = || lock(&self.shared.view).muted;
        let (ears, voice, finished) = (&mut self.ears, &mut self.voice, AtomicBool::new(false));
        ears.rest();
        let (said, called) = std::thread::scope(|scope| {
            let listening = scope.spawn(|| {
                while !finished.load(Ordering::Relaxed) && !muted() {
                    match ears.hears_name() {
                        Ok(true) if !muted() => {
                            stop.store(true, Ordering::Relaxed);
                            return true;
                        }
                        Ok(_) => {}
                        Err(_) => return false,
                    }
                }
                false
            });
            let said = voice.say(spoken, volume, stop, meter);
            finished.store(true, Ordering::Relaxed);
            (said, listening.join().unwrap_or(false))
        });
        self.mind.interrupted = called;
        if !called {
            self.ears.rest();
        }
        said
    }
}

#[cfg(test)]
mod attack_tests;
#[cfg(test)]
pub mod tests;
