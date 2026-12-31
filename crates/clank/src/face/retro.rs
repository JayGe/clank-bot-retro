//! Shows Clank on an old black and white CRT, through an SDR TV transmitter.
//!
//! His face is drawn as usual, then made retro: down to 720x576 PAL, grey,
//! with scanlines, grain, flicker and now and then a burst of static or a
//! torn line. The frames are written to `hacktv` as Y4M video, one per step,
//! and `hacktv` turns them into a PAL-I picture on the SDR.

use crate::audio::bridge::Bridge;
use crate::body::Body;
use crate::character::Character;
use crate::config::Config;
use crate::face::{Canvas, Face, SCREEN};
use crate::robot::Shared;
use anyhow::{Context, Result};
use std::io::Write;
use std::process::{Child, Command, Stdio};

/// PAL 625 lines, 25 frames a second: the picture the CRT expects.
const WIDTH: usize = 720;
const HEIGHT: usize = 576;
const FPS: u32 = 25;
/// How much of the top and bottom of his square face the 4:3 picture loses.
const CROP: f32 = 72.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EffectPhase {
    Show,
    /// Collapsing: horizontal first (lines squash into a line), then vertical.
    CollapseX,
    CollapseY,
    /// The bright dot at the centre, then dark.
    DotPulse,
    /// A dot peeking out a few times: grows a little, shrinks, grows again.
    Peek,
    /// Fully dark, waiting.
    Dark,
    /// Coming back on: grow out of the dot again.
    Return,
    /// Growing back out of the dot into a full picture.
    UnfoldY,
    UnfoldX,
    /// Full snow.
    Static,
}

/// Simple, repeatable noise: the same seed gives the same picture, so the
/// look can be tested.
struct Noise(u64);

impl Noise {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as u32
    }

    fn chance(&mut self, percent: f32) -> bool {
        (self.next() % 10000) as f32 / 100.0 < percent
    }
}

/// What the CRT can do on top of the face: show it, or perform a screen
/// effect the way an old tube would.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Effect {
    /// Show the face.
    #[default]
    Show,
    /// Collapse to a bright dot, go dark, and peek out with that dot a few
    /// times, then stay dark until told to show the face again.
    Hide,
    /// Full-screen snow for a moment: "sorry, I can't hear you".
    Static,
    /// Wake the tube back up from dark (dot grows back to a picture).
    Return,
}

/// One retro frame: grey pixels, one byte each, `WIDTH` wide and `HEIGHT` high.
pub struct Retro {
    gray: Vec<u8>,
    scan: Vec<f32>,
    noise: Noise,
    frame: u64,
    static_left: u32,
    phase: EffectPhase,
    phase_frame: u32,
}

impl Retro {
    pub fn new(seed: u64) -> Self {
        let scan = (0..HEIGHT).map(|y| if y % 2 == 0 { 1.0 } else { 0.42 }).collect();
        Self {
            gray: vec![0; WIDTH * HEIGHT],
            scan,
            noise: Noise::new(seed),
            frame: 0,
            static_left: 0,
            phase: EffectPhase::Show,
            phase_frame: 0,
        }
    }

    /// Asks the tube for an effect: hide (collapse, dark, peek), show snow,
    /// or come back.
    pub fn set_effect(&mut self, effect: Effect) {
        match effect {
            Effect::Show => {
                if self.phase != EffectPhase::Show {
                    self.phase = EffectPhase::Return;
                    self.phase_frame = 0;
                }
            }
            Effect::Hide => {
                if matches!(self.phase, EffectPhase::Show | EffectPhase::Return | EffectPhase::Static) {
                    self.phase = EffectPhase::CollapseX;
                    self.phase_frame = 0;
                }
            }
            Effect::Static => {
                if self.phase != EffectPhase::CollapseX
                    && self.phase != EffectPhase::CollapseY
                    && self.phase != EffectPhase::DotPulse
                {
                    self.phase = EffectPhase::Static;
                    self.phase_frame = 0;
                }
            }
            // Coming back from dark is explicit with Show; when visible it is a no-op.
            Effect::Return => {
                if self.phase != EffectPhase::Show {
                    self.phase = EffectPhase::Return;
                    self.phase_frame = 0;
                }
            }
        }
    }

