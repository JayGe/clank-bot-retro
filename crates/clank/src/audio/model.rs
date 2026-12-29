use crate::config::Config;
use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

pub const RATE: u32 = 16000;
const USUAL_MODEL: &str = "ggml-base.en-q8_0.bin";
const USUAL_FINGERPRINT: &str = "a4d4a0768075e13cfd7e19df3ae2dbc4a68d37d36a7dad45e8410c9a34f8c87e";
const POSITIONS_A_SECOND: usize = 50;
const FEWEST_POSITIONS: usize = 256;
const SECOND_TRY_POSITIONS: usize = 768;
const MOST_POSITIONS: usize = 1500;
const MOST_TOKENS_A_SECOND: usize = 8;
const SPARE_TOKENS: usize = 16;
const MOST_HELPERS: usize = 4;
const LONGEST_PHRASE: usize = 12;
const STUCK_AFTER: usize = 4;

pub struct Model(WhisperContext);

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

fn positions(samples: usize, fewest: usize) -> i32 {
    let needed = samples * POSITIONS_A_SECOND / RATE as usize + POSITIONS_A_SECOND;
    needed.clamp(fewest, MOST_POSITIONS) as i32
}

fn most_tokens(samples: usize) -> i32 {
    (samples * MOST_TOKENS_A_SECOND / RATE as usize + SPARE_TOKENS) as i32
}

fn helpers(cores: usize) -> i32 {
    (cores / 2).clamp(1, MOST_HELPERS) as i32
}

fn words(text: &str) -> String {
    let noise = |word: &&str| !word.starts_with(['[', '(', '*']) && !word.ends_with([']', ')', '*']);
    text.split_whitespace().filter(noise).collect::<Vec<_>>().join(" ")
}

fn before_stuck(text: &str) -> Option<String> {
    let said: Vec<&str> = text.split_whitespace().collect();
    let same: Vec<String> = said.iter().map(|word| crate::speech::bare(word)).collect();
    let stuck_at = |start: usize, length: usize| {
        let phrases = same[start..].chunks_exact(length);
        phrases.take_while(|phrase| *phrase == &same[start..start + length]).count() >= STUCK_AFTER
    };
    (0..said.len()).find_map(|start| {
        let length = (1..=LONGEST_PHRASE.min(said.len() - start)).find(|length| stuck_at(start, *length))?;
        Some(said[..start + length].join(" "))
    })
}

impl Model {
    pub fn file(config: &Config) -> PathBuf {
        config.data("models").join(format!("ggml-{}.bin", config.whisper))
    }

    pub fn load(path: &Path) -> Result<Self> {
        whisper_rs::install_logging_hooks();
        if !path.exists() || is_damaged(path)? {
            download(path)?;
            anyhow::ensure!(!is_damaged(path)?, "the speech model keeps arriving damaged");
        }
        Ok(Self(WhisperContext::new_with_params(path, WhisperContextParameters::default())?))
    }

    pub fn words(&self, sound: &[f32]) -> Result<String> {
        if sound.len() < RATE as usize / 4 {
            return Ok(String::new());
        }
        let mut padded = sound.to_vec();
        padded.resize(sound.len().max(RATE as usize * 11 / 10), 0.0);
        let heard = self.guess(&padded, FEWEST_POSITIONS)?;
        if before_stuck(&heard).is_none() {
            return Ok(heard);
        }
        let heard = self.guess(&padded, SECOND_TRY_POSITIONS)?;
        Ok(before_stuck(&heard).unwrap_or(heard))
    }

    fn guess(&self, sound: &[f32], fewest_positions: usize) -> Result<String> {
        let mut state = self.0.create_state()?;
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_n_threads(helpers(std::thread::available_parallelism().map_or(1, usize::from)));
        params.set_language(Some("en"));
        params.set_suppress_nst(true);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        params.set_single_segment(true);
        params.set_max_tokens(most_tokens(sound.len()));
        params.set_audio_ctx(positions(sound.len(), fewest_positions));
        params.set_temperature_inc(0.0);
        state.full(params, sound)?;
        Ok(words(&state.as_iter().map(|segment| segment.to_string()).collect::<String>()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_speech_model_looks_no_further_than_the_sound() {
        let seconds = [1, 5, 15, 20, 40].map(|seconds| positions(seconds * RATE as usize, FEWEST_POSITIONS));
        assert_eq!(seconds, [256, 300, 800, 1050, 1500]);
    }

    #[test]
    fn a_second_of_sound_never_becomes_a_page_of_words() {
        assert_eq!([1, 5, 20].map(|seconds| most_tokens(seconds * RATE as usize)), [24, 56, 176]);
    }

    #[test]
    fn a_stuck_speech_model_is_noticed_and_people_who_repeat_themselves_are_not() {
        for (heard, kept) in [
            ("Good Good Good Good Good Good Good", "Good"),
            ("Stop. Stop. stop, Stop.", "Stop."),
            ("Hey Clank, no way. No way. No way. No way. No", "Hey Clank, no way."),
        ] {
            assert_eq!(before_stuck(heard).as_deref(), Some(kept));
        }
        for heard in ["", "No, no, no.", "Set a timer for 10 minutes.", "Very, very good. Very good."] {
            assert_eq!(before_stuck(heard), None, "{heard}");
        }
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
