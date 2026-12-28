use clank::character::Character;
use clank::config::{Config, HOME, Settings};
use clank::face::{Canvas, Face, SCREEN};
use clank::neck::Neck;
use clank::state::{Card, Mood, Phase, Sender, View};
use std::fmt::Write;
use std::path::PathBuf;

const RATE: usize = 15;
const SIZE: f32 = 720.0;

struct Scene {
    seconds: f32,
    turn: (f32, f32),
    view: View,
}

fn scenes() -> Vec<Scene> {
    let wake = Some("Clank".to_owned());
    let idle = View { wake, clock: "09:41".into(), ..View::default() };
    let card =
        Card { title: "Chief of Staff".into(), text: "Your 3 pm moved to 4. I told Sam.".into(), from: Sender::Bot };
    let said = |words: &str| words.to_owned();
    vec![
        Scene { seconds: 1.4, turn: (30.0, 0.0), view: idle.clone() },
        Scene { seconds: 1.3, turn: (-30.0, 4.0), view: View { phase: Phase::Listening, ..idle.clone() } },
        Scene {
            seconds: 1.3,
            turn: (-14.0, 6.0),
            view: View { phase: Phase::Thinking, caption: said("You: anything I should know?"), ..idle.clone() },
        },
        Scene {
            seconds: 1.5,
            turn: (14.0, -6.0),
            view: View { phase: Phase::Speaking, mood: Mood::Happy, caption: said("One thing."), ..idle.clone() },
        },
        Scene { seconds: 2.4, turn: (0.0, 0.0), view: View { card: Some(card), mood: Mood::Curious, ..idle.clone() } },
        Scene {
            seconds: 1.5,
            turn: (0.0, -4.0),
            view: View { mood: Mood::Smug, caption: said("You're welcome."), ..idle.clone() },
        },
        Scene { seconds: 0.6, turn: (0.0, 0.0), view: idle },
    ]
}

fn main() -> anyhow::Result<()> {
    let folder = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "film".into()));
    std::fs::create_dir_all(&folder)?;
    let character = Character::load(&Config::from_settings(HOME.as_ref(), &Settings::default()))?;
    let (mut face, mut neck) = (Face::new(character.color), Neck::default());
    let mut screen = Canvas::new(SCREEN, SIZE / SCREEN.0)?;
    let (mut frame, mut moves) = (0usize, String::new());
    for scene in scenes() {
        neck.nudge(scene.turn.0, scene.turn.1);
        for _ in 0..(scene.seconds * RATE as f32) as usize {
            let now = frame as f32 / RATE as f32;
            let loudness = 0.45 + 0.45 * (now * 17.0).sin();
            neck.step(1.0 / RATE as f32);
            face.draw(&mut screen, &View { loudness, ..scene.view.clone() }, now);
            frame += 1;
            screen.save(&folder.join(format!("{frame:04}.png")))?;
            let (pan, tilt) = neck.at();
            writeln!(moves, "{pan:.2},{tilt:.2}")?;
        }
    }
    std::fs::write(folder.join("moves.csv"), moves)?;
    println!("Drew {frame} frames in {}", folder.display());
    Ok(())
}
