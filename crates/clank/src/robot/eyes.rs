use crate::robot::shared::Shared;
use crate::sight::camera::Camera;
use crate::sight::follow::Follower;
use crate::state::Phase;
use anyhow::Result;
use image::RgbImage;
use std::sync::Arc;
use std::time::{Duration, Instant};

const TRY_AGAIN: Duration = Duration::from_secs(60);

struct Watching {
    follower: Option<Follower>,
    shared: Arc<Shared>,
}

impl Drop for Watching {
    fn drop(&mut self) {
        drop(self.follower.take());
        self.shared.stopped_watching();
    }
}

pub struct Eyes {
    camera: Box<dyn Camera>,
    shared: Arc<Shared>,
    watching: Option<Watching>,
    blind: Option<Instant>,
}

impl Eyes {
    pub fn new(camera: Box<dyn Camera>, shared: Arc<Shared>) -> Self {
        Self { camera, shared, watching: None, blind: None }
    }

    pub(super) fn close(&mut self) {
        self.watching = None;
    }

    pub(super) fn open(&mut self) {
        if self.watching.as_ref().is_some_and(|now| now.follower.as_ref().is_some_and(|follower| !follower.ended())) {
            return;
        }
        if self.watching.take().is_some() {
            eprintln!("The camera stopped. Clank tries again in a minute.");
            self.blind = Some(Instant::now());
        }
        if self.blind.is_some_and(|since| since.elapsed() < TRY_AGAIN) {
            return;
        }
        self.shared.change(|view| view.watching = true);
        let mut watching = Watching { follower: None, shared: self.shared.clone() };
        let (seen, talking) = (self.shared.clone(), self.shared.clone());
        let started = self.camera.watch().and_then(|frames| {
            Follower::start(frames, move |place| seen.saw(place), move || talking.phase() != Phase::Idle)
        });
        match started {
            Ok(follower) => {
                watching.follower = Some(follower);
                (self.watching, self.blind) = (Some(watching), None);
            }
            Err(problem) => {
                if self.blind.replace(Instant::now()).is_none() {
                    eprintln!("Clank can't watch: {problem:#}");
                }
            }
        }
    }

    pub(super) fn photo(&mut self) -> Result<RgbImage> {
        self.close();
        self.camera.photo()
    }
}
