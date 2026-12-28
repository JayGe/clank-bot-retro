use super::*;
use crate::bots::tests::{Fake, bots};
use crate::brain::Ai;
use crate::brain::memory::{Memory, Turn};
use std::sync::mpsc::channel;

struct Said(&'static str);

impl Ears for Said {
    fn load(&mut self) -> Result<()> {
        Ok(())
    }
    fn record(&mut self, _: &AtomicBool, _: &Meter) -> Result<Vec<f32>> {
        Ok(vec![0.1; 16000])
    }
    fn transcribe(&mut self, _: &[f32]) -> Result<String> {
        Ok(self.0.into())
    }
}

type Heard = Arc<Mutex<Vec<String>>>;

struct Loud(Heard);

impl Voice for Loud {
    fn say(&mut self, spoken: &str, _: &AtomicBool, _: &Arc<Meter>) -> Result<()> {
        lock(&self.0).push(spoken.into());
        Ok(())
    }
}

#[derive(Default)]
struct Mug(Arc<AtomicBool>);

impl Camera for Mug {
    fn photo(&mut self) -> Result<image::RgbImage> {
        assert!(!self.0.load(Ordering::Relaxed), "the camera was already in use");
        Ok(image::RgbImage::new(8, 6))
    }
    fn watch(&mut self) -> Result<crate::sight::camera::Frames> {
        self.0.store(true, Ordering::Relaxed);
        let open = Heavy(self.0.clone());
        Ok(Box::new(std::iter::repeat_with(move || {
            let _still_open = &open;
            image::GrayImage::new(64, 48)
        })))
    }
}

struct Echo;

impl Ai for Echo {
    fn model(&self) -> &str {
        "echo"
    }
    fn ask(&self, _: &str, turns: &[Turn], photo: Option<&[u8]>) -> Result<String> {
        let said = turns.last().map_or("", |turn| turn.content.as_str());
        match (said, photo) {
            ("fail", _) => anyhow::bail!("secret details"),
            ("look", None) => Ok("[look]".into()),
            (_, Some(_)) => Ok("[surprised] A mug.".into()),
            ("mail", _) => Ok("[smug] My staff will do it. [bot: inbox | check mail]".into()),
            _ => Ok("[smug] [sigh] Indeed.".into()),
        }
    }
}

pub fn robot(folder: &tempfile::TempDir, said: &'static str) -> (Robot, Receiver<Event>, Heard, Fake) {
    let (staff, web) = bots(folder, "https://example.test");
    let (sender, events) = channel();
    let staff = Arc::new(staff);
    let shared = Arc::new(Shared::new(staff.clone(), sender));
    let memory = Memory::open(folder.path().join("memory.json")).unwrap();
    let brain = Brain { ai: Box::new(Echo), memory, bots: staff, character: String::new() };
    let heard = Heard::default();
    let voice = Box::new(Loud(heard.clone()));
    (
        Robot {
            brain,
            ears: Box::new(Said(said)),
            voice,
            camera: Box::<Mug>::default(),
            shared,
            chimes: false,
            follow: false,
        },
        events,
        heard,
        web,
    )
}

#[test]
fn a_conversation_speaks_the_sounds_and_shows_the_words() {
    let folder = tempfile::tempdir().unwrap();
    let (mut clank, _, heard, _) = robot(&folder, "hello");
    clank.handle(Event::Talk);
    let view = clank.shared.view();
    assert_eq!((view.phase, view.mood, view.caption.as_str()), (Phase::Idle, Mood::Smug, "Indeed."));
    assert_eq!(*lock(&heard), ["[sigh] Indeed."]);
}

#[test]
fn a_photo_is_shown_while_it_is_described() {
    let folder = tempfile::tempdir().unwrap();
    let (mut clank, _, heard, _) = robot(&folder, "look");
    clank.handle(Event::Talk);
    assert_eq!(clank.shared.view().photo.unwrap().width(), 8);
    assert_eq!(*lock(&heard), ["A mug."]);
}

#[test]
fn a_bot_job_goes_out_and_its_question_and_answer_come_back() {
    let folder = tempfile::tempdir().unwrap();
    let (mut clank, events, heard, web) = robot(&folder, "mail");
    clank.handle(Event::Talk);
    assert_eq!(lock(&web.1)[0].0, "inbox");
    assert_eq!(clank.shared.view().staff, "Inbox is working");
    let id = clank.shared.bots.open_jobs()[0].id.clone();
    assert!(clank.shared.job_changed(&id, Status::Asking("Work or home?".into())).unwrap());
    assert_eq!(clank.shared.view().staff, "Inbox needs you");
    clank.handle(events.try_recv().unwrap());
    assert!(clank.shared.job_changed(&id, Status::Done("Nothing urgent.".into())).unwrap());
    clank.handle(events.try_recv().unwrap());
    assert_eq!(lock(&heard)[1..], ["Inbox asks. Work or home?", "Inbox. Nothing urgent."]);
    assert!(!clank.shared.job_changed(&id, Status::Done("Again.".into())).unwrap());
    assert!(events.try_recv().is_err() && clank.shared.view().staff.is_empty());
}

#[test]
fn only_a_real_goodbye_ends_a_call() {
    for said in ["Goodbye.", "Okay, bye!", "Hang up.", "Back to Clank, please.", "Thanks, goodbye."] {
        assert!(is_goodbye(said), "{said} did not hang up");
    }
    for said in ["Did they say goodbye to the old plan?", "Buy milk.", "Should I hang up the picture?", ""] {
        assert!(!is_goodbye(said), "{said} hung up");
    }
}

#[test]
fn a_problem_is_explained_plainly_and_clank_carries_on() {
    let folder = tempfile::tempdir().unwrap();
    let (mut clank, _, _, _) = robot(&folder, "fail");
    clank.handle(Event::Talk);
    let view = clank.shared.view();
    assert_eq!((view.phase, view.mood), (Phase::Idle, Mood::Sad));
    assert!(view.caption.starts_with("Something went wrong") && !view.caption.contains("secret"));
}

#[test]
fn mute_blocks_talking_and_space_interrupts() {
    let folder = tempfile::tempdir().unwrap();
    let (clank, events, _, _) = robot(&folder, "hello");
    clank.shared.toggle_mute();
    clank.shared.press_talk();
    assert!(events.try_recv().is_err());
    clank.shared.toggle_mute();
    clank.shared.press_talk();
    assert!(matches!(events.try_recv(), Ok(Event::Talk)));
    clank.shared.change(|view| view.phase = Phase::Speaking);
    clank.shared.press_talk();
    assert!(clank.shared.stop.load(Ordering::Relaxed) && events.try_recv().is_err());
}

#[test]
fn a_rival_causes_offence() {
    let folder = tempfile::tempdir().unwrap();
    let (mut clank, _, heard, _) = robot(&folder, "");
    clank.handle(Event::Rival("Apple HomePod"));
    assert_eq!((clank.shared.view().mood, lock(&heard).len()), (Mood::Offended, 1));
}

struct Heavy(Arc<AtomicBool>);

impl Drop for Heavy {
    fn drop(&mut self) {
        self.0.fetch_xor(true, Ordering::Relaxed);
    }
}

impl Ears for Heavy {
    fn load(&mut self) -> Result<()> {
        Ok(())
    }
    fn record(&mut self, _: &AtomicBool, _: &Meter) -> Result<Vec<f32>> {
        Ok(Vec::new())
    }
    fn transcribe(&mut self, _: &[f32]) -> Result<String> {
        Ok(String::new())
    }
}

#[test]
fn quitting_skips_waiting_work_and_puts_the_ears_away() {
    let folder = tempfile::tempdir().unwrap();
    let (mut clank, events, heard, _) = robot(&folder, "hello");
    let freed = Arc::new(AtomicBool::new(false));
    clank.ears = Box::new(Heavy(freed.clone()));
    let shared = clank.shared.clone();
    shared.card("Finance", "Still waiting.", true);
    shared.quit();
    let (done, finished) = channel();
    std::thread::spawn(move || {
        clank.run(&events);
        done.send(()).unwrap();
    });
    finished.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
    assert!(freed.load(Ordering::Relaxed) && lock(&heard).is_empty());
}

#[test]
fn it_watches_only_during_a_conversation_and_lets_go_of_the_camera_for_a_photo() {
    let folder = tempfile::tempdir().unwrap();
    let (mut clank, _, heard, _) = robot(&folder, "look");
    let in_use = Arc::new(AtomicBool::new(false));
    (clank.camera, clank.follow) = (Box::new(Mug(in_use.clone())), true);
    clank.handle(Event::Card { title: "Tea".into(), text: String::new(), aloud: false });
    assert!(!in_use.load(Ordering::Relaxed), "a card switched the camera on");
    clank.handle(Event::Talk);
    assert_eq!(*lock(&heard), ["A mug."]);
    assert!(!in_use.load(Ordering::Relaxed) && !clank.shared.view().watching);
}

#[test]
fn a_touch_puts_a_card_away_before_it_starts_a_talk() {
    let folder = tempfile::tempdir().unwrap();
    let (mut clank, events, _, _) = robot(&folder, "hello");
    clank.handle(Event::Card { title: "Tea".into(), text: "Ready.".into(), aloud: false });
    clank.shared.touch();
    assert!(clank.shared.view().card.is_none() && events.try_recv().is_err());
    clank.shared.touch();
    assert!(matches!(events.try_recv(), Ok(Event::Talk)));
}
