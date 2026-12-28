use clank::face::{Canvas, DESK, Face, SCREEN, draw_desk};
use clank::neck::Neck;
use clank::state::{Mood, Phase, View};
use std::path::Path;
use std::time::Instant;

fn main() -> anyhow::Result<()> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let card = Some(("Finance asks".into(), "Lunch for two is $64. Book it for noon or one?".into()));
    let views = [
        ("offended", View { mood: Mood::Offended, caption: "A HomePod. On MY desk.".into(), ..View::default() }),
        ("card", View { mood: Mood::Curious, card, staff: "Finance needs you".into(), ..View::default() }),
        ("notice", View { mood: Mood::Happy, card: Some(("Inbox".into(), "Two urgent emails.".into())), ..View::default() }),
        ("long", View { mood: Mood::Smug, card: Some(("Finance".into(), "You spent $412 this week, $96 more than last week. Most of it was two restaurant bills and the printer filament. Rent goes out on Friday, and after that you still have about $1,830 until the end of the month.".into())), ..View::default() }),
        ("work", View { phase: Phase::Listening, loudness: 0.6, staff: "Finance: reading receipts".into(), ..View::default() }),
        ("speaking", View { mood: Mood::Smug, phase: Phase::Speaking, loudness: 0.5, ..View::default() }),
    ];
    let (mut screen, mut desk) = (Canvas::new(SCREEN, 2.0)?, Canvas::new(DESK, 2.0)?);
    for (index, (name, view)) in views.iter().enumerate() {
        Face::default().draw(&mut screen, view, 9.0);
        screen.save(&Path::new(&folder).join(format!("{name}.png")))?;
        let mut neck = Neck::default();
        neck.aim(index as f32 * 20.0, 10.0);
        neck.step(9.0);
        draw_desk(&mut desk, &screen, &neck);
    }
    desk.save(&Path::new(&folder).join("desk.png"))?;
    let (started, mut face) = (Instant::now(), Face::default());
    for frame in 0..60 {
        face.draw(&mut screen, &views[1].1, frame as f32 / 30.0);
        draw_desk(&mut desk, &screen, &Neck::default());
        std::hint::black_box(desk.pixels().sum::<u32>());
    }
    println!("one frame takes {:.1} ms", started.elapsed().as_secs_f32() * 1000.0 / 60.0);
    Ok(())
}
