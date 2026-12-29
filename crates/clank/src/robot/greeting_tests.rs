use super::tests::{Said, noticing, robot};
use super::*;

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
