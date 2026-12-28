pub mod desk;
pub mod window;

use crate::state::{Mood, Phase, Rest, View};
use ab_glyph::{Font, FontRef, PxScale, ScaleFont, point};
use anyhow::Result;
use std::f32::consts::PI;
use tiny_skia::{
    Color, FillRule, FilterQuality, LineCap, Paint, PathBuilder, Pixmap, PixmapPaint, PremultipliedColorU8, Rect,
    Stroke, Transform,
};

pub const SCREEN: (f32, f32) = (720.0, 720.0);

type Rgb = [u8; 3];
const LEADING: f32 = 1.16;
const BLACK: Rgb = [16, 17, 20];
const WHITE: Rgb = [240, 236, 226];
const CORAL: Rgb = [226, 112, 72];
const GREY: Rgb = [120, 122, 128];
const SOFT: Rgb = [215, 213, 207];
const RED: Rgb = [230, 70, 60];
const GREEN: Rgb = [90, 200, 130];
const EDGE: f32 = 44.0;
const ACROSS: f32 = SCREEN.0 - 2.0 * EDGE;

pub struct Canvas {
    map: Pixmap,
    scale: f32,
    font: FontRef<'static>,
    spare: FontRef<'static>,
}

type Word = (String, Rgb);

struct Area {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

fn paint(color: Rgb) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color_rgba8(color[0], color[1], color[2], 255);
    paint.anti_alias = true;
    paint
}

impl Canvas {
    pub fn new(size: (f32, f32), scale: f32) -> Result<Self> {
        let (width, height) = ((size.0 * scale) as u32, (size.1 * scale) as u32);
        let map = Pixmap::new(width, height).ok_or_else(|| anyhow::anyhow!("the picture has no size"))?;
        let font = FontRef::try_from_slice(include_bytes!("../../assets/BricolageGrotesque-Medium.ttf"))?;
        let spare = FontRef::try_from_slice(epaint_default_fonts::UBUNTU_LIGHT)?;
        Ok(Self { map, scale, font, spare })
    }

    pub fn size(&self) -> (usize, usize) {
        (self.map.width() as usize, self.map.height() as usize)
    }

    pub fn pixels(&self) -> impl Iterator<Item = u32> {
        let channel = |value: u8, shift: u32| u32::from(value) << shift;
        self.map.pixels().iter().map(move |p| channel(p.red(), 16) | channel(p.green(), 8) | channel(p.blue(), 0))
    }

    pub fn save(&self, path: &std::path::Path) -> Result<()> {
        Ok(self.map.save_png(path)?)
    }

    fn clear(&mut self, color: Rgb) {
        self.map.fill(Color::from_rgba8(color[0], color[1], color[2], 255));
    }

    fn draw(&mut self, shape: PathBuilder, color: Rgb, stroke: Option<f32>) {
        let Some(path) = shape.finish() else { return };
        let transform = Transform::from_scale(self.scale, self.scale);
        match stroke {
            Some(width) => {
                let stroke = Stroke { width, line_cap: LineCap::Round, ..Stroke::default() };
                self.map.stroke_path(&path, &paint(color), &stroke, transform, None);
            }
            None => self.map.fill_path(&path, &paint(color), FillRule::Winding, transform, None),
        }
    }

    fn polygon(&mut self, points: &[(f32, f32)], color: Rgb) {
        let mut shape = PathBuilder::new();
        for (index, (x, y)) in points.iter().enumerate() {
            if index == 0 { shape.move_to(*x, *y) } else { shape.line_to(*x, *y) }
        }
        shape.close();
        self.draw(shape, color, None);
    }

    fn circle(&mut self, x: f32, y: f32, radius: f32, color: Rgb, stroke: Option<f32>) {
        let mut shape = PathBuilder::new();
        shape.push_circle(x, y, radius);
        self.draw(shape, color, stroke);
    }

    fn rounded(&mut self, x: f32, y: f32, width: f32, height: f32, radius: f32, color: Rgb) {
        let (right, bottom, r) = (x + width, y + height, radius.min(width / 2.0).min(height / 2.0));
        let mut shape = PathBuilder::new();
        shape.move_to(x + r, y);
        shape.line_to(right - r, y);
        shape.quad_to(right, y, right, y + r);
        shape.line_to(right, bottom - r);
        shape.quad_to(right, bottom, right - r, bottom);
        shape.line_to(x + r, bottom);
        shape.quad_to(x, bottom, x, bottom - r);
        shape.line_to(x, y + r);
        shape.quad_to(x, y, x + r, y);
        shape.close();
        self.draw(shape, color, None);
    }

