use anyhow::{Context, Result, ensure};
use clank::face::{ACTS, Act, Canvas, Face, Kind, SCREEN};
use clank::state::{Company, Mood, Phase, Rest, View};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

const RATE: f32 = 30.0;
const TILE: f32 = 200.0;
const TILES: usize = 4;
const ROW: f32 = 252.0;
const COLUMN: f32 = 850.0;
const PAPER: [u8; 3] = [240, 236, 226];
const INK: [u8; 3] = [16, 17, 20];
const QUIET: [u8; 3] = [120, 122, 128];

struct Scene {
    act: &'static Act,
    takes: Vec<(f32, Option<(f32, View)>)>,
    before: (f32, View),
    during: (f32, View),
    after: (f32, View),
    cuts: Vec<(f32, f32)>,
    stills: [f32; TILES],
}

fn idle() -> View {
    View { clock: "15:20".into(), weather: "12°  rain".into(), ..View::default() }
}

fn says(mood: Mood) -> View {
    View { phase: Phase::Speaking, mood, ..idle() }
}

fn bored() -> View {
    View { company: Company::Bored, watching: true, ..idle() }
}

fn sees_you() -> View {
    View { company: Company::Here, mood: Mood::Happy, ..bored() }
}

fn hears() -> View {
    View { phase: Phase::Listening, ..idle() }
}

fn stage(act: &'static Act) -> [(f32, View); 3] {
    match act.name {
        "Laugh" => [(0.8, idle()), (2.4, says(Mood::Happy)), (1.0, View { mood: Mood::Happy, ..idle() })],
        "Phew" => [(0.8, idle()), (4.0, says(Mood::Neutral)), (1.0, idle())],
        "Got it" => {
            let thinks = View { phase: Phase::Thinking, ..idle() };
            [(1.4, hears()), (9.0, thinks.clone()), (2.0, thinks)]
        }
        "Double take" => [(1.2, bored()), (9.0, sees_you()), (1.6, sees_you())],
        "Caught playing" => [(2.4, bored()), (9.0, sees_you()), (1.4, sees_you())],
        "Morning stretch" => {
            let dawn = View { clock: "07:00".into(), ..idle() };
            [(1.0, View { rest: Rest::Night, ..dawn.clone() }), (9.0, dawn.clone()), (1.2, dawn)]
        }
        "Nodding off" => [(0.8, View { watching: true, ..idle() }), (30.0, bored()), (1.0, bored())],
        "Eleven eleven" => {
            let clock = View { clock: "11:11".into(), ..idle() };
            [(0.8, clock.clone()), (9.0, clock.clone()), (0.8, clock)]
        }
        "Boop" => [(1.4, idle()), (9.0, hears()), (1.5, hears())],
        _ if act.kind == Kind::Expression => [(0.8, idle()), (2.4, says(Mood::Neutral)), (1.4, idle())],
        _ if act.kind == Kind::Bored => [(0.8, bored()), (30.0, bored()), (1.2, bored())],
        _ => [(0.8, idle()), (40.0, idle()), (0.8, idle())],
    }
}

fn cuts(name: &str) -> Vec<(f32, f32)> {
    match name {
        "Nodding off" => vec![(5.2, 11.0)],
        "Keep-up" => vec![(0.7, 3.0), (6.2, 9.9)],
        "Pong" => vec![(0.9, 4.0), (7.0, 12.0)],
        "Corner" => vec![(9.3, 14.3)],
        "The fly" => vec![(3.6, 6.2), (7.7, 11.0)],
        "Pushing the wall" => vec![(2.4, 6.6), (8.4, 9.9)],
        "Pebbles" => vec![(2.2, 3.6), (6.0, 10.4)],
        "Kaomoji" => vec![(2.2, 8.2)],
        "Heads or tails" => vec![(0.5, 3.4), (6.3, 9.3)],
        "Eleven eleven" => vec![(0.4, 3.0), (4.6, 6.9)],
        "Staring contest" => vec![(0.8, 1.4), (9.8, 15.1)],
        _ => vec![(0.0, f32::MAX)],
    }
}

