use crate::lock;
use crate::sight::camera::Frames;
use crate::sight::faces::{Face, Faces, direction};
use crate::sight::hands::{Gesture, Gestures, Hand, Hands};
use crate::sight::lookout::{Motion, News};
use crate::sight::net::Point;
use crate::sight::people::{Met, People, Recognizer};
use crate::sight::things::{Thing, Things};
use anyhow::Result;
use image::RgbImage;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const CALM: Duration = Duration::from_millis(600);
const QUICK: Duration = Duration::from_millis(200);
const WHO_EVERY: Duration = Duration::from_secs(4);
const WHO_AT_FIRST: Duration = Duration::from_millis(400);
const THINGS_EVERY: Duration = Duration::from_secs(20);

pub struct Knowledge {
    pub recognizer: Recognizer,
    pub hands: Hands,
    pub things: Things,
}

impl Knowledge {
    pub fn load(folder: &Path) -> Result<Self> {
        Ok(Self { recognizer: Recognizer::load(folder)?, hands: Hands::load(folder)?, things: Things::load(folder)? })
    }
}

pub enum Sight {
    Face(Option<Point>),
    Who(Option<String>),
    Met(Met),
    Hand(Hand),
    Gesture(Gesture),
    Things(Vec<Thing>, (u32, u32)),
    News(News),
}

pub trait Witness: Send + Sync + 'static {
    fn saw(&self, sight: Sight);
    fn talking(&self) -> bool;
    fn facing(&self) -> f32;
}

#[derive(Default)]
struct Rhythm {
    face: Option<Instant>,
    who: Option<Instant>,
    things: Option<Instant>,
}

fn time_for(last: &mut Option<Instant>, every: Duration, now: Instant) -> bool {
    let due = last.is_none_or(|last| now.duration_since(last) >= every);
    if due {
        *last = Some(now);
    }
    due
}

pub struct Watcher {
    faces: Faces,
    knowledge: Arc<OnceLock<Knowledge>>,
    people: Arc<Mutex<People>>,
    witness: Arc<dyn Witness>,
    rhythm: Rhythm,
    nearest: Option<Face>,
    gestures: Gestures,
    motion: Motion,
    named: Option<Option<String>>,
}

impl Watcher {
    pub fn new(
        knowledge: Arc<OnceLock<Knowledge>>,
        people: Arc<Mutex<People>>,
        witness: Arc<dyn Witness>,
    ) -> Result<Self> {
        Ok(Self {
            faces: Faces::new()?,
            knowledge,
            people,
            witness,
            rhythm: Rhythm::default(),
            nearest: None,
            gestures: Gestures::default(),
            motion: Motion::default(),
            named: None,
        })
    }

    pub fn look(&mut self, picture: &RgbImage, now: Instant) -> Result<()> {
        let pace = if self.witness.talking() || lock(&self.people).is_meeting() { QUICK } else { CALM };
        if time_for(&mut self.rhythm.face, pace, now) {
            let faces = self.faces.find(picture)?;
            self.nearest = faces.first().copied();
            let place = self.nearest.map(|face| direction(face.frame.middle(), picture.dimensions()));
            self.witness.saw(Sight::Face(place));
            if let Some(news) = self.motion.look(picture, self.witness.facing(), now) {
                self.witness.saw(Sight::News(news));
            }
            let knowledge = self.knowledge.clone();
            if let Some(known) = knowledge.get() {
                self.recognize(known, picture, faces.len() == 1, now)?;
            }
        }
        let knowledge = self.knowledge.clone();
        let Some(known) = knowledge.get() else { return Ok(()) };
        if let Some(face) = self.nearest {
            let hand = known.hands.find(picture, &face.frame)?;
            if let Some(hand) = hand {
                self.witness.saw(Sight::Hand(hand));
            }
            if let Some(gesture) = self.gestures.look(hand, now) {
                self.witness.saw(Sight::Gesture(gesture));
            }
        }
        if !self.witness.talking() && time_for(&mut self.rhythm.things, THINGS_EVERY, now) {
            self.witness.saw(Sight::Things(known.things.find(picture)?, picture.dimensions()));
        }
        Ok(())
    }

