use crate::audio::name::Spotter;
use crate::audio::sound::{Meter, Microphone, loudness, shrink};
use crate::config::Config;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

const RATE: u32 = 16000;
const TICK: f32 = 0.1;
const SILENCE_ENDS: f32 = 1.0;
const KEPT_BEFORE: f32 = 1.5;
const LONGEST: f32 = 20.0;

pub trait Ears: Send {
    fn load(&mut self) -> Result<()>;
    fn hears_name(&mut self) -> Result<bool>;
    fn rest(&mut self);
    fn record(&mut self, patience: f32, stop: &AtomicBool, meter: &Meter) -> Result<Vec<f32>>;
    fn transcribe(&mut self, sound: &[f32]) -> Result<String>;
}

struct Endpoint {
    patience: f32,
    time: f32,
    quiet: f32,
    floor: Option<f32>,
    heard: bool,
}

impl Endpoint {
    fn new(patience: f32) -> Self {
        Self { patience, time: 0.0, quiet: 0.0, floor: None, heard: false }
    }

    fn finished(&mut self, level: f32) -> bool {
        self.time += TICK;
        let floor = self.floor.map_or(level, |floor| (floor * 1.02).min(level));
        self.floor = Some(floor);
        if level > (floor * 3.0).max(0.008) {
            (self.heard, self.quiet) = (true, 0.0);
        } else {
            self.quiet += TICK;
        }
        self.time >= LONGEST || self.quiet >= if self.heard { SILENCE_ENDS } else { self.patience }
    }
}

pub struct Whisper {
    path: PathBuf,
    model: Option<WhisperContext>,
    name: String,
    spotter: Option<Spotter>,
    open: Option<(Microphone, Vec<f32>)>,
}

impl Whisper {
    pub fn new(config: &Config, name: &str) -> Self {
        Self {
            path: config.data("models").join(format!("ggml-{}.bin", config.whisper)),
            model: None,
            name: name.into(),
            spotter: None,
            open: None,
        }
    }
}

fn download(path: &Path) -> Result<()> {
    let name = path.file_name().and_then(|name| name.to_str()).context("the speech model needs a name")?;
    let url = format!("https://huggingface.co/ggerganov/whisper.cpp/resolve/main/{name}");
    std::fs::create_dir_all(path.parent().context("the speech model needs a folder")?)?;
    let partial = path.with_extension("partial");
    let mut answer = ureq::get(url).call()?;
    let expected = answer.body().content_length();
    let copied = std::io::copy(&mut answer.body_mut().as_reader(), &mut std::fs::File::create(&partial)?)?;
    anyhow::ensure!(expected.is_none_or(|size| size == copied), "the speech model download was cut short");
    Ok(std::fs::rename(partial, path)?)
}

fn words(text: &str) -> String {
    let noise = |word: &&str| !word.starts_with(['[', '(', '*']) && !word.ends_with([']', ')', '*']);
    text.split_whitespace().filter(noise).collect::<Vec<_>>().join(" ")
}

impl Ears for Whisper {
    fn load(&mut self) -> Result<()> {
        if self.model.is_none() {
            whisper_rs::install_logging_hooks();
            if !self.path.exists() {
                download(&self.path)?;
            }
            self.model = Some(WhisperContext::new_with_params(&self.path, WhisperContextParameters::default())?);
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
        let (microphone, mut sound) = match self.open.take() {
            Some(open) => open,
            None => (Microphone::open()?, Vec::new()),
        };
        let tick = (microphone.rate as f32 * TICK) as usize;
        let (mut judged, mut end) = (0, Endpoint::new(patience));
        while !stop.load(Ordering::Relaxed) {
            sound.extend(microphone.next()?);
            let mut finished = false;
            while sound.len() - judged >= tick {
                let level = loudness(&sound[judged..judged + tick]);
                meter.set(level * 12.0);
                finished |= end.finished(level);
                judged += tick;
            }
            if finished {
                break;
            }
        }
        meter.set(0.0);
        Ok(if end.heard { shrink(&sound, microphone.rate, RATE) } else { Vec::new() })
    }

    fn transcribe(&mut self, sound: &[f32]) -> Result<String> {
        if sound.len() < RATE as usize / 4 {
            return Ok(String::new());
        }
        self.load()?;
        let mut state = self.model.as_ref().context("the speech model is missing")?.create_state()?;
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_language(Some("en"));
        params.set_suppress_nst(true);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        let mut padded = sound.to_vec();
        padded.resize(sound.len().max(RATE as usize * 11 / 10), 0.0);
        state.full(params, &padded)?;
        Ok(words(&state.as_iter().map(|segment| segment.to_string()).collect::<String>()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listening_ends_a_second_after_speech() {
        let mut end = Endpoint::new(6.0);
        let levels = [[0.001; 5].as_slice(), &[0.1; 10], &[0.001; 30]].concat();
        let stopped = levels.into_iter().position(|level| end.finished(level)).unwrap();
        assert!((23..=26).contains(&stopped));
    }

    #[test]
    fn silence_ends_without_hearing_anything() {
        let mut end = Endpoint::new(6.0);
        assert_eq!((0..200).position(|_| end.finished(0.001)), Some(60));
        assert!(!end.heard);
    }

    #[test]
    fn noises_are_not_words() {
        assert_eq!(words(" [BLANK_AUDIO] Hello there. (music)"), "Hello there.");
    }
}