fn stills(name: &str) -> [f32; TILES] {
    match name {
        "Doubtful" => [0.05, 0.2, 0.7, 1.4],
        "Wink" => [0.1, 0.4, 0.75, 1.0],
        "Laugh" => [0.15, 0.37, 0.6, 0.8],
        "Phew" => [0.4, 1.0, 2.2, 3.5],
        "Got it" => [0.0, 0.18, 0.47, 1.1],
        "Double take" => [0.0, 0.28, 0.95, 1.5],
        "Caught playing" => [0.0, 0.22, 0.75, 1.6],
        "Morning stretch" => [0.0, 0.85, 1.6, 2.03],
        "Nodding off" => [3.0, 5.9, 6.25, 7.1],
        "Keep-up" => [1.4, 6.35, 6.9, 9.5],
        "Pong" => [2.4, 7.7, 8.5, 9.4],
        "Corner" => [3.0, 10.1, 10.6, 11.3],
        "The fly" => [2.0, 6.9, 7.8, 10.2],
        "Pushing the wall" => [1.2, 3.3, 4.0, 7.6],
        "Pebbles" => [1.3, 3.5, 6.4, 7.8],
        "Eleven eleven" => [0.7, 2.5, 5.0, 5.55],
        "Kaomoji" => [1.0, 3.8, 5.2, 6.6],
        "Heads or tails" => [0.85, 1.15, 3.0, 7.75],
        "Staring contest" => [3.0, 10.8, 12.4, 13.8],
        _ => [0.0, 0.12, 0.45, 1.0],
    }
}

fn scene(act: &'static Act) -> Scene {
    let [before, during, after] = stage(act);
    let result = |caption: &str| Some((1.8, View { caption: caption.into(), ..says(Mood::Neutral) }));
    let takes = match act.name {
        "Boop" => vec![(1.0, None)],
        "Keep-up" => vec![(0.4, None)],
        "Corner" => vec![(0.4, None), (0.0, None)],
        "Heads or tails" => vec![(0.0, result("Heads.")), (1.0, result("Tails."))],
        _ => vec![(0.0, None)],
    };
    Scene { act, takes, before, during, after, cuts: cuts(act.name), stills: stills(act.name) }
}

impl Scene {
    fn play(&self, mut show: impl FnMut(&Canvas, f32) -> Result<()>) -> Result<f32> {
        let mut shown = 0.0;
        for (pick, result) in &self.takes {
            shown += self.take(*pick, result.as_ref(), |screen, time| show(screen, shown + time))?;
        }
        Ok(shown)
    }

    fn take(
        &self,
        pick: f32,
        result: Option<&(f32, View)>,
        mut show: impl FnMut(&Canvas, f32) -> Result<()>,
    ) -> Result<f32> {
        let (mut face, mut screen) = (Face::default(), Canvas::new(SCREEN, 1.0)?);
        face.play_by_hand(None, 0.0);
        let keep_up = ACTS.into_iter().find(|act| act.name == "Keep-up").context("no Keep-up")?;
        let steps = |seconds: f32| (seconds * RATE) as usize;
        let settle = 30;
        let start = steps(self.before.0);
        let acts = (0..steps(self.during.0)).take_while(|step| self.act.runs(*step as f32 / RATE, pick)).count();
        let ends = start + acts;
        let frames = ends + steps(self.after.0);
        for frame in 0..frames + settle {
            let now = 1.0 + frame as f64 / f64::from(RATE);
            let time = frame.checked_sub(settle);
            if self.act.name == "Caught playing" && frame == 0 {
                face.play_by_hand(Some((keep_up, 0.0)), now);
            }
            if time == Some(start) {
                face.play_by_hand(Some((self.act, pick)), now);
            }
            if time == Some(ends) {
                face.play_by_hand(None, now);
            }
            let view = match time {
                Some(time) if time >= ends => &self.after.1,
                Some(time) if time >= start => {
                    result.filter(|(from, _)| time >= start + steps(*from)).map_or(&self.during.1, |(_, view)| view)
                }
                _ => &self.before.1,
            };
            let loudness = if view.phase == Phase::Speaking { 0.25 + 0.25 * (now as f32 * 17.0).sin() } else { 0.0 };
            face.draw(&mut screen, &View { loudness, ..view.clone() }, now);
            if let Some(time) = time {
                show(&screen, time as f32 / RATE)?;
            }
        }
        Ok(frames as f32 / RATE)
    }
}

