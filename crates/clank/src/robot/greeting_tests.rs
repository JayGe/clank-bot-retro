use super::tests::{Said, noticing, robot};
use super::*;
use crate::bots::Bots;
use crate::bots::Status;
use crate::bots::tests::Fake;
use crate::config::{BotLink, Key};

#[test]
fn he_greets_in_turn_without_opening_the_microphone_and_never_from_his_sleep() {
    let folder = tempfile::tempdir().unwrap();
    let (mut clank, _events, heard, _) = noticing(&folder, "never heard");
    clank.brain.character.hello = vec!["One.".into(), "Two.".into()];
    clank.chat = true;
    for _ in 0..3 {
        clank.handle(Event::Back(None));
    }
    clank.shared.change(|view| view.rest = Rest::Night);
    clank.handle(Event::Back(None));
    assert_eq!(*lock(&heard), ["One.", "Two.", "One."]);
}

#[test]
fn a_good_morning_has_the_name_and_waits_for_nobody_asleep() {
    let folder = tempfile::tempdir().unwrap();
    let (mut clank, _events, heard, _) = robot(&folder, "");
    clank.chat = true;
    clank.brain.character.morning = vec!["Morning.".into()];
    clank.handle(Event::Morning(Some("Sam".into())));
    clank.handle(Event::Morning(None));
    clank.shared.change(|view| view.rest = Rest::Night);
    clank.handle(Event::Morning(None));
    assert_eq!(*lock(&heard), ["Sam. Morning.", "Morning."]);
}

#[test]
fn a_mood_stays_into_the_next_talk_and_then_passes() {
    let folder = tempfile::tempdir().unwrap();
    let (mut clank, _events, _, _) = robot(&folder, "hello");
    clank.handle(Event::Talk);
    clank.ears = Box::new(Said(""));
    clank.shared.change(|view| view.mood = Mood::Offended);
    clank.exchange(Start::Called).unwrap();
    assert_eq!(clank.shared.view().mood, Mood::Offended);
    clank.mind.felt = Instant::now().checked_sub(Duration::from_secs(3600));
    assert!(clank.keep_time().is_none());
    assert_eq!(clank.shared.view().mood, Mood::Neutral);
}

#[test]
fn his_words_leave_the_screen_once_there_was_time_to_read_them() {
    let folder = tempfile::tempdir().unwrap();
    let (mut clank, _events, _, _) = robot(&folder, "hello");
    clank.handle(Event::Talk);
    let words = clank.shared.view().caption;
    assert!(clank.keep_time().is_none() && !words.is_empty());
    assert_eq!(clank.shared.view().caption, words);
    clank.mind.rested = Instant::now().checked_sub(Duration::from_secs(60));
    assert!(clank.keep_time().is_none());
    assert_eq!(clank.shared.view().caption, "");
}

#[test]
fn news_from_a_persons_own_bot_waits_until_he_sees_that_person() {
    let folder = tempfile::tempdir().unwrap();
    let (mut clank, _, heard, _) = robot(&folder, "");
    let link = BotLink {
        name: "inbox".into(),
        url: "https://example.test".into(),
        key: Key::new("k"),
        owner: Some("Sam".into()),
    };
    let web = Fake(Arc::new(std::sync::Mutex::new(200)), Arc::default());
    let path = folder.path().join("own-jobs.json");
    let bots = Arc::new(Bots::open(Box::new(move || vec![link.clone()]), Box::new(web), path).unwrap());
    let (sender, events) = std::sync::mpsc::channel();
    clank.shared = Arc::new(Shared::new(bots.clone(), sender));
    clank.brain.bots = bots.clone();
    clank.shared.meet(Some("Sam"));
    let id = bots.send("inbox", "mail?").unwrap();
    clank.shared.meet(None);
    clank.shared.job_changed(&id, Status::Done("Your doctor wrote.".into())).unwrap();
    assert!(events.try_recv().is_err() && clank.shared.view().staff.is_empty());
    clank.shared.meet(Some("Sam"));
    let card = events.try_recv().unwrap();
    clank.shared.meet(Some("Alex"));
    clank.handle(card);
    assert!(lock(&heard).is_empty() && clank.shared.view().card.is_none(), "Alex heard Sam's mail");
    clank.shared.meet(Some("Sam"));
    clank.handle(events.try_recv().unwrap());
    assert_eq!(*lock(&heard), ["Inbox. Your doctor wrote."]);
    clank.shared.meet(None);
    clank.shared.meet(Some("Sam"));
    assert!(events.try_recv().is_err(), "he said it twice");
}
