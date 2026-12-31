use crate::fetch::Remote;
use anyhow::{Error, Result};
use flate2::read::GzDecoder;
use std::io::Read;
use std::path::Path;
use tinyasr::{Files, Models, Transcription, Vad, VadState};

pub const RATE: u32 = tinyasr::SAMPLE_RATE;
const PAGE: &str = "TelegramMessenger/TinyASR/resolve/0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239/models";
const WORDS: Remote = Remote {
    page: PAGE,
    file: "en-es-it-pt.tzf.gz",
    fingerprint: "7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20",
};
const VOICES: Remote = Remote {
    page: PAGE,
    file: "silero_vad.onnx.gz",
    fingerprint: "4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13",
};
const HELPERS: usize = 2;
const BEAM: usize = 4;
const NAME_HINT: f32 = 3.0;
const A_VOICE: f32 = 0.6;
const MOMENT: usize = 512;
const SILENCE_AFTER: usize = RATE as usize * 3 / 10;

pub struct Model {
    models: Models,
    voices: Vad,
    phrases: [String; 2],
}

pub struct Detector<'model> {
    voices: &'model Vad,
    state: VadState,
    waiting: Vec<f32>,
}

impl Detector<'_> {
    pub fn hears_voice(&mut self, sound: &[f32]) -> bool {
        self.waiting.extend(sound);
        let (moments, rest) = self.waiting.as_chunks::<MOMENT>();
        let sure = moments.iter().map(|moment| self.voices.chunk(&mut self.state, moment)).fold(0.0, f32::max);
        self.waiting = rest.to_vec();
        sure > A_VOICE
    }
}

fn unpacked(packed: &[u8]) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    GzDecoder::new(packed).read_to_end(&mut bytes)?;
    Ok(bytes)
}

impl Model {
    pub fn load(folder: &Path, name: &str) -> Result<Self> {
        let (words, voices) = (unpacked(&WORDS.bytes(folder)?)?, unpacked(&VOICES.bytes(folder)?)?);
        let mut models = Models::load(Files { asr: &words, vad: &voices }).map_err(Error::msg)?;
        models.set_threads(HELPERS);
        let voices = Vad::from_onnx(&voices).map_err(Error::msg)?;
        Ok(Self { models, voices, phrases: [format!("Hey {name}"), name.into()] })
    }

    pub fn detector(&self) -> Detector<'_> {
        Detector { voices: &self.voices, state: VadState::new(), waiting: Vec::new() }
    }

    pub fn words(&self, sound: &[f32]) -> Result<String> {
        let mut listening = Transcription::new(&self.models, "en", BEAM).map_err(Error::msg)?;
        listening.set_context_phrases(&self.phrases.each_ref().map(String::as_str), NAME_HINT);
        listening.push(sound);
        listening.push(&[0.0; SILENCE_AFTER]);
        listening.finish();
        Ok(listening.flatten().map(|word| word.text).collect::<Vec<_>>().join(" "))
    }
}