struct Film(Child);

impl Film {
    fn new(path: &Path) -> Result<Self> {
        let input = "-y -v error -f rawvideo -pix_fmt rgb24 -s 720x720 -r 30 -i - -vf scale=480:480:flags=lanczos";
        let output = "-c:v libx264 -crf 16 -pix_fmt yuv420p -movflags +faststart";
        let mut ffmpeg = Command::new("ffmpeg");
        ffmpeg.args(input.split(' ')).args(output.split(' ')).arg(path).stdin(Stdio::piped());
        Ok(Self(ffmpeg.spawn()?))
    }

    fn add(&mut self, screen: &Canvas) -> Result<()> {
        let bytes: Vec<u8> = screen.pixels().flat_map(|pixel| pixel.to_be_bytes().into_iter().skip(1)).collect();
        Ok(self.0.stdin.as_mut().context("ffmpeg is closed")?.write_all(&bytes)?)
    }

    fn finish(mut self) -> Result<()> {
        drop(self.0.stdin.take());
        ensure!(self.0.wait()?.success(), "ffmpeg failed");
        Ok(())
    }
}

fn group(kind: Kind) -> &'static str {
    match kind {
        Kind::Expression => "Expression",
        Kind::Reaction => "Reaction",
        Kind::Bored => "Bored",
        Kind::Egg => "Easter egg",
    }
}

fn named(screen: &Canvas, act: &Act) -> Result<Canvas> {
    let mut named = Canvas::new(SCREEN, 1.0)?;
    named.paste(screen, 0.0, 0.0, 1.0);
    for (words, y, size) in [(group(act.kind), 536.0, 24.0), (act.name, 564.0, 36.0)] {
        let left = SCREEN.0 - 44.0 - named.text_width(words, size);
        named.text(words, left, y, size, QUIET);
    }
    Ok(named)
}

fn main() -> Result<()> {
    let folder = PathBuf::from(std::env::args().nth(1).context("say which folder the clips go in")?);
    let singles = folder.join("singles");
    std::fs::create_dir_all(&singles)?;
    let wanted: Vec<String> = std::env::args().skip(2).collect();
    let acts = ACTS.into_iter().filter(|act| wanted.is_empty() || wanted.iter().any(|name| name == act.name));
    let acts: Vec<&'static Act> = acts.collect();
    let rows = acts.len().div_ceil(2);
    let mut sheet = Canvas::new((COLUMN * 2.0 + 20.0, ROW * rows as f32 + 20.0), 1.0)?;
    sheet.clear(PAPER);
    let mut all = Film::new(&folder.join("all.mp4"))?;
    for (index, act) in acts.into_iter().enumerate() {
        let scene = scene(act);
        let file = format!("{:02}-{}.mp4", index + 1, act.name.to_lowercase().replace(' ', "-"));
        let mut single = Film::new(&singles.join(file))?;
        let (left, top) = (20.0 + COLUMN * (index / rows) as f32, 20.0 + ROW * (index % rows) as f32);
        sheet.text(&format!("{}  ({})", act.name, group(act.kind)), left, top + TILE + 4.0, 26.0, INK);
        let mut tile = 0;
        let seconds = scene.play(|screen, time| {
            single.add(&named(screen, act)?)?;
            if scene.cuts.iter().any(|(from, to)| (*from..*to).contains(&time)) {
                all.add(&named(screen, act)?)?;
            }
            if tile < TILES && time + 0.001 >= scene.before.0 + scene.stills[tile] {
                sheet.paste(screen, left + (TILE + 6.0) * tile as f32, top, TILE / SCREEN.0);
                tile += 1;
            }
            Ok(())
        })?;
        single.finish()?;
        println!("{}: {:.1} s", act.name, seconds);
    }
    all.finish()?;
    sheet.save(&folder.join("sheet.png"))
}
