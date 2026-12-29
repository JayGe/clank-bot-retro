use clank::character::Character;
use clank::config::{Config, HOME, Settings};
use clank::face::{Canvas, Face, SCREEN};
use clank::neck::Neck;
use clank::state::{Card, Company, Mood, Phase, Sender, View};
use std::fmt::Write;
use std::path::PathBuf;

const RATE: usize = 24;
const SIZE: f32 = 720.0;

struct Scene {
    seconds: f32,
    turn: (f32, f32),
    view: View,
}

fn scene(seconds: f32, turn: (f32, f32), view: View) -> Scene {
    Scene { seconds, turn, view }
}

fn whole_and_apart(idle: &View) -> Vec<Scene> {
    let feels = |mood: Mood| View { mood, ..idle.clone() };
    vec![
        scene(1.3, (24.0, -3.0), View { company: Company::Bored, ..idle.clone() }),
        scene(0.9, (-34.0, 5.0), feels(Mood::Surprised)),
        scene(1.0, (10.0, 0.0), feels(Mood::Happy)),
        scene(0.8, (0.0, -2.0), feels(Mood::Curious)),
        scene(1.8, (0.0, 0.0), feels(Mood::Surprised)),
        scene(5.0, (0.0, 0.0), feels(Mood::Neutral)),
        scene(5.8, (0.0, 0.0), feels(Mood::Curious)),
        scene(2.2, (0.0, 0.0), feels(Mood::Smug)),
    ]
}

fn new_tricks(idle: &View) -> (Vec<Scene>, Vec<Scene>) {
    let says = |mood: Mood, words: &str| View { phase: Phase::Speaking, mood, caption: words.into(), ..idle.clone() };
    let hears = |words: &str| View { phase: Phase::Listening, caption: words.into(), ..idle.clone() };
    let morning = View { clock: "08:15".into(), weather: "12°  rain".into(), ..idle.clone() };
    let home = vec![
        scene(1.4, (8.0, 3.0), morning),
        scene(2.6, (-4.0, -3.0), says(Mood::Happy, "Good morning, Sam! Rain today. Take the umbrella.")),
        scene(1.0, (-8.0, 2.0), hears("You: turn the lamp off")),
        scene(2.6, (12.0, -2.0), says(Mood::Smug, "Darkness. My best side.")),
    ];
    let homework = vec![
        scene(1.2, (-6.0, 2.0), hears("You: what's 7 times 8?")),
        scene(2.6, (8.0, -4.0), says(Mood::Curious, "You know 7 times 7. What's one more 7?")),
    ];
    (home, homework)
}

fn what_he_does(idle: &View) -> Vec<Scene> {
    let says = |mood: Mood, words: &str| View { phase: Phase::Speaking, mood, caption: words.into(), ..idle.clone() };
    let hears = |phase: Phase, words: &str| View { phase, caption: words.into(), ..idle.clone() };
    let shows = |mood: Mood, from: Sender, title: &str, text: &str| View {
        mood,
        card: Some(Card { title: title.into(), text: text.into(), from }),
        ..idle.clone()
    };
    vec![
        scene(1.0, (-10.0, 3.0), hears(Phase::Listening, "")),
        scene(0.8, (4.0, 2.0), hears(Phase::Thinking, "You: anything I should know?")),
        scene(1.6, (6.0, -3.0), says(Mood::Smug, "Your coffee is cold.")),
        scene(0.9, (18.0, 0.0), View { mood: Mood::Surprised, ..idle.clone() }),
        scene(2.3, (-16.0, 2.0), says(Mood::Happy, "Sam. You're back. I counted the minutes.")),
        scene(
            3.2,
            (0.0, -2.0),
            shows(Mood::Curious, Sender::Bot, "Chief of Staff", "Your 3 pm moved to 4. I told Sam."),
        ),
        scene(1.0, (-26.0, -6.0), hears(Phase::Listening, "You: watch my print")),
        scene(2.4, (24.0, 6.0), shows(Mood::Surprised, Sender::Clank, "Your print looks like spaghetti. Go look.", "")),
        scene(1.4, (4.0, 0.0), says(Mood::Smug, "And another thing about smart speakers...")),
        scene(1.8, (-4.0, -4.0), View { mood: Mood::Offended, ..idle.clone() }),
        scene(1.0, (4.0, 2.0), hears(Phase::Listening, "You: switch to Claude")),
        scene(2.2, (2.0, 0.0), says(Mood::Happy, "Done. Still me.")),
        scene(3.2, (-6.0, 0.0), View { mood: Mood::Love, ..idle.clone() }),
    ]
}

fn main() -> anyhow::Result<()> {
    let folder = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "film".into()));
    std::fs::create_dir_all(&folder)?;
    let character = Character::load(&Config::from_settings(HOME.as_ref(), &Settings::default()))?;
    let (mut face, mut neck) = (Face::new(character.color), Neck::default());
    let mut screen = Canvas::new(SCREEN, SIZE / SCREEN.0)?;
    let (mut frame, mut moves) = (0usize, String::new());
    let idle = View { wake: Some("Clank".into()), clock: "09:41".into(), ..View::default() };
    let mut scenes = whole_and_apart(&idle);
    let (home, homework) = new_tricks(&idle);
    let mut known = what_he_does(&idle).into_iter();
    scenes.extend(known.by_ref().take(5));
    scenes.extend(home);
    scenes.extend(known.by_ref().take(5));
    scenes.extend(homework);
    scenes.extend(known);
    for scene in scenes {
        neck.nudge(scene.turn.0, scene.turn.1);
        for _ in 0..(scene.seconds * RATE as f32).round() as usize {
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
