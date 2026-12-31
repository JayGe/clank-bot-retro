use super::skill_tests::{aloud, duck};
use super::tests::no_photo;
use super::*;
use crate::lock;

#[test]
fn he_is_told_that_they_just_answered_his_last_question() {
    let folder = tempfile::tempdir().unwrap();
    let answers =
        ["[skill: duck]", "[curious] What should happen?", "[skill: duck]", "[smug] And what happens instead?"];
    let (mut clank, calls) = duck(&folder, &answers);
    clank.answer("I'm stuck", no_photo).unwrap();
    clank.answer("It should print ten lines", no_photo).unwrap();
    let calls = lock(&calls);
    let note = |call: usize| calls[call].1.last().unwrap().content.clone();
    let end = "You already said: \"What should happen?\" What follows is their answer to that. Never ask what they \
already told you, go on to the next step.)\n\nIt should print ten lines";
    assert!(note(3).ends_with(end), "{}", note(3));
    assert!(!note(1).contains("You already said"), "{}", note(1));
}

#[test]
fn an_order_in_the_middle_of_a_skill_is_confirmed_and_nothing_else() {
    let folder = tempfile::tempdir().unwrap();
    let timer = "[happy] Four minutes, starting now. [timer: 4m | tea]";
    let fact = "[happy] Noted, no milk. [remember: likes tea without milk]";
    for (said, first, clean) in [
        ("Set a timer for four minutes.", "[skill: duck] [timer: 4m | tea]", timer),
        ("Remember I like tea without milk", "[skill: duck] [remember: drinks tea]", fact),
    ] {
        let answers = ["[skill: duck]", "[curious] Which tea?", first, clean];
        let (mut clank, calls) = duck(&folder, &answers);
        clank.memory = Memory::open(folder.path().join(format!("{}.json", said.len()))).unwrap();
        clank.answer("I'm stuck", no_photo).unwrap();
        let (heard, reply) = aloud(&mut clank, said);
        assert_eq!((heard.as_str(), reply.skill.as_deref()), (parse(clean).text.as_str(), None));
        assert_eq!((reply.timers.len() + reply.facts.len(), lock(&calls).len()), (1, 4));
    }
}

#[test]
fn a_skill_goes_on_when_nothing_was_ordered_or_he_has_to_look() {
    let folder = tempfile::tempdir().unwrap();
    let tea = "[skill: duck] [timer: 4m | tea]";
    let guess = "[skill: duck] [maybe: trusts eve]";
    for (said, more) in [
        ("I see, my desk lamp", vec!["[skill: duck]"]),
        ("I see, it has two bulbs", vec![guess, "[happy] Neat. [maybe: has two bulbs]"]),
        ("look at this and set a timer", vec![tea, "[happy] Tea. [look] [timer: 4m | tea]"]),
    ] {
        let begun = vec!["[skill: duck]", "[curious] What broke?"];
        let answers = [begun, more, vec!["[smug] And before?"]].concat();
        let (mut clank, _) = duck(&folder, &answers);
        clank.answer("I'm stuck", no_photo).unwrap();
        let reply = clank.answer(said, || Ok(vec![1])).unwrap();
        assert!(reply.text.starts_with("And before?") && reply.skill.is_some(), "{said}: {}", reply.text);
    }
}

#[test]
fn a_skill_stays_silent_for_words_that_were_not_meant_for_him() {
    let folder = tempfile::tempdir().unwrap();
    let (mut clank, _) = duck(&folder, &["[skill: duck]", "[silent]"]);
    clank.follows_up = true;
    let (heard, reply) = aloud(&mut clank, "it is stuck again");
    assert_eq!((heard.as_str(), reply), ("", Reply { silent: true, ..Reply::default() }));

    let tea = "[happy] Tea. [timer: 5m | tea]";
    let (mut clank, _) = duck(&folder, &["[skill: duck] [timer: 5m | tea]", tea, "[silent]"]);
    clank.follows_up = true;
    let (heard, reply) = aloud(&mut clank, "I'm stuck, and tea in five minutes");
    assert_eq!((heard.as_str(), reply.timers.len()), ("Tea.", 1));
}

#[test]
fn a_choice_between_two_jobs_stays_in_what_he_is_shown() {
    let folder = tempfile::tempdir().unwrap();
    let answers = ["[skill: duck]", "[curious] Which two?", "[skill: duck]", "[smug] Say one aloud."];
    let (mut clank, calls) = duck(&folder, &answers);
    clank.answer("I can't decide between two jobs", no_photo).unwrap();
    clank.answer("One pays more, the other is closer to home", no_photo).unwrap();
    let calls = lock(&calls);
    assert_eq!(calls.iter().map(|call| call.1.len()).collect::<Vec<_>>(), [1, 1, 3, 3]);
}

#[test]
fn after_a_photo_he_never_stops_at_let_me_see() {
    let folder = tempfile::tempdir().unwrap();
    let sees = "[smug] The fuse is black. What did you check? [timer: 1m | x]";
    let lost = "I looked, but I lost my words. Ask me to look again.";
    for (clean, words, timers) in [
        ("[curious] Let me see. [look]", lost.to_string(), 0),
        ("[happy] Tea is on. [look] [timer: 5m | tea]", format!("Tea is on. {lost}"), 1),
    ] {
        let (mut clank, _) = duck(&folder, &["[skill: duck] [look]", clean, sees]);
        let (heard, reply) = aloud(&mut clank, "I'm stuck, look at this circuit");
        assert_eq!((heard, reply.timers.len()), (words, timers));
    }
}
