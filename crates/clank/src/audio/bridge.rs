//! Carries Clank's voice into the retro TV picture.
//!
//! `hacktv` plays the picture and the sound of one input together. In retro
//! mode Clank sends its frames and its speech to an `ffmpeg` child, which
//! muxes both into one NUT stream. A pump thread copies that stream into
//! `hacktv`'s stdin, and `hacktv` puts the sound on the TV's sound carrier.

use anyhow::{Context, Result};
use std::io::{Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::fs::FileTypeExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

/// The sound rate the TV picture carries.
pub const RATE: u32 = 48_000;
const CHANNELS: u16 = 1;
/// 20 ms of sound at 48 kHz: one pump slice.
const PUMP_SLICE_MS: usize = 20;

/// Muxes video and speech into one stream.
pub struct Bridge {
    child: Child,
    video: Mutex<Option<std::process::ChildStdin>>,
    /// Everything he says goes through this queue, and one thread feeds the
    /// pipe: a write into a full pipe must never stall the picture loop.
    queued: std::sync::mpsc::Sender<Vec<u8>>,
    speech: PathBuf,
    out: Mutex<Option<std::process::ChildStdout>>,
    stop: Arc<AtomicBool>,
}

impl Bridge {
    /// Starts an `ffmpeg` that reads Y4M video on its stdin and raw 48 kHz
    /// speech from a named pipe, and writes NUT to its stdout.
    pub fn open(speech: PathBuf) -> Result<Arc<Self>> {
        make_fifo(&speech)?;
        let mut child = Command::new("ffmpeg")
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "yuv4mpegpipe",
                "-i",
                "pipe:0",
                "-probesize",
                "32",
                "-analyzeduration",
                "0",
                "-f",
                "s16le",
                "-ar",
                &RATE.to_string(),
                "-ac",
                &CHANNELS.to_string(),
                "-i",
                &speech.to_string_lossy(),
                "-map",
                "0:v",
                "-map",
                "1:a",
                "-c:v",
                "rawvideo",
                "-c:a",
                "pcm_s16le",
                "-f",
                "nut",
                "pipe:1",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .context("start ffmpeg for the retro TV (is it installed?)")?;
        // Open the write end read-write so it never blocks waiting for the
        // reader and keeps a reader alive, so ffmpeg sees speech as it comes.
        let mut audio = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(0)
            .open(&speech)
            .with_context(|| format!("open speech pipe {}", speech.display()))?;
        // One thread feeds the speech pipe: it sends what Clank says as it
        // arrives, and a slice of silence whenever the queue is quiet, so the
        // muxer never waits for sound and the transmitter never runs dry.
        let (queued, queue) = std::sync::mpsc::channel::<Vec<u8>>();
        let stop = Arc::new(AtomicBool::new(false));
        let (stopper, mut writer) = (stop.clone(), audio);
        std::thread::Builder::new()
            .name("clank speech pump".into())
            .spawn(move || {
                let slice = vec![0u8; RATE as usize / 1000 * PUMP_SLICE_MS * 2];
                while !stopper.load(Ordering::Relaxed) {
                    let piece = match queue.recv_timeout(std::time::Duration::from_millis(PUMP_SLICE_MS as u64)) {
                        Ok(bytes) => bytes,
                        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => slice.clone(),
                        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
                    };
                    if writer.write_all(&piece).is_err() {
                        return;
                    }
                }
            })
            .context("start speech pump")?;
        let video = child.stdin.take().context("ffmpeg video pipe")?;
        let out = child.stdout.take().context("ffmpeg has no output")?;
        Ok(Arc::new(Self {
            child,
            video: Mutex::new(Some(video)),
            queued,
            speech,
            out: Mutex::new(Some(out)),
            stop,
        }))
    }

    /// The NUT stream from ffmpeg.
    pub fn stream(&self) -> Result<impl Read + Send + 'static> {
        let out = self.out.lock().map_err(|_| anyhow::anyhow!("output lock poisoned"))?.take();
        out.context("ffmpeg has no output")
    }

    /// Sends a Y4M frame to ffmpeg.
    pub fn video(&self, frame: &[u8]) -> Result<()> {
        let mut guard = self.video.lock().map_err(|_| anyhow::anyhow!("video bridge lock poisoned"))?;
        let stdin = guard.as_mut().context("video bridge closed")?;
        stdin.write_all(frame).context("ffmpeg stopped")?;
        stdin.flush()?;
        Ok(())
    }

    /// Sends speech at Clank's rate (24 kHz) to the TV's sound. The samples
    /// are queued and the pump thread writes them, so the caller never waits.
    pub fn speech(&self, samples: &[f32], rate: u32) -> Result<()> {
        let out = resample(samples, rate, RATE);
        let bytes: Vec<u8> = out.iter().flat_map(|s| to_i16(*s).to_le_bytes()).collect();
        let _ = self.queued.send(bytes);
        Ok(())
    }

    pub fn path(&self) -> &PathBuf {
        &self.speech
    }
}

impl Drop for Bridge {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        drop(self.video.lock().ok().and_then(|mut guard| guard.take()));
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_file(&self.speech);
    }
}

fn make_fifo(path: &PathBuf) -> Result<()> {
    match std::fs::metadata(path) {
        Ok(meta) if meta.file_type().is_fifo() => return Ok(()),
        Ok(_) => {
            std::fs::remove_file(path)?;
        }
        Err(_) => {}
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let status = Command::new("mkfifo").arg(path).status().context("run mkfifo (is it installed?)")?;
    anyhow::ensure!(status.success(), "mkfifo failed for {}", path.display());
    Ok(())
}

/// Copies bytes from `reader` into `writer` until either closes.
pub fn pump(mut reader: impl Read + Send + 'static, mut writer: impl Write + Send + 'static, stop: Arc<AtomicBool>) {
    thread::Builder::new()
        .name("clank tv pump".into())
        .spawn(move || {
            let mut buffer = [0u8; 64 * 1024];
            while !stop.load(Ordering::Relaxed) {
                let read = match reader.read(&mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(read) => read,
                };
                if writer.write_all(&buffer[..read]).is_err() {
                    break;
                }
            }
        })
        .ok();
}

fn to_i16(sample: f32) -> i16 {
    (sample.clamp(-1.0, 1.0) * 32767.0) as i16
}

/// Linear interpolation from `from` Hz to `to` Hz.
fn resample(samples: &[f32], from: u32, to: u32) -> Vec<f32> {
    if samples.is_empty() || from == to {
        return samples.to_vec();
    }
    let ratio = from as f64 / to as f64;
    let count = (samples.len() as f64 / ratio).ceil() as usize;
    (0..count)
        .map(|i| {
            let at = i as f64 * ratio;
            let lo = (at.floor() as usize).min(samples.len() - 1);
            let hi = (lo + 1).min(samples.len() - 1);
            let frac = at - lo as f64;
            (samples[lo] as f64 * (1.0 - frac) + samples[hi] as f64 * frac) as f32
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resampling_keeps_the_length_and_level() {
        let sound: Vec<f32> = (0..2400).map(|n| (n as f32 * 0.05).sin()).collect();
        let up = resample(&sound, 24_000, 48_000);
        assert_eq!(up.len(), 4800);
        assert!(up.iter().map(|s| s.abs()).fold(0.0, f32::max) > 0.5);
    }

    #[test]
    fn resampling_the_same_rate_is_a_copy() {
        let sound = vec![0.1, 0.2, 0.3];
        assert_eq!(resample(&sound, 24_000, 48_000).len(), 6);
        assert_eq!(resample(&sound, 48_000, 48_000), sound);
    }
}
