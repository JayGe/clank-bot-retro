mod canvas;
pub mod desk;
mod eyes;
pub mod remote;
pub mod retro;
pub mod window;

use crate::face::canvas::{Area, BLACK, Bent, CORAL, GREEN, GREY, RED, Rgb, SOFT, WHITE, Word};
pub use crate::face::canvas::{Canvas, SCREEN};
use crate::face::eyes::{Eyes, Place};
use crate::state::{Card, Phase, Rest, Sender, View};

const COLORS: [Rgb; 6] = [CORAL, [95, 168, 211], [108, 194, 74], [236, 180, 72], [169, 132, 220], [224, 122, 160]];
const EDGE: f32 = 44.0;
const ACROSS: f32 = SCREEN.0 - 2.0 * EDGE;
const CAMERA_ON: &str = "Camera on";
const BADGE: f32 = 92.0;

fn words(text: &str, color: Rgb) -> impl Iterator<Item = Word> {
    text.split_whitespace().map(move |word| (word.to_owned(), color))
}

pub struct Face(Eyes);

impl Default for Face {
    fn default() -> Self {
        Self::new(CORAL)
    }
}

impl Face {
    pub fn new(accent: Rgb) -> Self {
        Self(Eyes::new(accent))
    }

    pub fn draw(&mut self, canvas: &mut Canvas, view: &View, now: f32) {
        canvas.clear(BLACK);
        if view.rest != Rest::Awake {
            return asleep(canvas, view);
        }
        let corner = Place { x: 590.0, y: 578.0, scale: 0.34, toward: Some((-60.0, -40.0)) };
        let place = if let Some(photo) = &view.photo {
            let fit = (ACROSS / photo.width() as f32).min(380.0 / photo.height() as f32);
            let (width, height) = (photo.width() as f32 * fit, photo.height() as f32 * fit);
            canvas.image(photo, 360.0 - width / 2.0, 214.0 - height / 2.0, fit, fit);
            corner
        } else if let Some(shown) = &view.card {
            card(canvas, shown, now);
            corner
        } else {
            let y = if view.caption.is_empty() { 326.0 } else { 262.0 };
            Place { x: 360.0, y, scale: 1.3, toward: None }
        };
        self.0.draw(canvas, view, now, &place);
        status(canvas, view, self.0.accent);
    }
}

fn color_of(name: &str) -> Rgb {
    let sum = name.bytes().fold(7usize, |sum, letter| sum.wrapping_mul(31).wrapping_add(usize::from(letter)));
    COLORS[sum % COLORS.len()]
}

fn badge(canvas: &mut Canvas, card: &Card, now: f32) {
    let color = color_of(card.title.split_whitespace().next().unwrap_or_default());
    let (x, y) = (EDGE + BADGE / 2.0, EDGE + BADGE / 2.0);
    if card.from == Sender::App {
        canvas.rounded(EDGE, EDGE, BADGE, BADGE, 30.0, color);
        let letter: String = card.title.chars().take(1).flat_map(char::to_uppercase).collect();
        let wide = canvas.text_width(&letter, 60.0);
        return canvas.text(&letter, x - wide / 2.0, y - 36.0, 60.0, BLACK);
    }
    canvas.circle(x, y, BADGE / 2.0, color, None);
    let look = (now * 0.8).sin() * 5.0;
    for side in [-1.0, 1.0] {
        let eye = Bent {
            x: x + 13.0 + side * 10.0 + look,
            y: y - 8.0,
            across: 2.5,
            down: -13.0,
            bend: 0.0,
            thick: 9.0,
            open: 1.0,
        };
        canvas.bent(&eye, BLACK);
    }
}

fn card(canvas: &mut Canvas, card: &Card, now: f32) {
    let color = color_of(card.title.split_whitespace().next().unwrap_or_default());
    let title: Vec<Word> = words(&card.title, if card.from == Sender::Clank { WHITE } else { color }).collect();
    if card.from == Sender::Clank {
        let whole = Area { x: EDGE, y: 40.0, width: ACROSS, height: 440.0 };
        return canvas.message(&title, &whole, &[96.0, 84.0, 72.0, 60.0, 50.0, 42.0]);
    }
    badge(canvas, card, now);
    let beside = Area { x: EDGE + BADGE + 24.0, y: EDGE + 18.0, width: ACROSS - BADGE - 24.0, height: 60.0 };
    canvas.message(&title, &beside, &[48.0, 40.0, 32.0]);
    let below = Area { x: EDGE, y: 170.0, width: ACROSS, height: 340.0 };
    let text: Vec<Word> = words(&card.text, WHITE).collect();
    canvas.message(&text, &below, &[72.0, 60.0, 50.0, 42.0, 36.0]);
}

fn asleep(canvas: &mut Canvas, view: &View) {
    for side in [-1.0, 1.0] {
        let lid =
            Bent { x: 360.0 + side * 135.0, y: 330.0, across: 130.0, down: 0.0, bend: 30.0, thick: 16.0, open: 1.0 };
        canvas.bent(&lid, GREY);
    }
    let width = canvas.seven_segment_width(&view.clock, 84.0);
    canvas.seven_segment(&view.clock, 360.0 - width / 2.0, 470.0, 84.0, GREY);
    let width = canvas.text_width(&view.weather, 34.0);
    canvas.text(&view.weather, 360.0 - width / 2.0, 568.0, 34.0, GREY);
    if view.muted {
        canvas.text("Not listening or watching", EDGE, 650.0, 30.0, RED);
    }
}