    fn curve(&mut self, x: f32, y: f32, width: f32, bend: f32, thick: f32) {
        let mut shape = PathBuilder::new();
        shape.move_to(x - width / 2.0, y);
        shape.quad_to(x, y + bend, x + width / 2.0, y);
        self.draw(shape, WHITE, Some(thick));
    }

    fn image(&mut self, picture: &Pixmap, x: f32, y: f32, across: f32, down: f32) {
        let paint = PixmapPaint { quality: FilterQuality::Bilinear, ..PixmapPaint::default() };
        let place = Transform::from_scale(across * self.scale, down * self.scale);
        let place = place.post_translate(x * self.scale, y * self.scale);
        self.map.draw_pixmap(0, 0, picture.as_ref(), &paint, place, None);
    }

    fn font_for(&self, letter: char) -> &FontRef<'static> {
        if self.font.glyph_id(letter).0 == 0 { &self.spare } else { &self.font }
    }

    fn text_width(&self, text: &str, size: f32) -> f32 {
        let advance = |letter: char| {
            let font = self.font_for(letter).as_scaled(PxScale::from(size));
            font.h_advance(font.glyph_id(letter))
        };
        text.chars().map(advance).sum()
    }

    fn text(&mut self, text: &str, x: f32, y: f32, size: f32, color: Rgb) {
        let scale = PxScale::from(size * self.scale);
        let mut pen = point(x * self.scale, y * self.scale + self.font.as_scaled(scale).ascent());
        for letter in text.chars() {
            let font = self.font_for(letter).clone();
            let font = font.as_scaled(scale);
            let id = font.glyph_id(letter);
            if let Some(shape) = font.outline_glyph(id.with_scale_and_position(scale, pen)) {
                let corner = shape.px_bounds().min;
                shape.draw(|dx, dy, cover| self.blend(corner.x + dx as f32, corner.y + dy as f32, color, cover));
            }
            pen.x += font.h_advance(id);
        }
    }

    fn blend(&mut self, x: f32, y: f32, color: Rgb, cover: f32) {
        let (width, height) = (self.map.width(), self.map.height());
        if x < 0.0 || y < 0.0 || x as u32 >= width || y as u32 >= height {
            return;
        }
        let pixel = &mut self.map.pixels_mut()[(y as u32 * width + x as u32) as usize];
        let mix = |new: u8, old: u8| {
            (f32::from(old) + (f32::from(new) - f32::from(old)) * cover.clamp(0.0, 1.0)).round() as u8
        };
        let [red, green, blue] =
            [mix(color[0], pixel.red()), mix(color[1], pixel.green()), mix(color[2], pixel.blue())];
        *pixel = PremultipliedColorU8::from_rgba(red, green, blue, 255).unwrap_or(*pixel);
    }

    fn wrap(&self, words: &[Word], width: f32, size: f32) -> Vec<Vec<Word>> {
        let (mut rows, mut used) = (vec![Vec::new()], 0.0);
        let space = self.text_width(" ", size);
        for word in words {
            let wide = self.text_width(&word.0, size);
            if used > 0.0 && used + space + wide > width {
                rows.push(Vec::new());
                used = 0.0;
            }
            used += if used > 0.0 { space + wide } else { wide };
            rows.last_mut().into_iter().for_each(|row| row.push(word.clone()));
        }
        rows
    }

    fn message(&mut self, words: &[Word], area: &Area, sizes: &[f32]) {
        let most = |size: f32| (area.height / (size * LEADING)) as usize;
        let fits = |size: &f32| {
            self.wrap(words, area.width, *size).len() <= most(*size)
                && words.iter().all(|word| self.text_width(&word.0, *size) <= area.width)
        };
        let size = sizes.iter().copied().find(fits).or(sizes.last().copied()).unwrap_or(30.0);
        let mut rows = self.wrap(words, area.width, size);
        if rows.len() > most(size) {
            rows.truncate(most(size));
            rows.last_mut().and_then(|row| row.last_mut()).into_iter().for_each(|word| word.0 = "…".into());
        }
        for (index, row) in rows.iter().enumerate() {
            let (mut x, y) = (area.x, area.y + index as f32 * size * LEADING);
            for (word, color) in row {
                self.text(word, x, y, size, *color);
                x += self.text_width(&format!("{word} "), size);
            }
        }
    }
}

fn words(text: &str, color: Rgb) -> impl Iterator<Item = Word> {
    text.split_whitespace().map(move |word| (word.to_owned(), color))
}

pub struct Face {
    accent: Rgb,
    next_blink: f32,
    blink_from: f32,
    gaze: (f32, f32),
}

