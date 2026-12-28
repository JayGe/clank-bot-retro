use crate::sight::camera::Frames;
use anyhow::Result;
use image::GrayImage;
use rustface::{Detector, ImageData};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;

const MODEL: &[u8] = include_bytes!("../../assets/faces.bin");
const ACROSS: f32 = if cfg!(target_os = "macos") { 65.0 } else { 102.0 };
const CALM_EVERY: usize = 3;
const SURE: f64 = 3.0;

pub fn detector() -> Result<Box<dyn Detector>> {
    let mut detector = rustface::create_detector_with_model(rustface::read_model(MODEL)?);
    detector.set_score_thresh(SURE);
    Ok(detector)
}

pub fn direction(detector: &dyn Detector, frame: &GrayImage) -> Option<(f32, f32)> {
    let (width, height) = frame.dimensions();
    let faces = detector.detect(&ImageData::new(frame, width, height));
    let nearest = faces.iter().map(rustface::FaceInfo::bbox).max_by_key(|face| face.width())?;
    let reach = (ACROSS / 2.0).to_radians().tan() / (width as f32 / 2.0);
    let angle = |place: f32, middle: u32| ((middle as f32 / 2.0 - place) * reach).atan().to_degrees();
    let (x, y) =
        (nearest.x() as f32 + nearest.width() as f32 / 2.0, nearest.y() as f32 + nearest.height() as f32 / 2.0);
    Some((angle(x, width), angle(y, height)))
}

pub struct Follower {
    stop: Arc<AtomicBool>,
    watching: Option<JoinHandle<()>>,
}

impl Follower {
    pub fn start(
        frames: Frames,
        seen: impl Fn(Option<(f32, f32)>) + Send + 'static,
        hurried: impl Fn() -> bool + Send + 'static,
    ) -> Result<Self> {
        let (detector, stop) = (detector()?, Arc::new(AtomicBool::new(false)));
        let done = stop.clone();
        let watching = std::thread::spawn(move || {
            for (count, frame) in frames.enumerate() {
                if done.load(Ordering::Relaxed) {
                    break;
                }
                if count % CALM_EVERY == 0 || hurried() {
                    seen(direction(detector.as_ref(), &frame));
                }
            }
        });
        Ok(Self { stop, watching: Some(watching) })
    }

    pub fn ended(&self) -> bool {
        self.watching.as_ref().is_none_or(JoinHandle::is_finished)
    }
}

impl Drop for Follower {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if self.watching.take().is_some_and(|watching| watching.join().is_err()) {
            eprintln!("following a face stopped unexpectedly");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Luma, imageops};
    use std::sync::mpsc::channel;

    fn portrait() -> GrayImage {
        let mut face = GrayImage::from_pixel(170, 170, Luma([110]));
        let mut oval = |x: f32, y: f32, wide: f32, high: f32, shade: u8| {
            for (across, down, pixel) in face.enumerate_pixels_mut() {
                if ((across as f32 - x) / wide).hypot((down as f32 - y) / high) <= 1.0 {
                    *pixel = Luma([shade]);
                }
            }
        };
        oval(85.0, 170.0, 24.0, 45.0, 165);
        oval(85.0, 72.0, 58.0, 66.0, 45);
        oval(85.0, 88.0, 48.0, 62.0, 205);
        for side in [-1.0, 1.0] {
            oval(85.0 + side * 47.0, 90.0, 6.0, 13.0, 190);
            oval(85.0 + side * 20.0, 78.0, 14.0, 10.0, 160);
            oval(85.0 + side * 20.0, 67.0, 14.0, 3.0, 60);
            oval(85.0 + side * 20.0, 80.0, 10.0, 5.0, 240);
            oval(85.0 + side * 20.0, 80.0, 5.0, 5.0, 35);
        }
        oval(85.0, 108.0, 11.0, 5.0, 165);
        oval(85.0, 127.0, 19.0, 5.0, 100);
        imageops::blur(&face, 1.5)
    }

    fn scene(x: i64, y: i64) -> GrayImage {
        let mut frame = GrayImage::from_pixel(640, 360, Luma([110]));
        imageops::replace(&mut frame, &portrait(), x, y);
        frame
    }

    #[test]
    fn a_face_is_found_on_the_side_where_it_is() {
        let detector = detector().unwrap();
        let find = |frame: &GrayImage| direction(detector.as_ref(), frame);
        assert_eq!(find(&GrayImage::from_pixel(640, 360, Luma([110]))), None);
        let (left, _) = find(&scene(20, 100)).unwrap();
        let (right, _) = find(&scene(440, 100)).unwrap();
        assert!(left > 20.0 && right < -15.0, "{left} and {right}");
        let ((_, high), (_, low)) = (find(&scene(240, 0)).unwrap(), find(&scene(240, 190)).unwrap());
        assert!(high > low + 10.0, "{high} and {low}");
    }

    #[test]
    fn a_camera_that_stops_is_noticed_and_calm_watching_checks_fewer_pictures() {
        for (hurried, checks) in [(false, 2), (true, 6)] {
            let (sender, seen) = channel();
            let pictures = std::iter::repeat_n(GrayImage::new(64, 48), 6);
            let seen_by = move |place| sender.send(place).unwrap();
            let follower = Follower::start(Box::new(pictures), seen_by, move || hurried).unwrap();
            assert_eq!(seen.iter().collect::<Vec<_>>(), vec![None; checks]);
            while !follower.ended() {
                std::thread::yield_now();
            }
        }
    }

    #[test]
    fn watching_ends_with_the_follower() {
        let (sender, seen) = channel();
        let (alive, camera) = channel::<()>();
        let endless = std::iter::repeat_with(move || {
            let _still_open = &alive;
            scene(240, 100)
        });
        let seen_by = move |place| {
            let _ = sender.send(place);
        };
        let follower = Follower::start(Box::new(endless), seen_by, || false).unwrap();
        assert!(seen.recv_timeout(std::time::Duration::from_secs(20)).unwrap().is_some() && !follower.ended());
        drop(follower);
        assert!(camera.recv().is_err(), "the camera was left on");
    }
}
