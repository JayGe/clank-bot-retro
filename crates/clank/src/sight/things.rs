use crate::fetch::Remote;
use crate::sight::faces::{Frame, best};
use crate::sight::net::{Net, Shape, colors_first, fitted};
use anyhow::Result;
use image::RgbImage;
use std::path::Path;

const SIDE: u32 = 640;
const STEPS: [usize; 3] = [8, 16, 32];
const SURE: f32 = 0.5;
const SAME: f32 = 0.5;
const EDGE: u8 = 114;
pub const PERSON: &str = "person";
const MODEL: Remote = Remote {
    page: "opencv/object_detection_yolox/resolve/78c368f74ce73ee28fc7a1be418a598c71b58b52",
    file: "object_detection_yolox_2022nov.onnx",
    fingerprint: "c5c2d13e59ae883e6af3b45daea64af4833a4951c92d116ec270d9ddbe998063",
};
pub const NAMES: [&str; 80] = [
    PERSON,
    "bicycle",
    "car",
    "motorcycle",
    "airplane",
    "bus",
    "train",
    "truck",
    "boat",
    "traffic light",
    "fire hydrant",
    "stop sign",
    "parking meter",
    "bench",
    "bird",
    "cat",
    "dog",
    "horse",
    "sheep",
    "cow",
    "elephant",
    "bear",
    "zebra",
    "giraffe",
    "backpack",
    "umbrella",
    "handbag",
    "tie",
    "suitcase",
    "frisbee",
    "skis",
    "snowboard",
    "ball",
    "kite",
    "baseball bat",
    "baseball glove",
    "skateboard",
    "surfboard",
    "tennis racket",
    "bottle",
    "wine glass",
    "cup",
    "fork",
    "knife",
    "spoon",
    "bowl",
    "banana",
    "apple",
    "sandwich",
    "orange",
    "broccoli",
    "carrot",
    "hot dog",
    "pizza",
    "donut",
    "cake",
    "chair",
    "couch",
    "plant",
    "bed",
    "table",
    "toilet",
    "TV",
    "laptop",
    "mouse",
    "remote",
    "keyboard",
    "phone",
    "microwave",
    "oven",
    "toaster",
    "sink",
    "refrigerator",
    "book",
    "clock",
    "vase",
    "scissors",
    "teddy bear",
    "hair dryer",
    "toothbrush",
];

#[derive(Clone, Copy, Debug)]
pub struct Thing {
    pub name: &'static str,
    pub frame: Frame,
    score: f32,
}

pub struct Things(Net);

fn read(answer: &[f32], scale: f32) -> Vec<Thing> {
    let mut found = Vec::new();
    let mut rows = answer.as_chunks::<{ 5 + NAMES.len() }>().0.iter();
    for step in STEPS {
        let across = SIDE as usize / step;
        for (place, row) in rows.by_ref().take(across * across).enumerate() {
            let likely = row[5..].iter().zip(NAMES).max_by(|a, b| a.0.total_cmp(b.0));
            let Some((score, name)) = likely.map(|(part, name)| (part * row[4], name)).filter(|one| one.0 >= SURE)
            else {
                continue;
            };
            let step = step as f32 / scale;
            let (width, height) = (row[2].exp() * step, row[3].exp() * step);
            let (x, y) = ((row[0] + (place % across) as f32) * step, (row[1] + (place / across) as f32) * step);
            let frame = Frame { x: x - width / 2.0, y: y - height / 2.0, width, height };
            found.push(Thing { name, frame, score });
        }
    }
    let mut kept: Vec<Thing> = Vec::new();
    for thing in best(found, |thing| thing.score, |thing| thing.frame, 1.1) {
        if kept.iter().all(|other| other.name != thing.name || other.frame.overlap(&thing.frame) < SAME) {
            kept.push(thing);
        }
    }
    kept
}

impl Things {
    pub fn load(folder: &Path) -> Result<Self> {
        Net::read(&MODEL.bytes(folder)?, Shape::ColorsFirst(SIDE as usize)).map(Self)
    }

    pub fn find(&self, picture: &RgbImage) -> Result<Vec<Thing>> {
        let (small, scale) = fitted(picture, SIDE, EDGE);
        Ok(read(&self.0.run(colors_first(&small, [0, 1, 2])?)?[0], scale))
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn thing(name: &'static str, x: f32) -> Thing {
        Thing { name, frame: Frame { x: x - 20.0, y: 180.0, width: 40.0, height: 40.0 }, score: 0.9 }
    }

    #[test]
    fn a_thing_has_its_name_and_place_and_is_counted_once() {
        let wide = 5 + NAMES.len();
        let mut answer = vec![0.0; 8400 * wide];
        for place in [80 * 40 + 20, 80 * 40 + 21] {
            answer[place * wide..place * wide + 5].copy_from_slice(&[0.5, 0.5, 2.0, 2.0, 0.9]);
            answer[place * wide + 5 + 41] = 0.9;
        }
        let found = read(&answer, 0.5);
        assert_eq!(found.len(), 1);
        let (x, y) = found[0].frame.middle();
        assert_eq!((found[0].name, y), ("cup", 648.0));
        assert!((328.0..=344.0).contains(&x) && (found[0].frame.width - 118.2).abs() < 0.1);
    }
}