struct Look {
    x: f32,
    y: f32,
    scale: f32,
    mood: Mood,
}

impl Default for Face {
    fn default() -> Self {
        Self::new(CORAL)
    }
}

impl Face {
    pub fn new(accent: Rgb) -> Self {
        Self { accent, next_blink: 0.0, blink_from: 0.0, gaze: (0.0, 0.0) }
    }

    fn blink(&mut self, now: f32) -> f32 {
        if now > self.next_blink {
            self.blink_from = now;
            self.next_blink = now + 2.2 + (now * 7.31).sin().abs() * 3.8;
        }
        let progress = (now - self.blink_from) / 0.18;
        if (0.0..=1.0).contains(&progress) { (progress * PI).sin() } else { 0.0 }
    }

    fn look_around(&mut self, phase: Phase, now: f32) {
        let goal = match phase {
            Phase::Thinking => (26.0, -26.0),
            Phase::Looking => (0.0, 8.0),
            Phase::Listening => (0.0, -4.0),
            _ => ((now * 0.7).sin() * 10.0, (now * 0.45).sin() * 6.0),
        };
        self.gaze.0 += (goal.0 - self.gaze.0) * 0.15;
        self.gaze.1 += (goal.1 - self.gaze.1) * 0.15;
    }

    pub fn draw(&mut self, canvas: &mut Canvas, view: &View, now: f32) {
        canvas.clear(BLACK);
        if view.rest != Rest::Awake {
            return asleep(canvas, view);
        }
        self.look_around(view.phase, now);
        let small = Look { x: 580.0, y: 500.0, scale: 0.42, mood: view.mood };
        if let Some(photo) = &view.photo {
            let fit = (ACROSS / photo.width() as f32).min(380.0 / photo.height() as f32);
            let (width, height) = (photo.width() as f32 * fit, photo.height() as f32 * fit);
            canvas.image(photo, 360.0 - width / 2.0, 214.0 - height / 2.0, fit, fit);
            self.eyes(canvas, view, now, &small);
        } else if let Some((title, text)) = &view.card {
            let message: Vec<Word> = words(title, self.accent).chain(words(text, WHITE)).collect();
            canvas.message(
                &message,
                &Area { x: EDGE, y: 36.0, width: ACROSS, height: 480.0 },
                &[84.0, 72.0, 60.0, 50.0, 42.0],
            );
            self.gaze = (-24.0, -30.0);
            self.eyes(canvas, view, now, &Look { x: 598.0, y: 578.0, scale: 0.4, mood: view.mood });
        } else {
            let y = if view.caption.is_empty() { 300.0 } else { 235.0 };
            self.eyes(canvas, view, now, &Look { x: 360.0, y, scale: 1.4, mood: view.mood });
        }
        status(canvas, view, self.accent);
    }

    fn eyes(&mut self, canvas: &mut Canvas, view: &View, now: f32, look: &Look) {
        let heavy = match look.mood {
            Mood::Sleepy => 0.55,
            Mood::Smug => 0.38,
            Mood::Offended => 0.3,
            Mood::Sad => 0.25,
            Mood::Happy => 0.12,
            _ => 0.0,
        };
        let shut = self.blink(now).max(heavy);
        for side in [-1.0, 1.0] {
            self.eye(canvas, look, shut, side);
        }
        mouth(canvas, view, look);
    }

    fn eye(&self, canvas: &mut Canvas, look: &Look, shut: f32, side: f32) {
        let scale = look.scale;
        let tall = match look.mood {
            Mood::Surprised => 207.0,
            Mood::Curious if side > 0.0 => 159.0,
            _ => 185.0,
        } * scale;
        let (width, open) = (150.0 * scale, (tall * (1.0 - shut)).max(8.0 * scale));
        let (left, top) = (look.x + side * 88.0 * scale - width / 2.0, look.y - tall / 2.0 + (tall - open) * 0.6);
        canvas.rounded(left, top, width, open, width.min(open) * 0.6, WHITE);
        if open <= tall * 0.3 {
            return;
        }
        let (x, y) = (left + width / 2.0 + (self.gaze.0 - side * 8.0) * scale, top + open / 2.0 + self.gaze.1 * scale);
        let (radius, color) = if look.mood == Mood::Love { (30.0, self.accent) } else { (24.0, BLACK) };
        canvas.circle(x, y, radius * scale, color, None);
        canvas.circle(x + 8.0 * scale, y - 9.0 * scale, 7.0 * scale, WHITE, None);
        if look.mood == Mood::Offended {
            let (inner, outer) = if side > 0.0 { (left - 2.0, left + width) } else { (left + width + 2.0, left) };
            let top = top - 4.0 * scale;
            canvas.polygon(&[(outer, top), (inner, top), (inner, top + 58.0 * scale)], BLACK);
        }
    }
}

