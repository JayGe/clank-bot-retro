use clank::character::Character;
use clank::config::{Config, HOME, Settings};
use clank::face::{Canvas, Face, SCREEN};
use clank::neck::Neck;
use clank::state::{Card, Mood, Phase, Rest, Sender, View};
use std::fmt::Write;
use std::path::{Path, PathBuf};

const RATE: usize = 24;
const SIZE: f32 = 720.0;
const SAME_GLANCES_AGAIN: f64 = 2.7 * 144.0;

#[derive(Clone)]
struct Scene {
    seconds: f32,
    turn: (f32, f32),
    view: View,
}

fn scene(seconds: f32, turn: (f32, f32), view: View) -> Scene {
    Scene { seconds, turn, view }
}

fn idle() -> View {
    View { clock: "09:41".into(), weather: "12°  rain".into(), watching: true, ..View::default() }
}

fn listens() -> View {
    View { phase: Phase::Listening, ..idle() }
}

fn heard(words: &str) -> View {
    View { phase: Phase::Thinking, caption: format!("You: {words}"), ..idle() }
}

fn says(mood: Mood, words: &str) -> View {
    View { phase: Phase::Speaking, mood, caption: words.into(), ..idle() }
}

fn waits(said: &View) -> View {
    View { phase: Phase::Listening, ..said.clone() }
}

fn rests(said: &View) -> View {
    View { phase: Phase::Idle, ..said.clone() }
}

fn reads(from: Sender, title: &str, text: &str) -> View {
    let card = Some(Card { title: title.into(), text: text.into(), from });
    View { phase: Phase::Speaking, mood: Mood::Curious, card, ..idle() }
}

fn feels(mood: Mood) -> View {
    View { mood, ..idle() }
}

fn talk(asked: &str, mood: Mood, answer: &str) -> Vec<Scene> {
    let said = says(mood, answer);
    vec![
        scene(0.7, (0.0, 0.0), listens()),
        scene(0.5, (0.0, 0.0), heard(asked)),
        scene(2.4, (0.0, 0.0), said.clone()),
        scene(1.2, (0.0, 0.0), waits(&said)),
    ]
}

fn hello() -> Vec<Scene> {
    let asleep = View { rest: Rest::Asked, watching: false, ..idle() };
    let mut scenes = talk("did you miss me?", Mood::Smug, "Oh. You're back. I barely noticed.");
    scenes[0].seconds = 0.6;
    scenes.insert(0, scene(0.7, (0.0, -8.0), asleep));
    scenes
}

fn milo() -> Vec<Scene> {
    talk("what's seven times eight?", Mood::Curious, "What is seven times seven? Then add one more seven.")
}

fn hero() -> Vec<Scene> {
    let mut scenes = talk("anything I should know?", Mood::Smug, "Your coffee is cold.");
    scenes.push(scene(1.6, (-14.0, 2.0), rests(&scenes[2].view)));
    scenes
}

fn phone() -> Vec<Scene> {
    let mut scenes = talk("where did I leave my phone?", Mood::Smug, "By your cup. Ten minutes ago.");
    scenes[3].seconds = 2.4;
    scenes
}

fn bots() -> Vec<Scene> {
    let later = |view: View| View { clock: "10:05".into(), ..view };
    let answer = later(reads(Sender::Bot, "Chief of staff", "Dentist booked. Tuesday at 10."));
    let working = View { staff: "Chief of staff is working".into(), busy: true, ..idle() };
    vec![
        scene(0.7, (0.0, 0.0), listens()),
        scene(0.5, (0.0, 0.0), heard("have my chief of staff book a dentist")),
        scene(1.5, (0.0, 0.0), says(Mood::Smug, "Passing it on.")),
        scene(1.7, (0.0, 0.0), working),
        scene(2.4, (0.0, 0.0), answer.clone()),
        scene(0.6, (0.0, 0.0), rests(&answer)),
    ]
}

fn print() -> Vec<Scene> {
    let later = |view: View| View { clock: "09:58".into(), still: true, ..view };
    let warning = later(reads(Sender::Clank, "Your print looks like spaghetti. Go look.", ""));
    vec![
        scene(0.7, (0.0, 0.0), listens()),
        scene(0.5, (0.0, 0.0), heard("watch my print")),
        scene(1.7, (0.0, 0.0), says(Mood::Curious, "I'll keep an eye on it.")),
        scene(1.5, (0.0, 0.0), later(idle())),
        scene(2.4, (0.0, 0.0), warning.clone()),
        scene(0.7, (0.0, 0.0), rests(&warning)),
    ]
}

