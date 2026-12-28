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

    pub(super) fn clear(&mut self, color: Rgb) {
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
        if self.font.glyph_id(letter).0 == 0 { &self.spare } else { &self.font }
    }

    pub(super) fn text_width(&self, text: &str, size: f32) -> f32 {
        let advance = |letter: char| {
            let font = self.font_for(letter).as_scaled(PxScale::from(size));
            font.h_advance(font.glyph_id(letter))
        };
        text.chars().map(advance).sum()
    }

    pub(super) fn text(&mut self, text: &str, x: f32, y: f32, size: f32, color: Rgb) {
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

    pub(super) fn message(&mut self, words: &[Word], area: &Area, sizes: &[f32]) {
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
