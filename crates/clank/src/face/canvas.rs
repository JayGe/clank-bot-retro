use ab_glyph::{Font, FontRef, PxScale, ScaleFont, point};
use anyhow::Result;
use tiny_skia::{
    Color, FillRule, FilterQuality, LineCap, Paint, PathBuilder, Pixmap, PixmapPaint, PremultipliedColorU8, Stroke,
    Transform,
};

pub const SCREEN: (f32, f32) = (720.0, 720.0);

pub(super) type Rgb = [u8; 3];
pub(super) const BLACK: Rgb = [16, 17, 20];
pub(super) const WHITE: Rgb = [240, 236, 226];
pub(super) const CORAL: Rgb = [226, 112, 72];
pub(super) const GREY: Rgb = [120, 122, 128];
pub(super) const SOFT: Rgb = [215, 213, 207];
pub(super) const RED: Rgb = [230, 70, 60];
pub(super) const GREEN: Rgb = [90, 200, 130];
const LEADING: f32 = 1.16;

pub struct Canvas {
    pub(super) map: Pixmap,
    scale: f32,
    font: FontRef<'static>,
    spare: FontRef<'static>,
    emoji: FontRef<'static>,
}

pub(super) type Word = (String, Rgb);

pub(super) struct Bent {
    pub x: f32,
    pub y: f32,
    pub across: f32,
    pub down: f32,
    pub bend: f32,
    pub thick: f32,
    pub open: f32,
}

pub(super) struct Area {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

fn paint(color: Rgb) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color_rgba8(color[0], color[1], color[2], 255);
    paint.anti_alias = true;
    paint
}

fn is_invisible(letter: char) -> bool {
    matches!(letter, '\u{200b}'..='\u{200f}' | '\u{fe00}'..='\u{fe0f}' | '\u{1f3fb}'..='\u{1f3ff}')
}