fn is_calm(view: &View) -> bool {
    view.phase == Phase::Idle && view.caption.is_empty() && view.card.is_none() && view.photo.is_none()
}

fn clock(canvas: &mut Canvas, view: &View) {
    let time = canvas.seven_segment_width(&view.clock, 56.0);
    let gap = if view.weather.is_empty() { 0.0 } else { 28.0 };
    let weather = canvas.text_width(&view.weather, 34.0);
    let left = (SCREEN.0 - time - gap - weather) / 2.0;
    canvas.seven_segment(&view.clock, left, 536.0, 56.0, SOFT);
    canvas.text(&view.weather, left + time + gap, 553.0, 34.0, GREY);
}

fn status(canvas: &mut Canvas, view: &View, accent: Rgb) {
    let caption: Vec<Word> = words(&view.caption, SOFT).collect();
    let across = if view.photo.is_some() { 400.0 } else { ACROSS };
    canvas.message(&caption, &Area { x: EDGE, y: 478.0, width: across, height: 158.0 }, &[42.0, 36.0, 30.0, 26.0]);
    let hello = format!("Say \"Hi {}\"", view.wake.as_deref().unwrap_or_default());
    let (label, color) = match view.phase {
        _ if view.muted => ("Not listening or watching", RED),
        Phase::Idle => (view.wake.as_ref().map_or("Press to talk", |_| hello.as_str()), GREY),
        Phase::Listening => ("Listening", GREEN),
        Phase::Thinking => ("Thinking", GREY),
        Phase::Looking => ("Camera on", RED),
        Phase::Speaking => ("Press to interrupt", GREY),
    };
    let live = color != GREY;
    if live {
        let swell = if view.phase == Phase::Listening { 5.0 * view.loudness } else { 0.0 };
        canvas.circle(EDGE + 8.0, 668.0, 9.0 + swell, color, None);
    }
    let left = if live { EDGE + 30.0 } else { EDGE };
    canvas.text(label, left, 650.0, 30.0, color);
    let mut used = left + canvas.text_width(label, 30.0);
    if view.watching {
        canvas.circle(used + 34.0, 668.0, 9.0, RED, None);
        let shade = if view.phase == Phase::Idle { GREY } else { RED };
        canvas.text(CAMERA_ON, used + 56.0, 650.0, 30.0, shade);
        used += 56.0 + canvas.text_width(CAMERA_ON, 30.0);
    }
    if is_calm(view) {
        clock(canvas, view);
    }
    if view.card.is_none() && !(is_calm(view) && view.staff.is_empty()) {
        let (corner, color) = if view.staff.is_empty() { (&view.clock, GREY) } else { (&view.staff, accent) };
        let corner = canvas.shortened(corner, SCREEN.0 - EDGE - used - 40.0, 26.0);
        let right = SCREEN.0 - EDGE - canvas.text_width(&corner, 26.0);
        canvas.text(&corner, right, 653.0, 26.0, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Mood;

    #[test]
    fn every_mood_has_its_own_face() {
        let mut faces: Vec<Vec<u32>> = Vec::new();
        for (name, mood) in Mood::ALL {
            let mut canvas = Canvas::new(SCREEN, 1.0).unwrap();
            let view = View { mood, ..View::default() };
            Face::default().draw(&mut canvas, &view, 1.0);
            let pixels: Vec<u32> = canvas.pixels().collect();
            assert!(name == "neutral" || !faces.contains(&pixels), "{name} looks like another mood");
            faces.push(pixels);
        }
    }

    #[test]
    fn a_character_has_its_own_color() {
        let view = View { staff: "Inbox is working".into(), ..View::default() };
        let drawn = |color: Rgb| {
            let mut canvas = Canvas::new(SCREEN, 1.0).unwrap();
            Face::new(color).draw(&mut canvas, &view, 1.0);
            canvas.pixels().filter(|pixel| pixel.to_be_bytes()[1..] == color).count()
        };
        assert!(drawn([95, 168, 211]) > 50 && drawn(CORAL) > 50);
    }

    #[test]
    fn a_message_is_as_large_as_it_can_be_and_never_reaches_the_eyes() {
        let lowest = |text: &str| {
            let mut canvas = Canvas::new(SCREEN, 1.0).unwrap();
            let area = Area { x: 44.0, y: 34.0, width: 632.0, height: 316.0 };
            canvas.message(&words(text, WHITE).collect::<Vec<_>>(), &area, &[72.0, 35.0]);
            canvas.pixels().collect::<Vec<_>>().iter().rposition(|pixel| *pixel != 0).unwrap() / 720
        };
        assert!(lowest("Tea") > 34 + 40);
        assert!((250..350).contains(&lowest(&"endless ".repeat(200))));
    }

    #[test]
    fn long_text_stays_on_the_screen_and_says_something() {
        let drawn = |title: &str, text: &str, staff: &str| {
            let card = Card { title: title.into(), text: text.into(), from: Sender::App };
            let card = staff.is_empty().then_some(card);
            let mut canvas = Canvas::new(SCREEN, 1.0).unwrap();
            let view = View { card, staff: staff.into(), wake: Some("Clank".into()), ..View::default() };
            Face::default().draw(&mut canvas, &view, 1.0);
            canvas.pixels().collect::<Vec<_>>()
        };
        let lit = |pixels: &[u32], across: std::ops::Range<usize>, down: std::ops::Range<usize>| {
            down.flat_map(|y| across.clone().map(move |x| y * 720 + x)).filter(|at| pixels[*at] != 0x0010_1114).count()
        };
        let link =
            drawn("Post", "Track https://www.example.com/track/parcel/1234567890/abcdefghij/today?code=4411", "");
        assert_eq!(lit(&link, 690..720, 0..720), 0);
        let title = drawn("com.example.averyverylongapplicationname Alerts", "Hi", "");
        assert!(lit(&title, 300..690, 60..120) > 50 && lit(&title, 690..720, 0..720) == 0);
        let staff = drawn("", "", "Finance: reading your statements, Inbox: looking for the invoice");
        let canvas = Canvas::new(SCREEN, 1.0).unwrap();
        let after = (EDGE + canvas.text_width("Say \"Hi Clank\"", 30.0)) as usize + 4;
        assert_eq!(lit(&staff, after..after + 30, 650..690), 0, "two Bots cover the words beside them");
    }

    #[test]
    fn emoji_never_become_broken_boxes() {
        let canvas = Canvas::new(SCREEN, 1.0).unwrap();
        let missing = |letter: &char| ab_glyph::Font::glyph_id(canvas.font_for(*letter), *letter).0 == 0;
        assert_eq!(canvas.drawable("🙂❤\u{fe0f}👍🏽🎉😂🫠").collect::<String>(), "😊❤👍🎉😂•");
        assert!(!"😊❤👍🎉😂•".chars().any(|letter| missing(&letter)));
    }

    #[test]
    fn the_robot_always_admits_that_its_camera_is_on() {
        let reds = |view: View| {
            let mut canvas = Canvas::new(SCREEN, 1.0).unwrap();
            Face::default().draw(&mut canvas, &view, 1.0);
            canvas.pixels().filter(|pixel| *pixel == 0x00e6_463c).count()
        };
        for phase in [Phase::Idle, Phase::Listening, Phase::Thinking, Phase::Speaking] {
            assert!(reds(View { phase, watching: true, staff: "x".repeat(300), ..View::default() }) > 200);
            assert_eq!(reds(View { phase, ..View::default() }), 0);
        }
    }

    #[test]
    fn asleep_he_shows_only_the_time_and_a_muted_microphone() {
        let drawn = |muted: bool| {
            let mut canvas = Canvas::new(SCREEN, 1.0).unwrap();
            let view = View { rest: Rest::Asked, clock: "22:41".into(), muted, ..View::default() };
            Face::default().draw(&mut canvas, &view, 1.0);
            let pixels: Vec<u32> = canvas.pixels().collect();
            (pixels.contains(&0x00f0_ece2), pixels.contains(&0x0078_7a80), pixels.contains(&0x00e6_463c))
        };
        assert_eq!((drawn(false), drawn(true)), ((false, true, false), (false, true, true)));
    }

    #[test]
    fn the_time_and_the_weather_are_large_only_while_nothing_else_is_shown() {
        let middle = |view: View| {
            let mut canvas = Canvas::new(SCREEN, 1.0).unwrap();
            Face::default().draw(&mut canvas, &View { clock: "08:15".into(), ..view }, 1.0);
            let pixels: Vec<u32> = canvas.pixels().collect();
            (530..610).flat_map(|y| (0..450).map(move |x| y * 720 + x)).filter(|at| pixels[*at] != 0x0010_1114).count()
        };
        let time = middle(View::default());
        assert!(time > 200 && middle(View { weather: "12°  rain".into(), ..View::default() }) > time + 100);
        assert_eq!(middle(View { phase: Phase::Thinking, ..View::default() }), 0);
        let card = Card { title: "Tea".into(), text: String::new(), from: Sender::Clank };
        assert_eq!(middle(View { card: Some(card), ..View::default() }), 0);
    }

    #[test]
    fn long_words_stay_inside_the_screen() {
        let mut canvas = Canvas::new(SCREEN, 1.0).unwrap();
        let view = View { caption: "endless ".repeat(200), staff: "x".repeat(300), ..View::default() };
        Face::default().draw(&mut canvas, &view, 1.0);
        for from in [Sender::Bot, Sender::App, Sender::Clank] {
            let text = format!("{} 日本 🙂 {}", "x".repeat(300), "endless ".repeat(200));
            let card = Some(Card { title: "🙂 endless ".repeat(9), text, from });
            Face::default().draw(&mut canvas, &View { card, ..View::default() }, 1.0);
        }
    }
}