fn duck() -> Vec<Scene> {
    let mut scenes = talk("I'm stuck. It worked yesterday.", Mood::Curious, "What changed since yesterday?");
    scenes[2].seconds = 1.8;
    scenes[3].seconds = 0.9;
    scenes.extend(talk("I moved the cable.", Mood::Smug, "Quack. It's the cable.").split_off(1));
    scenes
}

fn face() -> Vec<Scene> {
    talk("what is Sam doing today?", Mood::Offended, "I only tell people whose face I know.")
}

fn morning() -> Vec<Scene> {
    let early = |view: View| View { clock: "08:15".into(), ..view };
    let words =
        "Sam. You're up. I've been ready for hours. It's 12 degrees with rain, up to 14 today. Take an umbrella.";
    let said = early(says(Mood::Happy, words));
    vec![
        scene(0.7, (-24.0, 1.0), early(idle())),
        scene(5.0, (0.0, 0.0), said.clone()),
        scene(0.8, (0.0, 0.0), rests(&said)),
    ]
}

fn lamp() -> Vec<Scene> {
    talk("turn the desk lamp off", Mood::Smug, "Darkness. My best side.")
}

fn palm() -> Vec<Scene> {
    let said = says(Mood::Smug, "And another thing about that stapler. It always squeaks.");
    vec![scene(2.4, (0.0, 0.0), said.clone()), scene(2.6, (0.0, 0.0), rests(&said))]
}

fn switch() -> Vec<Scene> {
    talk("switch to Claude", Mood::Happy, "Switching. Still me.")
}

fn humor() -> Vec<Scene> {
    talk("set your humor to 100", Mood::Smug, "At last. Someone with taste.")
}

fn apart() -> Vec<Scene> {
    vec![
        scene(0.4, (0.0, 0.0), feels(Mood::Curious)),
        scene(1.2, (0.0, 0.0), feels(Mood::Surprised)),
        scene(4.8, (0.0, 0.0), idle()),
        scene(1.4, (0.0, 0.0), feels(Mood::Curious)),
        scene(0.8, (0.0, 0.0), feels(Mood::Smug)),
    ]
}

fn clips() -> [(&'static str, Vec<Scene>); 14] {
    [
        ("hello", hello()),
        ("milo", milo()),
        ("hero", hero()),
        ("phone", phone()),
        ("bots", bots()),
        ("print", print()),
        ("duck", duck()),
        ("face", face()),
        ("morning", morning()),
        ("lamp", lamp()),
        ("palm", palm()),
        ("switch", switch()),
        ("humor", humor()),
        ("apart", apart()),
    ]
}

fn draw(scenes: &[Scene], character: &Character, folder: &Path) -> anyhow::Result<usize> {
    std::fs::create_dir_all(folder.join("screen"))?;
    let (mut face, mut neck) = (Face::new(character.color, false), Neck::default());
    let mut screen = Canvas::new(SCREEN, SIZE / SCREEN.0)?;
    let (mut moves, mut marks, mut frames) = (String::new(), String::new(), 0);
    for start in [3.0, 3.0 + SAME_GLANCES_AGAIN] {
        let kept = start > SAME_GLANCES_AGAIN;
        frames = 0;
        for scene in scenes {
            if kept {
                writeln!(marks, "{}", frames + 1)?;
            }
            neck.face(scene.turn.0, scene.turn.1);
            neck.pose(scene.view.phase);
            for _ in 0..(scene.seconds * RATE as f32).round() as usize {
                let now = start + frames as f64 / RATE as f64;
                let loudness = 0.45 + 0.45 * (now as f32 * 17.0).sin();
                neck.step(1.0 / RATE as f32);
                face.draw(&mut screen, &View { loudness, ..scene.view.clone() }, now);
                frames += 1;
                if kept {
                    screen.save(&folder.join(format!("screen/{frames:04}.png")))?;
                    let (pan, tilt) = neck.at();
                    writeln!(moves, "{pan:.2},{tilt:.2}")?;
                }
            }
        }
    }
    std::fs::write(folder.join("moves.csv"), moves)?;
    std::fs::write(folder.join("marks.csv"), marks)?;
    Ok(frames)
}

fn main() -> anyhow::Result<()> {
    let mut given = std::env::args().skip(1);
    let folder = PathBuf::from(given.next().unwrap_or_else(|| "film".into()));
    let wanted: Vec<String> = given.collect();
    for (name, scenes) in clips() {
        if wanted.is_empty() || wanted.iter().any(|want| want == name) {
            let who = Settings::parse(if name == "milo" { "CLANK_CHARACTER=milo" } else { "" });
            let character = Character::load(&Config::from_settings(HOME.as_ref(), &who))?;
            let frames = draw(&scenes, &character, &folder.join(name))?;
            println!("{name}: {frames} frames, {:.1} seconds", frames as f32 / RATE as f32);
        }
    }
    Ok(())
}