    fn recognize(&mut self, known: &Knowledge, picture: &RgbImage, alone: bool, now: Instant) -> Result<()> {
        if lock(&self.people).is_meeting() {
            let face = self.nearest.filter(|_| alone);
            let look = face.map(|face| known.recognizer.look(picture, &face)).transpose()?.flatten();
            if let Some(met) = lock(&self.people).study(look, now)? {
                self.witness.saw(Sight::Met(met));
                self.named = None;
            }
            return Ok(());
        }
        let Some(face) = self.nearest else {
            self.named = None;
            return Ok(());
        };
        let every = if self.named.is_some() { WHO_EVERY } else { WHO_AT_FIRST };
        if lock(&self.people).names().is_empty() || !time_for(&mut self.rhythm.who, every, now) {
            return Ok(());
        }
        let Some(look) = known.recognizer.look(picture, &face)? else { return Ok(()) };
        let name = lock(&self.people).who(&look).map(str::to_owned);
        if self.named.replace(name.clone()).is_some_and(|before| before == name) {
            self.witness.saw(Sight::Who(name));
        }
        Ok(())
    }
}

pub struct Watching {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Watching {
    pub fn start(frames: Frames, mut watcher: Watcher) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let done = stop.clone();
        let thread = std::thread::spawn(move || {
            for frame in frames {
                if done.load(Ordering::Relaxed) {
                    break;
                }
                if let Err(problem) = watcher.look(&frame, Instant::now()) {
                    eprintln!("Clank can't make sense of what he sees: {problem:#}");
                    break;
                }
            }
        });
        Self { stop, thread: Some(thread) }
    }

    pub fn ended(&self) -> bool {
        self.thread.as_ref().is_none_or(JoinHandle::is_finished)
    }
}

impl Drop for Watching {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if self.thread.take().is_some_and(|thread| thread.join().is_err()) {
            eprintln!("watching stopped unexpectedly");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sight::faces::tests::scene;
    use std::sync::mpsc::{Sender, channel};

    struct Note(Mutex<Sender<bool>>);

    impl Witness for Note {
        fn saw(&self, sight: Sight) {
            if let Sight::Face(place) = sight {
                let _ = lock(&self.0).send(place.is_some());
            }
        }
        fn talking(&self) -> bool {
            false
        }
        fn facing(&self) -> f32 {
            0.0
        }
    }

    fn watcher(folder: &tempfile::TempDir, note: Sender<bool>) -> Watcher {
        let people = People::open(folder.path().join("people.json")).unwrap();
        Watcher::new(Arc::default(), Arc::new(Mutex::new(people)), Arc::new(Note(Mutex::new(note)))).unwrap()
    }

    #[test]
    fn a_camera_that_stops_is_noticed() {
        let folder = tempfile::tempdir().unwrap();
        let (sender, seen) = channel();
        let watching = Watching::start(Box::new(std::iter::once(RgbImage::new(64, 48))), watcher(&folder, sender));
        assert_eq!(seen.iter().collect::<Vec<_>>(), [false]);
        while !watching.ended() {
            std::thread::yield_now();
        }
    }

    #[test]
    fn watching_ends_with_the_watcher_and_frees_the_camera() {
        let folder = tempfile::tempdir().unwrap();
        let (sender, seen) = channel();
        let (alive, camera) = channel::<()>();
        let endless = std::iter::repeat_with(move || {
            let _still_open = &alive;
            scene(240, 100)
        });
        let watching = Watching::start(Box::new(endless), watcher(&folder, sender));
        assert!(seen.recv_timeout(Duration::from_secs(20)).unwrap());
        drop(watching);
        assert!(camera.recv().is_err(), "the camera was left on");
    }
}
