use crate::audio::sound::chime;
use crate::robot::Robot;
use crate::state::{Card, Mood, Phase, Sender};
use crate::{Plain, lock};
use anyhow::Result;
use std::sync::atomic::{AtomicBool, Ordering};

const RINGS: usize = 3;

impl Robot {
    pub(super) fn ring(&mut self, words: &str) {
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

    pub(super) fn excuse(&mut self, done: Result<()>) {
        let Err(problem) = done else { return };
        eprintln!("Clank had a problem: {problem:#}");
        let words = problem.downcast_ref::<Plain>().map(Plain::to_string);
        let words = words.unwrap_or_else(|| "Something went wrong. Please try again.".into());
        self.shared.change(|view| (view.caption, view.mood) = (words.clone(), Mood::Sad));
        self.speak(&words, &words);
    }

    pub(super) fn greet(&mut self, name: Option<&str>) {
        let hello = &self.brain.character.hello;
        let words = hello.get(self.mind.greeted % hello.len().max(1)).cloned().unwrap_or_default();
        let words = name.map(|name| format!("{name}. {words}")).unwrap_or(words);
        self.mind.greeted += 1;
        self.shared.change(|view| view.mood = Mood::Happy);
        self.speak(&words, &words);
    }

    pub(super) fn point_out(&mut self, words: &str) {
        let card = Card { title: words.into(), text: String::new(), from: Sender::Clank };
        self.shared.change(|view| {
            (view.card, view.photo, view.mood) = (Some(card), None, Mood::Curious);
            view.caption.clear();
        });
        self.chime(true);
        self.speak("", words);
    }

    pub(super) fn chime(&self, rising: bool) {
        if self.chimes
            && let Err(problem) = chime(rising, self.brain.dials.volume())
        {
            eprintln!("Clank couldn't chime: {problem:#}");
        }
    }

    pub(super) fn speak(&mut self, shown: &str, spoken: &str) {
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
