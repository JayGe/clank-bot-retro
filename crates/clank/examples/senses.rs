use clank::audio::ears::{Ears, Whisper};
use clank::audio::sound::shrink;
use clank::config::{Config, HOME};
use std::time::Instant;

fn main() -> anyhow::Result<()> {
    let config = Config::load(HOME.as_ref());
    let file = std::env::args().nth(1).ok_or_else(|| anyhow::anyhow!("give a WAV file"))?;
    let mut wav = hound::WavReader::open(file)?;
    let rate = wav.spec().sample_rate;
    let sound = wav.samples::<i16>().map(|sample| sample.map(|sample| f32::from(sample) / 32768.0));
    let sound = shrink(&sound.collect::<Result<Vec<_>, _>>()?, rate, 16000);
    let (mut ears, started) = (Whisper::new(&config, "Clank"), Instant::now());
    ears.load()?;
    println!("ready in {:.1}s", started.elapsed().as_secs_f32());
    for _ in 0..2 {
        let started = Instant::now();
        let words = ears.transcribe(&sound)?;
        println!("heard in {:.2}s: {words}", started.elapsed().as_secs_f32());
    }
    Ok(())
}
