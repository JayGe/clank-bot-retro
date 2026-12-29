use crate::sight::net::{Net, Shape, colors_first};
use anyhow::Result;
use image::RgbImage;
use image::imageops::{self, FilterType};

const MODEL: &[u8] = include_bytes!("../../assets/prints.onnx");
const SIDE: u32 = 256;
const SPAGHETTI: usize = 1;
const SURE: f32 = 0.4;

pub struct Prints(Net);

impl Prints {
    pub fn new() -> Result<Self> {
        Net::read(MODEL, Shape::ColorsFirst(SIDE as usize)).map(Self)
    }

    pub fn failed(&self, picture: &RgbImage) -> Result<bool> {
        let small = imageops::resize(picture, SIDE, SIDE, FilterType::Triangle);
        Ok(self.0.run(colors_first(&small, [0, 1, 2])?)?[0][SPAGHETTI] >= SURE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn he_tells_spaghetti_from_a_good_print() {
        let prints = Prints::new().unwrap();
        let look = |file: &[u8]| prints.failed(&image::load_from_memory(file).unwrap().to_rgb8()).unwrap();
        assert!(look(include_bytes!("../../tests/pictures/failed.jpg")));
        assert!(!look(include_bytes!("../../tests/pictures/good.jpg")));
    }
}