impl Canvas {
    pub fn new(size: (f32, f32), scale: f32) -> Result<Self> {
        let (width, height) = ((size.0 * scale) as u32, (size.1 * scale) as u32);
        let map = Pixmap::new(width, height).ok_or_else(|| anyhow::anyhow!("the picture has no size"))?;
        let font = FontRef::try_from_slice(include_bytes!("../../assets/BricolageGrotesque-Medium.ttf"))?;
        let spare = FontRef::try_from_slice(epaint_default_fonts::UBUNTU_LIGHT)?;
        let emoji = FontRef::try_from_slice(epaint_default_fonts::NOTO_EMOJI_REGULAR)?;
        Ok(Self { map, scale, font, spare, emoji })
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

    pub fn paste(&mut self, other: &Self, x: f32, y: f32, scale: f32) {
        self.image(&other.map, x, y, scale, scale);
    }

    pub fn clear(&mut self, color: Rgb) {
        self.map.fill(Color::from_rgba8(color[0], color[1], color[2], 255));
    }

    pub(super) fn draw(&mut self, shape: PathBuilder, color: Rgb, stroke: Option<f32>) {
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

    pub(super) fn circle(&mut self, x: f32, y: f32, radius: f32, color: Rgb, stroke: Option<f32>) {
        let mut shape = PathBuilder::new();
        shape.push_circle(x, y, radius);
        self.draw(shape, color, stroke);
    }

    pub(super) fn rounded(&mut self, x: f32, y: f32, width: f32, height: f32, radius: f32, color: Rgb) {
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

    pub(super) fn bent(&mut self, stroke: &Bent, color: Rgb) {
        let mut shape = PathBuilder::new();
        let (across, down) = (stroke.across.max(0.5) / 2.0, stroke.down / 2.0);
        shape.move_to(-across, -down);
        shape.quad_to(0.0, stroke.bend, across, down);
        let Some(path) = shape.finish() else { return };
        let place = Transform::from_scale(1.0, stroke.open).post_translate(stroke.x, stroke.y);
        let line = Stroke { width: stroke.thick, line_cap: LineCap::Round, ..Stroke::default() };
        self.map.stroke_path(&path, &paint(color), &line, place.post_scale(self.scale, self.scale), None);
    }

    pub(super) fn image(&mut self, picture: &Pixmap, x: f32, y: f32, across: f32, down: f32) {
        let paint = PixmapPaint { quality: FilterQuality::Bilinear, ..PixmapPaint::default() };
        let place = Transform::from_scale(across * self.scale, down * self.scale);
        let place = place.post_translate(x * self.scale, y * self.scale);
        self.map.draw_pixmap(0, 0, picture.as_ref(), &paint, place, None);
    }

    pub(super) fn font_for(&self, letter: char) -> &FontRef<'static> {
        let has = |font: &&FontRef<'static>| font.glyph_id(letter).0 != 0;
        [&self.font, &self.spare, &self.emoji].into_iter().find(has).unwrap_or(&self.spare)
    }

    pub(super) fn drawable<'a>(&'a self, text: &'a str) -> impl Iterator<Item = char> + 'a {
        let known = |letter: char| self.font_for(letter).glyph_id(letter).0 != 0;
        text.chars().filter(|letter| !is_invisible(*letter)).map(move |letter| match letter {
            _ if known(letter) => letter,
            '🙂' => '😊',
            '\u{1f000}'..='\u{1faff}' => '•',
            _ => letter,
        })
    }

    pub fn text_width(&self, text: &str, size: f32) -> f32 {
        let advance = |letter: char| {
            let font = self.font_for(letter).as_scaled(PxScale::from(size));
            font.h_advance(font.glyph_id(letter))
        };
        self.drawable(text).map(advance).sum()
    }

    pub fn text(&mut self, text: &str, x: f32, y: f32, size: f32, color: Rgb) {
        let scale = PxScale::from(size * self.scale);
        let mut pen = point(x * self.scale, y * self.scale + self.font.as_scaled(scale).ascent());
        for letter in self.drawable(text).collect::<Vec<_>>() {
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

    /// Draws a number in seven-segment digits, VCR style: `time` is "HH:MM"
    /// (or "H:MM"); returns the width used. Numerals and the colon only.
    pub(super) fn seven_segment_width(&self, text: &str, height: f32) -> f32 {
        let digit = height * 0.55;
        let gap = height * 0.08;
        let mut width = 0.0;
        let mut first = true;
        for letter in text.chars() {
            if letter == ':' {
                width += digit * 0.35;
            } else if letter.is_ascii_digit() {
                width += if first { digit } else { gap + digit };
                first = false;
            } else {
                return self.text_width(text, height);
            }
        }
        width
    }

    pub(super) fn seven_segment(&mut self, text: &str, x: f32, y: f32, height: f32, color: Rgb) {
        let digit = height * 0.55;
        let width = height * 0.12;
        let gap = height * 0.08;
        let mut pen = x;
        let mut first = true;
        for letter in text.chars() {
            let cx = pen;
            if letter == ':' {
                self.rounded(cx, y + height * 0.28, width, width, width / 2.0, color);
                self.rounded(cx, y + height * 0.66, width, width, width / 2.0, color);
                pen += digit * 0.35;
                continue;
            }
            let Some(segments) = seven_segment_mask(letter) else {
                self.text(&letter.to_string(), cx, y, height, color);
                pen += self.text_width(&letter.to_string(), height);
                continue;
            };
            if !first {
                pen += gap;
            }
            let left = pen;
            let (top, right, bottom) = (y, left + digit, y + height);
            let mid = y + height / 2.0;
            let half = width / 2.0;
            // Segments: a(top) b(top-right) c(bottom-right) d(bottom) e(bottom-left) f(top-left) g(middle)
            if segments & 1 != 0 {
                self.rounded(left + half, top, digit - width, width, half, color);
            }
            if segments & 2 != 0 {
                self.rounded(right - width, top + half, width, height / 2.0 - width, half, color);
            }
            if segments & 4 != 0 {
                self.rounded(right - width, mid, width, height / 2.0 - width, half, color);
            }
            if segments & 8 != 0 {
                self.rounded(left + half, bottom - width, digit - width, width, half, color);
            }
            if segments & 16 != 0 {
                self.rounded(left, mid, width, height / 2.0 - width, half, color);
            }
            if segments & 32 != 0 {
                self.rounded(left, top + half, width, height / 2.0 - width, half, color);
            }
            if segments & 64 != 0 {
                self.rounded(left + half, mid - width / 2.0, digit - width, width, half, color);
            }
            pen += digit;
            first = false;
        }
    }

    pub(super) fn blend(&mut self, x: f32, y: f32, color: Rgb, cover: f32) {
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

    pub(super) fn wrap(&self, words: &[Word], width: f32, size: f32) -> Vec<Vec<Word>> {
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

    pub(super) fn shortened(&self, text: &str, width: f32, size: f32) -> String {
        if self.text_width(text, size) <= width {
            return text.into();
        }
        let mut kept = text.to_owned();
        while kept.pop().is_some() && self.text_width(&format!("{kept}…"), size) > width {}
        format!("{}…", kept.trim_end())
    }

    fn split(&self, (word, color): &Word, width: f32, size: f32) -> Vec<Word> {
        let mut parts = vec![(String::new(), *color)];
        let mut used = 0.0;
        for letter in word.chars() {
            let wide = self.text_width(letter.encode_utf8(&mut [0; 4]), size);
            if used > 0.0 && used + wide > width {
                parts.push((String::new(), *color));
                used = 0.0;
            }
            used += wide;
            parts.last_mut().into_iter().for_each(|part| part.0.push(letter));
        }
        parts
    }

    pub(super) fn message(&mut self, words: &[Word], area: &Area, sizes: &[f32]) {
        let smallest = sizes.last().copied().unwrap_or(30.0);
        let words: Vec<Word> = words.iter().flat_map(|word| self.split(word, area.width, smallest)).collect();
        let most = |size: f32| (area.height / (size * LEADING)) as usize;
        let fits = |size: &f32| {
            self.wrap(&words, area.width, *size).len() <= most(*size)
                && words.iter().all(|word| self.text_width(&word.0, *size) <= area.width)
        };
        let size = sizes.iter().copied().find(fits).unwrap_or(smallest);
        let mut rows = self.wrap(&words, area.width, size);
        if rows.len() > most(size) {
            rows.truncate(most(size));
            if let Some((last, before)) = rows.last_mut().and_then(|row| row.split_last_mut()) {
                let used: f32 = before.iter().map(|word| self.text_width(&format!("{} ", word.0), size)).sum();
                let ellipsis = self.text_width("…", size);
                last.0 =
                    self.shortened(&last.0, area.width - used - ellipsis, size).trim_end_matches('…').to_owned() + "…";
            }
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

/// Which of the seven segments light for a digit: bit0 top (a), 1 top-right
/// (b), 2 bottom-right (c), 3 bottom (d), 4 bottom-left (e), 5 top-left (f),
/// 6 middle (g).
fn seven_segment_mask(letter: char) -> Option<u8> {
    Some(match letter {
        '0' => 0b0011_1111, // a b c d e f
        '1' => 0b0000_0110, // b c
        '2' => 0b0101_1011, // a b d e g
        '3' => 0b0100_1111, // a b c d g
        '4' => 0b0110_0110, // b c f g
        '5' => 0b0110_1101, // a c d f g
        '6' => 0b0111_1101, // a c d e f g
        '7' => 0b0000_0111, // a b c
        '8' => 0b0111_1111,
        '9' => 0b0110_1111,
        _ => return None,
    })
}
