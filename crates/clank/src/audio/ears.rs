use crate::audio::name::Spotter;
use crate::audio::sound::{Meter, Microphone, loudness, shrink};
use crate::config::Config;
use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

const RATE: u32 = 16000;
const TICK: f32 = 0.1;
const SILENCE_ENDS: f32 = 1.0;
const KEPT_BEFORE: f32 = 1.5;
const LONGEST: f32 = 20.0;
const OVER_THE_ROOM: f32 = 2.0;
const FAINTEST_VOICE: f32 = 0.002;
const USUAL_MODEL: &str = "ggml-base.en.bin";
const USUAL_FINGERPRINT: &str = "a03779c86df3323075f5e796cb2ce5029f00ec8869eee3fdfb897afe36c6d002";
const POSITIONS_A_SECOND: usize = 50;
const FEWEST_POSITIONS: usize = 384;
const MOST_POSITIONS: usize = 1500;
const MOST_HELPERS: usize = 4;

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
    loudest: f32,
    heard: bool,
}

impl Endpoint {
    fn new(patience: f32, room: Option<f32>) -> Self {
        Self { patience, time: 0.0, quiet: 0.0, floor: room, loudest: 0.0, heard: false }
    }

    fn finished(&mut self, level: f32) -> bool {
        self.time += TICK;
        let floor = self.floor.map_or(level, |floor| (floor * 1.02).min(level));
        (self.floor, self.loudest) = (Some(floor), self.loudest.max(level));
        if level > (floor * OVER_THE_ROOM).max(FAINTEST_VOICE) {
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
    room: Option<f32>,
}

impl Whisper {
    pub fn new(config: &Config, name: &str) -> Self {
        Self {
            path: config.data("models").join(format!("ggml-{}.bin", config.whisper)),
            model: None,
            name: name.into(),
            spotter: None,
            open: None,
            room: None,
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

fn is_damaged(path: &Path) -> Result<bool> {
    if !path.ends_with(USUAL_MODEL) {
        return Ok(false);
    }
    let mut sum = Sha256::new();
    std::io::copy(&mut std::fs::File::open(path)?, &mut sum)?;
    let found: String = sum.finalize().iter().map(|byte| format!("{byte:02x}")).collect();
    Ok(found != USUAL_FINGERPRINT)
}

fn positions(samples: usize) -> i32 {
    let needed = samples * POSITIONS_A_SECOND / RATE as usize + POSITIONS_A_SECOND;
    needed.clamp(FEWEST_POSITIONS, MOST_POSITIONS) as i32
}

fn helpers(cores: usize) -> i32 {
    (cores / 2).clamp(1, MOST_HELPERS) as i32
}

fn words(text: &str) -> String {
    let noise = |word: &&str| !word.starts_with(['[', '(', '*']) && !word.ends_with([']', ')', '*']);
    text.split_whitespace().filter(noise).collect::<Vec<_>>().join(" ")
}

impl Ears for Whisper {
    fn load(&mut self) -> Result<()> {
        if self.model.is_none() {
            whisper_rs::install_logging_hooks();
            if !self.path.exists() || is_damaged(&self.path)? {
                download(&self.path)?;
                anyhow::ensure!(!is_damaged(&self.path)?, "the speech model keeps arriving damaged");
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
        let (mut judged, mut end) = (0, Endpoint::new(patience, self.room));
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
        self.room = end.floor;
        println!("loudest sound {:.4}, room {:.4}", end.loudest, end.floor.unwrap_or_default());
        Ok(if end.heard { shrink(&sound, microphone.rate, RATE) } else { Vec::new() })
    }

    fn transcribe(&mut self, sound: &[f32]) -> Result<String> {
        if sound.len() < RATE as usize / 4 {
            return Ok(String::new());
        }
        self.load()?;
        let mut state = self.model.as_ref().context("the speech model is missing")?.create_state()?;
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_n_threads(helpers(std::thread::available_parallelism().map_or(1, usize::from)));
        params.set_language(Some("en"));
        params.set_suppress_nst(true);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        let mut padded = sound.to_vec();
        padded.resize(sound.len().max(RATE as usize * 11 / 10), 0.0);
        params.set_audio_ctx(positions(padded.len()));
        params.set_temperature_inc(0.0);
        state.full(params, &padded)?;
        Ok(words(&state.as_iter().map(|segment| segment.to_string()).collect::<String>()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listening_ends_a_second_after_speech() {
        let mut end = Endpoint::new(6.0, None);
        let levels = [[0.001; 5].as_slice(), &[0.1; 10], &[0.001; 30]].concat();
        let stopped = levels.into_iter().position(|level| end.finished(level)).unwrap();
        assert!((23..=26).contains(&stopped));
    }

    #[test]
    fn silence_ends_without_hearing_anything() {
        let mut end = Endpoint::new(6.0, None);
        assert_eq!((0..200).position(|_| end.finished(0.001)), Some(60));
        assert!(!end.heard);
    }

    #[test]
    fn a_quiet_voice_is_heard_even_when_it_starts_at_once() {
        let mut end = Endpoint::new(6.0, Some(0.001));
        assert!([[0.004; 10], [0.001; 10]].concat().into_iter().any(|level| end.finished(level)) && end.heard);
    }

    #[test]
    fn a_noisy_room_is_not_a_voice() {
        let mut end = Endpoint::new(6.0, None);
        let hum = [0.02, 0.024, 0.018, 0.022].into_iter().cycle();
        assert_eq!(hum.take(200).position(|level| end.finished(level)), Some(60));
        assert!(!end.heard);
    }

    #[test]
    fn the_speech_model_looks_no_further_than_the_sound() {
        let seconds = [1, 5, 15, 20, 40].map(|seconds| positions(seconds * RATE as usize));
        assert_eq!(seconds, [384, 384, 800, 1050, 1500]);
    }

    #[test]
    fn hearing_leaves_half_the_processor_to_the_camera_and_the_face() {
        assert_eq!([1, 2, 4, 8, 16].map(helpers), [1, 1, 2, 4, 4]);
    }

    #[test]
    fn a_damaged_speech_model_is_noticed() {
        let folder = tempfile::tempdir().unwrap();
        let [usual, own] = [USUAL_MODEL, "ggml-my-own.bin"].map(|name| folder.path().join(name));
        for path in [&usual, &own] {
            std::fs::write(path, "not a model").unwrap();
        }
        assert!(is_damaged(&usual).unwrap() && !is_damaged(&own).unwrap());
    }

    #[test]
    fn noises_are_not_words() {
        assert_eq!(words(" [BLANK_AUDIO] Hello there. (music)"), "Hello there.");
    }
}