fn asleep(canvas: &mut Canvas, view: &View) {
    for side in [-1.0, 1.0] {
        canvas.rounded(360.0 + side * 123.0 - 90.0, 330.0, 180.0, 12.0, 6.0, GREY);
    }
    let width = canvas.text_width(&view.clock, 84.0);
    canvas.text(&view.clock, 360.0 - width / 2.0, 470.0, 84.0, GREY);
    if view.muted {
        canvas.text("Microphone off", EDGE, 650.0, 30.0, RED);
    }
}

fn mouth(canvas: &mut Canvas, view: &View, look: &Look) {
    let (x, y, scale) = (look.x, look.y + 135.0 * look.scale, look.scale);
    if view.phase == Phase::Speaking {
        let tall = (10.0 + 46.0 * view.loudness) * scale;
        let mut shape = PathBuilder::new();
        if let Some(oval) = Rect::from_xywh(x - 30.0 * scale, y - tall / 2.0, 60.0 * scale, tall) {
            shape.push_oval(oval);
        }
        return canvas.draw(shape, WHITE, None);
    }
    match look.mood {
        Mood::Sad => canvas.curve(x, y + 14.0 * scale, 60.0 * scale, -30.0 * scale, 7.0 * scale),
        Mood::Surprised => canvas.circle(x, y, 14.0 * scale, WHITE, Some(6.0 * scale)),
        Mood::Smug | Mood::Offended => {
            let lift = if look.mood == Mood::Smug { 12.0 } else { -5.0 };
            let mut shape = PathBuilder::new();
            shape.move_to(x - 28.0 * scale, y);
            shape.line_to(x + 28.0 * scale, y - lift * scale);
            canvas.draw(shape, WHITE, Some(8.0 * scale));
        }
        _ => canvas.curve(x, y, 60.0 * scale, 30.0 * scale, 7.0 * scale),
    }
}

fn status(canvas: &mut Canvas, view: &View, accent: Rgb) {
    let caption: Vec<Word> = words(&view.caption, SOFT).collect();
    let across = if view.photo.is_some() { 400.0 } else { ACROSS };
    canvas.message(&caption, &Area { x: EDGE, y: 478.0, width: across, height: 158.0 }, &[42.0, 36.0, 30.0, 26.0]);
    let hello = format!("Say \"Hey {}\"", view.wake.as_deref().unwrap_or_default());
    let (label, color) = match view.phase {
        _ if view.muted => ("Microphone off", RED),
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
    if view.watching {
        let after = left + canvas.text_width(label, 30.0) + 34.0;
        canvas.circle(after, 668.0, 9.0, RED, None);
        canvas.text("Camera on", after + 22.0, 650.0, 30.0, RED);
    } else if view.card.is_none() {
        let (corner, color) = if view.staff.is_empty() { (&view.clock, GREY) } else { (&view.staff, accent) };
        let right = SCREEN.0 - EDGE - canvas.text_width(corner, 26.0);
        canvas.text(corner, right, 653.0, 26.0, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mood_has_its_own_face() {
        let mut faces: Vec<Vec<u32>> = Vec::new();
        for (name, mood) in Mood::ALL {
            let mut canvas = Canvas::new(SCREEN, 1.0).unwrap();
            let view = View { mood, ..View::default() };
            Face { next_blink: 99.0, ..Face::default() }.draw(&mut canvas, &view, 1.0);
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
    fn the_robot_always_admits_that_its_camera_is_on() {
        let reds = |view: View| {
            let mut canvas = Canvas::new(SCREEN, 1.0).unwrap();
            Face::default().draw(&mut canvas, &view, 1.0);
            canvas.pixels().filter(|pixel| *pixel == 0x00e6_463c).count()
        };
        for phase in [Phase::Listening, Phase::Thinking, Phase::Speaking] {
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
    fn long_words_stay_inside_the_screen() {
        let mut canvas = Canvas::new(SCREEN, 1.0).unwrap();
        let view = View { caption: "endless ".repeat(200), staff: "x".repeat(300), ..View::default() };
        Face::default().draw(&mut canvas, &view, 1.0);
        let card = Some(("Finance".into(), format!("{} 日本 🙂 {}", "x".repeat(300), "endless ".repeat(200))));
        Face::default().draw(&mut canvas, &View { card, ..View::default() }, 1.0);
    }
}