    /// Fills the grey frame from a 720x720 face picture, then applies whatever
    /// screen effect the tube is doing.
    pub fn take(&mut self, face: &[u32]) {
        self.render_face(face);
        self.advance_effect();
    }

    fn render_face(&mut self, face: &[u32]) {
        let f = self.frame as f32;
        let base_glitch = 0.01 + 0.04 * (f * 0.013).sin().abs();
        let burst = if self.static_left == 0 && self.noise.chance(1.5) {
            self.static_left = 3 + self.noise.next() % 5;
            true
        } else {
            false
        };
        let static_this_frame = burst || self.static_left > 0;
        self.static_left = self.static_left.saturating_sub(1);

        let flicker = 0.94 + 0.06 * (self.noise.next() % 100) as f32 / 100.0;
        let tear = if self.noise.chance(base_glitch * 100.0) { (self.noise.next() % HEIGHT as u32) as usize } else { usize::MAX };

        for y in 0..HEIGHT {
            let source_y = ((y as f32 + CROP) * SCREEN.1 / HEIGHT as f32) as usize;
            let source_y = source_y.min(SCREEN.1 as usize - 1);
            let row = y * WIDTH;
            let scan = self.scan[y];
            let torn = y == tear;
            let shifted = if torn { (self.noise.next() % 17) as usize } else { 0 };
            for x in 0..WIDTH {
                let source_x = ((x + shifted) % WIDTH) * SCREEN.0 as usize / WIDTH;
                let pixel = face.get(source_y * SCREEN.0 as usize + source_x).copied().unwrap_or(0);
                let [r, g, b] = pixel.to_be_bytes()[1..].try_into().unwrap_or([0; 3]);
                let mut luma = 0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b);
                luma = (luma - 16.0) * 255.0 / 219.0;
                luma = luma * scan * flicker;
                if static_this_frame {
                    luma = 0.55 * luma + 0.45 * (self.noise.next() % 256) as f32;
                } else {
                    luma += ((self.noise.next() % 256) as f32 - 128.0) * 0.10;
                }
                self.gray[row + x] = luma.clamp(0.0, 255.0) as u8;
            }
        }
        self.frame = self.frame.wrapping_add(1);
    }

    /// Runs the effect machine one frame: collapse to a dot, sit dark, peek,
    /// unfold, or show full snow, overwriting `gray` with the result.
    fn advance_effect(&mut self) {
        let frame = self.phase_frame;
        self.phase_frame = self.phase_frame.saturating_add(1);
        // Effect lengths, in 25 fps frames.
        const COLLAPSE: u32 = 10;
        const DOT: u32 = 22;
        const PEEK: u32 = 34;
        const UNFOLD: u32 = 8;
        match self.phase {
            EffectPhase::Show => {}
            EffectPhase::Static => {
                // 25 fps * 2.4 s of snow.
                for pixel in &mut self.gray {
                    *pixel = (self.noise.next() % 256) as u8;
                }
                if frame >= 60 {
                    self.phase = EffectPhase::Show;
                    self.phase_frame = 0;
                }
            }
            EffectPhase::CollapseX => {
                // Squeeze the picture horizontally into a vertical line.
                let keep = 1.0 - frame as f32 / COLLAPSE as f32;
                let half = ((WIDTH as f32 * keep) / 2.0).max(1.0);
                let centre = WIDTH as f32 / 2.0;
                let mut out = vec![0u8; self.gray.len()];
                for y in 0..HEIGHT {
                    for x in 0..WIDTH {
                        let dx = (x as f32 - centre).abs();
                        if dx <= half {
                            let src = ((centre + (x as f32 - centre) / keep) as usize).min(WIDTH - 1);
                            let mut luma = self.gray[y * WIDTH + src] as f32;
                            if dx > half - 3.0 {
                                luma = luma.max(200.0);
                            }
                            out[y * WIDTH + x] = luma as u8;
                        }
                    }
                }
                self.gray = out;
                if frame >= COLLAPSE {
                    self.phase = EffectPhase::CollapseY;
                    self.phase_frame = 0;
                }
            }
            EffectPhase::CollapseY => {
                // The line shrinks into the centre, then becomes a bright dot.
                let keep = 1.0 - frame as f32 / COLLAPSE as f32;
                let half = ((HEIGHT as f32 * keep) / 2.0).max(1.0);
                let centre = HEIGHT as f32 / 2.0;
                let line = self.gray.clone();
                for y in 0..HEIGHT {
                    let dy = (y as f32 - centre).abs();
                    for x in 0..WIDTH {
                        self.gray[y * WIDTH + x] = if dy <= half {
                            // Keep the collapsed line's bright column.
                            let cx = WIDTH / 2;
                            let spread = (WIDTH as f32 / 2.0 * (1.0 - keep)).max(1.0);
                            if (x as f32 - cx as f32).abs() <= spread {
                                line[WIDTH / 2 * WIDTH + cx].max(180)
                            } else {
                                0
                            }
                        } else {
                            0
                        };
                    }
                }
                if frame >= COLLAPSE {
                    self.phase = EffectPhase::DotPulse;
                    self.phase_frame = 0;
                }
            }
            EffectPhase::DotPulse => {
                // A single bright dot, breathing slightly, then gone.
                self.gray.fill(0);
                let radius = if frame < 12 { 6.0 + frame as f32 * 0.4 } else { (18.0 - (frame - 12) as f32).max(0.0) };
                if radius > 0.0 {
                    dot(&mut self.gray, (WIDTH / 2) as i32, (HEIGHT / 2) as i32, radius);
                }
                if frame >= DOT {
                    self.phase = EffectPhase::Peek;
                    self.phase_frame = 0;
                }
            }
            EffectPhase::Peek => {
                // The dot peeks twice: grows a little, shrinks, grows again,
                // so the tube seems to be checking whether it is safe to
                // come back.
                self.gray.fill(0);
                let cycle = frame % 17;
                let radius = match cycle {
                    0..=6 => 3.0 + cycle as f32 * 1.2,
                    7..=10 => 11.0,
                    _ => (11.0 - (cycle - 10) as f32).max(2.0),
                };
                // A tiny horizontal wobble reads as peeking around.
                let wobble = if cycle < 8 { -(cycle as i32) } else { (cycle as i32 - 8) };
                dot(&mut self.gray, (WIDTH / 2) as i32 + wobble, (HEIGHT / 2) as i32, radius);
                if frame >= PEEK {
                    self.phase = EffectPhase::Dark;
                    self.phase_frame = 0;
                }
            }
            EffectPhase::Dark => {
                self.gray.fill(0);
            }
            EffectPhase::UnfoldY => {
                // Grow the dot back into a full picture, then unfold sideways.
                self.gray.fill(0);
                let keep = frame as f32 / UNFOLD as f32;
                let half = (HEIGHT as f32 / 2.0) * keep;
                let centre = HEIGHT as f32 / 2.0;
                let src = self.gray.clone();
                for y in 0..HEIGHT {
                    let dy = (y as f32 - centre).abs();
                    for x in 0..WIDTH {
                        self.gray[y * WIDTH + x] =
                            if dy <= half { src[(HEIGHT / 2) * WIDTH + x] } else { 0 };
                    }
                }
                if frame >= UNFOLD {
                    self.phase = EffectPhase::UnfoldX;
                    self.phase_frame = 0;
                }
            }
            EffectPhase::UnfoldX => {
                let keep = frame as f32 / UNFOLD as f32;
                let half = (WIDTH as f32 / 2.0) * keep;
                let centre = WIDTH as f32 / 2.0;
                for x in 0..WIDTH {
                    if (x as f32 - centre).abs() > half {
                        for y in 0..HEIGHT {
                            self.gray[y * WIDTH + x] = 0;
                        }
                    }
                }
                if frame >= UNFOLD {
                    self.phase = EffectPhase::Show;
                    self.phase_frame = 0;
                }
            }
            EffectPhase::Return => {
                // Asked to come back: the face grows out from the centre.
                let src = self.gray.clone();
                self.gray.fill(0);
                let keep = (frame as f32 / UNFOLD as f32).min(1.0);
                let half_y = (HEIGHT as f32 / 2.0) * keep;
                let half_x = (WIDTH as f32 / 2.0) * keep;
                let (centre_y, centre_x) = (HEIGHT as f32 / 2.0, WIDTH as f32 / 2.0);
                for y in 0..HEIGHT {
                    if (y as f32 - centre_y).abs() <= half_y {
                        for x in 0..WIDTH {
                            if (x as f32 - centre_x).abs() <= half_x {
                                self.gray[y * WIDTH + x] = src[y * WIDTH + x];
                            }
                        }
                    }
                }
                if frame >= UNFOLD {
                    self.phase = EffectPhase::Show;
                    self.phase_frame = 0;
                }
            }
        }
    }

    /// Is the tube dark (hidden), so the caller can tell it to come back?
    pub fn is_dark(&self) -> bool {
        matches!(self.phase, EffectPhase::Dark)
    }

    pub fn is_hidden(&self) -> bool {
        !matches!(self.phase, EffectPhase::Show)
    }

    pub fn gray(&self) -> &[u8] {
        &self.gray
    }

    /// The frame as Y4M video: all grey planes, then the two chroma planes at
    /// neutral 128 so a colour TV shows it in black and white.
    pub fn y4m(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(WIDTH * HEIGHT * 3 / 2 + 64);
        let _ = write!(out, "FRAME\n");
        out.extend_from_slice(&self.gray);
        out.resize(out.len() + WIDTH * HEIGHT / 2, 128);
        out
    }
}


