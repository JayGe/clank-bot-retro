use crate::robot::senses::Senses;
use crate::robot::shared::Shared;
use crate::sight::camera::Camera;
use crate::sight::watch::{Knowledge, Watcher, Watching};
use anyhow::Result;
use image::RgbImage;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

const TRY_AGAIN: Duration = Duration::from_secs(60);

pub struct Eyes {
    camera: Box<dyn Camera>,
    pub senses: Arc<Senses>,
    pub finds_talker: bool,
    knowledge: Arc<OnceLock<Knowledge>>,
    watching: Option<Watching>,
    blind: Option<Instant>,
}

impl Eyes {
    pub fn new(camera: Box<dyn Camera>, shared: Arc<Shared>, data: &Path) -> Result<Self> {
        let senses = Arc::new(Senses::new(shared, data)?);
        Ok(Self { camera, senses, finds_talker: false, knowledge: Arc::default(), watching: None, blind: None })
    }

    pub fn learn(&self, folder: PathBuf) {
        let knowledge = self.knowledge.clone();
        std::thread::spawn(move || match Knowledge::load(&folder) {
            Ok(known) => drop(knowledge.set(known)),
            Err(problem) => eprintln!("Clank can find faces, but can't recognize anything yet: {problem:#}"),
        });
    }

    pub(super) fn can_recognize(&self) -> bool {
        self.watching.is_some() && self.knowledge.get().is_some()
    }

    pub(super) fn close(&mut self) {
        if self.watching.take().is_some() {
            self.senses.watching(false);
        }
    }

    pub(super) fn open(&mut self) {
        if self.watching.as_ref().is_some_and(|watching| !watching.ended()) {
            return;
        }
        if self.watching.is_some() {
            self.close();
            self.senses.lost_sight();
            eprintln!("The camera stopped. Clank tries again in a minute.");
            self.blind = Some(Instant::now());
        }
        if self.blind.is_some_and(|since| since.elapsed() < TRY_AGAIN) {
            return;
        }
        self.senses.watching(true);
        let (knowledge, people) = (self.knowledge.clone(), self.senses.people.clone());
        let watcher = Watcher::new(knowledge, people, self.senses.clone(), self.finds_talker);
        match watcher.and_then(|watcher| Ok(Watching::start(self.camera.watch()?, watcher))) {
            Ok(watching) => (self.watching, self.blind) = (Some(watching), None),
            Err(problem) => {
                self.senses.watching(false);
                self.senses.lost_sight();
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

impl Drop for Eyes {
    fn drop(&mut self) {
        self.close();
    }
}
