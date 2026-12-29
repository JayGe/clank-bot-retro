use crate::audio::model::{Model, RATE};
use crate::audio::name::{Spotter, without_name};
use crate::audio::sound::{Meter, Microphone, loudness, shrink};
use crate::config::Config;
use crate::speech::bare;
use anyhow::{Context, Result};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::ScopedJoinHandle;

const TICK: f32 = 0.1;
const GUESS_AFTER: f32 = 0.1;
const SENTENCE_ENDS: f32 = 0.5;
const SILENCE_ENDS: f32 = 1.0;
const UNFINISHED_ENDS: f32 = 1.3;
const HALF_A_TICK: f32 = TICK / 2.0;
const KEPT_BEFORE: f32 = 1.5;
const LONGEST: f32 = 20.0;
const OVER_THE_ROOM: f32 = 2.0;
const FAINTEST_VOICE: f32 = 0.002;
const MORE_FOLLOWS: [&str; 14] =
    ["and", "but", "or", "so", "because", "the", "a", "an", "to", "of", "with", "for", "um", "uh"];

pub trait Ears: Send {
    fn load(&mut self) -> Result<()>;
    fn hears_name(&mut self) -> Result<bool>;
    fn rest(&mut self);
    fn record(&mut self, patience: f32, stop: &AtomicBool, meter: &Meter) -> Result<Vec<f32>>;
    fn transcribe(&mut self, sound: &[f32]) -> Result<String>;

    fn record_and_tell(
        &mut self,
        patience: f32,
        stop: &AtomicBool,
        meter: &Meter,
        _: &mut dyn FnMut(&str),
    ) -> Result<Vec<f32>> {
        self.record(patience, stop, meter)
    }
}

fn is_finished(said: &str) -> bool {
    let last = said.split_whitespace().last().map(bare).unwrap_or_default();
    said.ends_with(['.', '!', '?']) && !said.ends_with("...") && !MORE_FOLLOWS.contains(&last.as_str())
}

fn quiet_needed(said: Option<&str>) -> f32 {
    match said {
        None | Some("") => SILENCE_ENDS,
        Some(said) if is_finished(said) => SENTENCE_ENDS,
        Some(_) => UNFINISHED_ENDS,
    }
}

struct Endpoint {
    patience: f32,
    time: f32,
    quiet: f32,
    floor: Option<f32>,
    loudest: f32,
    heard: bool,
}

impl Endpoint {
    fn new(patience: f32, room: Option<f32>) -> Self {
        Self { patience, time: 0.0, quiet: 0.0, floor: room, loudest: 0.0, heard: false }
    }

    fn finished(&mut self, level: f32, said: Option<&str>) -> bool {
        self.time += TICK;
        let floor = self.floor.map_or(level, |floor| (floor * 1.02).min(level));
        (self.floor, self.loudest) = (Some(floor), self.loudest.max(level));
        if level > (floor * OVER_THE_ROOM).max(FAINTEST_VOICE) {
            (self.heard, self.quiet) = (true, 0.0);
        } else {
            self.quiet += TICK;
        }
        let needed = if self.heard { quiet_needed(said) } else { self.patience };
        self.time >= LONGEST || self.quiet + HALF_A_TICK >= needed
    }

    fn talking(&self) -> bool {
        self.quiet == 0.0
    }

    fn paused(&self) -> bool {
        self.heard && self.quiet + HALF_A_TICK >= GUESS_AFTER
    }
}

#[derive(Default)]
struct Guess<'scope> {
    working: Option<ScopedJoinHandle<'scope, Result<String>>>,
    outdated: bool,
    said: Option<String>,
}

impl<'scope> Guess<'scope> {
    fn talked_on(&mut self) {
        (self.outdated, self.said) = (true, None);
    }

    fn collect(&mut self) {
        if let Some(Ok(Ok(said))) = self.working.take().map(ScopedJoinHandle::join)
            && !self.outdated
        {
            self.said = Some(said);
        }
    }

    fn news(&mut self) -> Option<&str> {
        if !self.working.as_ref().is_some_and(ScopedJoinHandle::is_finished) {
            return None;
        }
        self.collect();
        self.said.as_deref()
    }

    fn is_wanted(&self, paused: bool) -> bool {
        paused && self.working.is_none() && self.said.is_none()
    }

    fn work(&mut self, on: ScopedJoinHandle<'scope, Result<String>>) {
        (self.outdated, self.working) = (false, Some(on));
    }

    fn last(mut self) -> Option<String> {
        if !self.outdated {
            self.collect();
        }
        self.said
    }
}

pub struct Whisper {
    path: PathBuf,
    model: Option<Model>,
    name: String,
    spotter: Option<Spotter>,
    open: Option<(Microphone, Vec<f32>)>,
    room: Option<f32>,
    said: Option<String>,
}

impl Whisper {
    pub fn new(config: &Config, name: &str) -> Self {
        Self {
            path: Model::file(config),
            model: None,
            name: name.into(),
            spotter: None,
            open: None,
            room: None,
            said: None,
        }
    }
}

impl Ears for Whisper {
    fn load(&mut self) -> Result<()> {
        if self.model.is_none() {
            self.model = Some(Model::load(&self.path)?);
        }
        Ok(())
    }