/// Draws a soft bright dot onto the grey frame.
fn dot(gray: &mut [u8], cx: i32, cy: i32, radius: f32) {
    let r2 = radius * radius;
    let x0 = (cx as f32 - radius).floor() as i32;
    let x1 = (cx as f32 + radius).ceil() as i32;
    let y0 = (cy as f32 - radius).floor() as i32;
    let y1 = (cy as f32 + radius).ceil() as i32;
    for y in y0..=y1 {
        for x in x0..=x1 {
            if x < 0 || y < 0 || x >= WIDTH as i32 || y >= HEIGHT as i32 {
                continue;
            }
            let d2 = ((x - cx) as f32).powi(2) + ((y - cy) as f32).powi(2);
            if d2 <= r2 {
                let fall = (1.0 - (d2 / r2).sqrt()) * 60.0;
                let at = y as usize * WIDTH + x as usize;
                gray[at] = gray[at].max((150.0 + fall) as u8);
            }
        }
    }
}

fn y4m_header() -> String {
    format!("YUV4MPEG2 W{WIDTH} H{HEIGHT} F{FPS}:1 Ip A1:1 C420jpeg\n")
}

/// Runs `hacktv` and feeds it the muxed stream. Stopping drops it.
pub struct Tv {
    child: Child,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl Tv {
    /// Starts hacktv reading the muxed video+audio stream from its stdin.
    pub fn start(frequency: u64, gain: u8, stream: impl std::io::Read + Send + 'static) -> Result<Self> {
        let mut child = Command::new("hacktv")
            .args([
                "-m",
                "i",
                "-f",
                &frequency.to_string(),
                "-g",
                &gain.to_string(),
                "--nocolour",
                "-",
            ])
            .stdin(Stdio::piped())
            .spawn()
            .context("start hacktv: is it installed? (apt install hacktv)")?;
        let stdin = child.stdin.take().context("hacktv has no input")?;
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        crate::audio::bridge::pump(stream, stdin, stop.clone());
        Ok(Self { child, stop })
    }
}

impl Drop for Tv {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Shows his face on the TV, and sends his voice into the picture's sound,
/// until Clank stops, then stops the transmitter.
pub fn show(
    robot: &std::sync::Arc<Shared>,
    config: &Config,
    character: &Character,
    voice_slot: std::sync::Arc<std::sync::Mutex<Option<std::sync::Arc<Bridge>>>>,
    awake: impl Fn() -> bool,
) -> Result<()> {
    // Clank's speech goes into this pipe; ffmpeg muxes it with the video.
    let speech = std::env::temp_dir().join("clank-speech.fifo");
    let mut bridge = Bridge::open(speech)?;
    let mut body = Body::new(robot, config);
    let mut screen = Canvas::new(SCREEN, 1.0)?;
    let mut face = Face::new(character.color, config.lively);
    let mut retro = Retro::new(1);
    // Start the video stream and feed the first frames before hacktv looks:
    // hacktv opens its stdin at once and would otherwise see an empty stream.
    bridge.video(y4m_header().as_bytes())?;
    for _ in 0..3 {
        let (view, now) = body.step(robot);
        face.draw(&mut screen, &view, now);
        let pixels: Vec<u32> = screen.pixels().collect();
        retro.take(&pixels);
        bridge.video(&retro.y4m())?;
    }
    let stream = bridge.stream()?;
    let mut tv = Tv::start(config.rf_frequency, config.rf_gain, stream)?;
    if let Ok(mut slot) = voice_slot.lock() {
        *slot = Some(bridge.clone());
    }
    if let Ok(mut slot) = robot.tv_audio.lock() {
        *slot = Some(bridge.clone());
    }
    let step = std::time::Duration::from_secs_f32(1.0 / FPS as f32);
    let mut next = std::time::Instant::now();
    let mut last_effect = Effect::Show;
    while awake() {
        let (view, now) = body.step(robot);
        if view.effect != last_effect {
            last_effect = view.effect;
            retro.set_effect(view.effect);
        }
        face.draw(&mut screen, &view, now);
        let pixels: Vec<u32> = screen.pixels().collect();
        retro.take(&pixels);
        bridge.video(&retro.y4m())?;
        next += step;
        let left = next.saturating_duration_since(std::time::Instant::now());
        std::thread::sleep(left);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bars() -> Vec<u32> {
        let mut face = vec![0u32; SCREEN.0 as usize * SCREEN.1 as usize];
        for y in 0..SCREEN.1 as usize {
            for x in 0..SCREEN.0 as usize {
                let lit = x / 90 % 2 == 0;
                face[y * SCREEN.0 as usize + x] = if lit { 0x00f0_ece2 } else { 0x0010_1114 };
            }
        }
        face
    }

    #[test]
    fn a_bright_face_stays_bright_and_keeps_its_shape() {
        let mut retro = Retro::new(7);
        for _ in 0..10 {
            retro.take(&bars());
            let left: u32 = (0..HEIGHT).map(|y| u32::from(retro.gray()[y * WIDTH + 40])).sum();
            let right: u32 = (0..HEIGHT).map(|y| u32::from(retro.gray()[y * WIDTH + 130])).sum();
            assert!(left > right * 3, "the bright bars should stay brighter than the dark ones");
            assert!(retro.gray().iter().any(|&pixel| pixel > 120));
        }
    }

    #[test]
    fn the_same_seed_gives_the_same_look() {
        let run = |seed| {
            let mut retro = Retro::new(seed);
            for _ in 0..5 {
                retro.take(&bars());
            }
            retro.gray().to_vec()
        };
        assert_eq!(run(3), run(3));
        assert_ne!(run(3), run(4), "noise should change from frame to frame");
    }

    #[test]
    fn a_frame_is_pal_sized_and_neutral_chroma() {
        let mut retro = Retro::new(1);
        retro.take(&bars());
        let frame = retro.y4m();
        assert_eq!(&frame[..6], b"FRAME\n");
        assert_eq!(frame.len(), 6 + WIDTH * HEIGHT * 3 / 2);
        assert!(frame[6 + WIDTH * HEIGHT..].iter().all(|&byte| byte == 128));
    }

    #[test]
    fn every_row_is_one_of_the_scanlines() {
        let mut retro = Retro::new(2);
        retro.take(&bars());
        for y in 0..HEIGHT {
            let row = &retro.gray()[y * WIDTH..(y + 1) * WIDTH];
            assert!(row.iter().any(|&pixel| pixel > 40), "row {y} is blank");
        }
    }
}
