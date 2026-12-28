use anyhow::{Context, Result};
use image::{Rgb, RgbImage, imageops};
use sha2::{Digest, Sha256};
use std::path::Path;
use std::sync::Arc;
use tract_onnx::prelude::*;

type Plan = Arc<TypedRunnableModel>;
pub type Point = (f32, f32);

pub struct Net(Plan);

#[derive(Clone, Copy)]
pub enum Shape {
    ColorsFirst(usize),
    ColorsLast(usize),
}

impl Net {
    pub fn read(mut model: &[u8], shape: Shape) -> Result<Self> {
        let sizes = match shape {
            Shape::ColorsFirst(side) => [1, 3, side, side],
            Shape::ColorsLast(side) => [1, side, side, 3],
        };
        let model = tract_onnx::onnx().model_for_read(&mut model)?;
        let model = model.with_input_fact(0, InferenceFact::dt_shape(f32::datum_type(), sizes))?;
        Ok(Self(model.into_optimized()?.into_runnable()?))
    }

    pub fn run(&self, input: Tensor) -> Result<Vec<Vec<f32>>> {
        let answers = self.0.run(tvec!(input.into()))?;
        answers.iter().map(|answer| Ok(answer.to_plain_array_view::<f32>()?.iter().copied().collect())).collect()
    }
}

pub fn colors_first(picture: &RgbImage, order: [usize; 3]) -> Result<Tensor> {
    let bytes = picture.as_raw();
    let values = order.iter().flat_map(|color| bytes.iter().skip(*color).step_by(3).map(|byte| f32::from(*byte)));
    let (width, height) = (picture.width() as usize, picture.height() as usize);
    Tensor::from_shape(&[1, 3, height, width], &values.collect::<Vec<_>>())
}

pub fn colors_last(picture: &RgbImage) -> Result<Tensor> {
    let values: Vec<f32> = picture.as_raw().iter().map(|byte| f32::from(*byte) / 255.0).collect();
    Tensor::from_shape(&[1, picture.height() as usize, picture.width() as usize, 3], &values)
}

pub fn fitted(picture: &RgbImage, side: u32, edge: u8) -> (RgbImage, f32) {
    let scale = side as f32 / picture.width().max(picture.height()).max(1) as f32;
    let size = |length: u32| ((length as f32 * scale).round() as u32).clamp(1, side);
    let small =
        imageops::resize(picture, size(picture.width()), size(picture.height()), imageops::FilterType::Triangle);
    let mut square = RgbImage::from_pixel(side, side, Rgb([edge; 3]));
    imageops::replace(&mut square, &small, 0, 0);
    (square, scale)
}

#[derive(Clone, Copy, Debug)]
pub struct Turn {
    across: f32,
    down: f32,
    from: Point,
    to: Point,
}

impl Turn {
    pub fn matching(from: &[Point], to: &[Point]) -> Self {
        let middle = |points: &[Point]| {
            let sum = points.iter().fold((0.0, 0.0), |sum, point| (sum.0 + point.0, sum.1 + point.1));
            (sum.0 / points.len() as f32, sum.1 / points.len() as f32)
        };
        let (from_middle, to_middle) = (middle(from), middle(to));
        let (mut across, mut down, mut size) = (0.0, 0.0, f32::EPSILON);
        for (a, b) in from.iter().zip(to) {
            let (ax, ay) = (a.0 - from_middle.0, a.1 - from_middle.1);
            let (bx, by) = (b.0 - to_middle.0, b.1 - to_middle.1);
            across += ax * bx + ay * by;
            down += ax * by - ay * bx;
            size += ax * ax + ay * ay;
        }
        Self { across: across / size, down: down / size, from: from_middle, to: to_middle }
    }

    pub fn back(&self, (x, y): Point) -> Point {
        let (x, y) = (x - self.to.0, y - self.to.1);
        let size = (self.across * self.across + self.down * self.down).max(f32::EPSILON);
        let turned = ((self.across * x + self.down * y) / size, (self.across * y - self.down * x) / size);
        (turned.0 + self.from.0, turned.1 + self.from.1)
    }

    pub fn cut(&self, picture: &RgbImage, side: u32) -> RgbImage {
        RgbImage::from_fn(side, side, |x, y| {
            let (x, y) = self.back((x as f32, y as f32));
            imageops::interpolate_bilinear(picture, x, y).unwrap_or(Rgb([0; 3]))
        })
    }
}

pub struct Remote {
    pub page: &'static str,
    pub file: &'static str,
    pub fingerprint: &'static str,
}

fn genuine(bytes: &[u8], fingerprint: &str) -> bool {
    let found: String = Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect();
    found == fingerprint
}

impl Remote {
    pub fn bytes(&self, folder: &Path) -> Result<Vec<u8>> {
        let path = folder.join(self.file);
        if let Ok(bytes) = std::fs::read(&path)
            && genuine(&bytes, self.fingerprint)
        {
            return Ok(bytes);
        }
        let url = format!("https://huggingface.co/opencv/{}/{}", self.page, self.file);
        let mut answer = ureq::get(url).call()?;
        let bytes = answer.body_mut().with_config().limit(64 << 20).read_to_vec()?;
        anyhow::ensure!(genuine(&bytes, self.fingerprint), "{} is not the file it should be", self.file);
        crate::store::write_private(&path, &bytes).with_context(|| format!("saving {}", path.display()))?;
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turn_finds_its_way_back() {
        let from = [(10.0, 20.0), (40.0, 25.0), (22.0, 60.0)];
        let to = from.map(|(x, y): Point| (3.0 - 2.0 * y, 7.0 + 2.0 * x));
        let turn = Turn::matching(&from, &to);
        for (a, b) in from.iter().zip(to) {
            let back = turn.back(b);
            assert!((back.0 - a.0).abs() < 0.01 && (back.1 - a.1).abs() < 0.01, "{back:?} for {a:?}");
        }
    }

    #[test]
    fn a_changed_model_is_not_used() {
        let known = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";
        assert!(genuine(b"hello", known) && !genuine(b"hellp", known));
    }

    #[test]
    fn a_wide_picture_keeps_its_shape() {
        let (square, scale) = fitted(&RgbImage::from_pixel(200, 100, Rgb([9; 3])), 50, 114);
        assert_eq!((square.dimensions(), scale), ((50, 50), 0.25));
        assert_eq!((square.get_pixel(49, 24).0, square.get_pixel(0, 26).0), ([9; 3], [114; 3]));
    }
}