    fn hears_name(&mut self) -> Result<bool> {
        if self.spotter.is_none() {
            self.spotter = Some(Spotter::new(&self.name)?);
        }
        if self.open.is_none() {
            self.open = Some((Microphone::open()?, Vec::new()));
        }
        let (Some(spotter), Some((microphone, before))) = (&mut self.spotter, &mut self.open) else { return Ok(false) };
        let block = match microphone.next() {
            Ok(block) => block,
            Err(problem) => {
                self.rest();
                return Err(problem);
            }
        };
        before.extend(&block);
        before.drain(..before.len().saturating_sub((microphone.rate as f32 * KEPT_BEFORE) as usize));
        Ok(spotter.hears(&block, microphone.rate))
    }

    fn rest(&mut self) {
        self.open = None;
        if let Some(spotter) = &mut self.spotter {
            spotter.forget();
        }
    }

    fn record(&mut self, patience: f32, stop: &AtomicBool, meter: &Meter) -> Result<Vec<f32>> {
        self.record_and_tell(patience, stop, meter, &mut |_| {})
    }

    fn record_and_tell(
        &mut self,
        patience: f32,
        stop: &AtomicBool,
        meter: &Meter,
        tell: &mut dyn FnMut(&str),
    ) -> Result<Vec<f32>> {
        self.said = None;
        let (microphone, mut sound) = match self.open.take() {
            Some(open) => open,
            None => (Microphone::open()?, Vec::new()),
        };
        let rate = microphone.rate;
        let tick = (rate as f32 * TICK) as usize;
        let (mut judged, mut end) = (0, Endpoint::new(patience, self.room));
        let (model, name) = (self.model.as_ref(), &self.name);
        self.said = std::thread::scope(|scope| -> Result<Option<String>> {
            let mut guess = Guess::default();
            while !stop.load(Ordering::Relaxed) {
                sound.extend(microphone.next()?);
                let mut finished = false;
                while sound.len() - judged >= tick {
                    let level = loudness(&sound[judged..judged + tick]);
                    meter.set(level * 12.0);
                    finished |= end.finished(level, guess.said.as_deref().map(|said| without_name(said, name)));
                    judged += tick;
                    if end.talking() {
                        guess.talked_on();
                    }
                }
                if finished {
                    break;
                }
                if let Some(said) = guess.news()
                    && is_finished(without_name(said, name))
                {
                    tell(said);
                }
                if let Some(model) = model
                    && guess.is_wanted(end.paused())
                {
                    let so_far = shrink(&sound, rate, RATE);
                    guess.work(scope.spawn(move || model.words(&so_far)));
                }
            }
            meter.set(0.0);
            drop(microphone);
            Ok(guess.last())
        })?;
        self.room = end.floor;
        println!(
            "quiet for {:.1}s, loudest sound {:.4}, room {:.4}",
            end.quiet,
            end.loudest,
            end.floor.unwrap_or_default()
        );
        Ok(if end.heard { shrink(&sound, rate, RATE) } else { Vec::new() })
    }

    fn transcribe(&mut self, sound: &[f32]) -> Result<String> {
        if let Some(said) = self.said.take() {
            return Ok(said);
        }
        self.load()?;
        self.model.as_ref().context("the speech model is missing")?.words(sound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listening_ends_a_second_after_speech() {
        let mut end = Endpoint::new(6.0, None);
        let levels = [[0.001; 5].as_slice(), &[0.1; 10], &[0.001; 30]].concat();
        let stopped = levels.into_iter().position(|level| end.finished(level, None)).unwrap();
        assert!((23..=26).contains(&stopped));
    }

    #[test]
    fn working_out_the_words_starts_at_the_first_quiet_moment() {
        let mut end = Endpoint::new(6.0, Some(0.001));
        let paused = [0.1, 0.1, 0.001].map(|level| {
            end.finished(level, None);
            end.paused()
        });
        assert_eq!(paused, [false, false, true]);
    }

    #[test]
    fn silence_ends_without_hearing_anything() {
        let mut end = Endpoint::new(6.0, None);
        assert_eq!((0..200).position(|_| end.finished(0.001, None)), Some(59));
        assert!(!end.heard);
    }

    #[test]
    fn a_quiet_voice_is_heard_even_when_it_starts_at_once() {
        let mut end = Endpoint::new(6.0, Some(0.001));
        assert!([[0.004; 10], [0.001; 10]].concat().into_iter().any(|level| end.finished(level, None)) && end.heard);
    }

    #[test]
    fn a_noisy_room_is_not_a_voice() {
        let mut end = Endpoint::new(6.0, None);
        let hum = [0.02, 0.024, 0.018, 0.022].into_iter().cycle();
        assert_eq!(hum.take(200).position(|level| end.finished(level, None)), Some(59));
        assert!(!end.heard);
    }

    #[test]
    fn a_finished_sentence_ends_sooner_than_an_unfinished_one() {
        let quiet_after = |said: Option<&str>| {
            let mut end = Endpoint::new(6.0, Some(0.001));
            assert!((0..10).all(|_| !end.finished(0.1, None)));
            (1..30).find(|_| end.finished(0.001, said)).unwrap()
        };
        let after = |said: &str| quiet_after(Some(without_name(said, "Clank")));
        assert_eq!(quiet_after(None), 10);
        assert_eq!(["Hey Clank, what time is it?", "Stop!", "Yes."].map(after), [5, 5, 5]);
        assert_eq!(["Hey Clank.", ""].map(after), [10, 10]);
        assert_eq!(["Tell Sam that", "I went to the...", "Buy milk and.", "Well,"].map(after), [13; 4]);
    }
}
