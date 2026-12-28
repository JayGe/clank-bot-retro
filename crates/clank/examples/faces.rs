use clank::character::Character;
use clank::config::{Config, HOME, Settings};
use clank::face::{Canvas, Face, SCREEN};
use clank::state::{Mood, Phase, View};
use std::io::Cursor;

const ACROSS: u32 = 3;
const SIZE: u32 = 480;
const GAP: u32 = 16;

fn views() -> [(&'static str, View); 6] {
    let card = |title: &str, text: &str| Some((title.to_owned(), text.to_owned()));
    [
        ("clank", View { mood: Mood::Offended, caption: "A HomePod. On MY desk.".into(), ..View::default() }),
        (
            "clank",
            View { mood: Mood::Curious, card: card("Finance asks", "Lunch is $64. Noon or one?"), ..View::default() },
        ),
        ("clank", View { mood: Mood::Smug, phase: Phase::Speaking, loudness: 0.5, ..View::default() }),
        ("juno", View { mood: Mood::Happy, card: card("Inbox", "Two emails. Neither is urgent."), ..View::default() }),
        ("pip", View { mood: Mood::Surprised, caption: "Is that a NEW stapler?".into(), ..View::default() }),
        ("pip", View { mood: Mood::Love, caption: "You finished it!".into(), ..View::default() }),
    ]
}

fn main() -> anyhow::Result<()> {
    let target = std::env::args().nth(1).unwrap_or_else(|| "faces.png".into());
    let views = views();
    let down = (views.len() as u32).div_ceil(ACROSS);
    let mut sheet =
        image::RgbImage::from_pixel(ACROSS * (SIZE + GAP) - GAP, down * (SIZE + GAP) - GAP, [255; 3].into());
    let mut screen = Canvas::new(SCREEN, SIZE as f32 / SCREEN.0)?;
    for (index, (character, view)) in views.iter().enumerate() {
        let chosen = Settings::parse(&format!("CLANK_CHARACTER={character}"));
        let character = Character::load(&Config::from_settings(HOME.as_ref(), &chosen))?;
        Face::new(character.color).draw(&mut screen, view, 9.0);
        let (left, top) = (index as u32 % ACROSS * (SIZE + GAP), index as u32 / ACROSS * (SIZE + GAP));
        for (place, pixel) in screen.pixels().enumerate() {
            let [_, red, green, blue] = pixel.to_be_bytes();
            sheet.put_pixel(left + place as u32 % SIZE, top + place as u32 / SIZE, [red, green, blue].into());
        }
    }
    let mut png = Cursor::new(Vec::new());
    sheet.write_to(&mut png, image::ImageFormat::Png)?;
    std::fs::write(&target, png.into_inner())?;
    println!("Drew {target}");
    Ok(())
}
