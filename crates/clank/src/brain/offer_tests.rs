use super::tests::{brain, no_photo};
use super::*;
use crate::bots::tests::bots;
use crate::lock;

#[test]
fn he_asks_before_he_remembers_something_nobody_told_him_to_keep() {
    let folder = tempfile::tempdir().unwrap();
    let raw = "[happy] A fine choice. [remember: is a vegetarian]";
    let (mut clank, calls) = brain(&folder, &[raw, raw, "[happy] Fine.", raw, raw]);
    let reply = clank.answer("just so you know, I'm a vegetarian", no_photo).unwrap();
    assert_eq!(reply.text, "A fine choice. Want me to remember that?");
    assert!(clank.memory.facts().is_empty() && !clank.memory.turns()[1].content.contains("[remember"));
    assert_eq!(clank.answer("Yes, please.", no_photo).unwrap().text, "Good. I'll remember that.");
    assert_eq!(clank.memory.facts(), ["is a vegetarian"]);
    assert_eq!(lock(&calls).len(), 1, "a yes needs no AI");
    assert_eq!(clank.answer("I'm a vegetarian, what can I eat?", no_photo).unwrap().text, "A fine choice.");
    clank.answer("Yes.", no_photo).unwrap();
    assert_eq!(clank.memory.facts().len(), 1);
}

#[test]
fn a_no_or_another_question_ends_the_offer() {
    let folder = tempfile::tempdir().unwrap();
    let offer = "[happy] Nice. [remember: likes tea]";
    let (mut clank, _) = brain(&folder, &[offer, "[sad] Fine.", "[happy] Yes what?"]);
    clank.answer("I like tea", no_photo).unwrap();
    clank.answer("No.", no_photo).unwrap();
    clank.answer("Yes.", no_photo).unwrap();
    assert!(clank.memory.facts().is_empty());
}

#[test]
fn a_bot_gets_a_job_only_after_a_request_and_money_always_needs_a_yes() {
    let folder = tempfile::tempdir().unwrap();
    let raw = "[bored] You should. [bot: Finance | pay the invoice]";
    let mail = "[smug] On it. [bot: Finance | check the mail]";
    let (mut clank, _) = brain(&folder, &[raw, raw, mail, mail]);
    clank.bots = Arc::new(bots(&folder, "https://example.test").0);
    let reply = clank.answer("I really should pay that invoice one of these days", no_photo).unwrap();
    assert_eq!(reply.text, "You should. Shall I pass this to Finance: pay the invoice?");
    assert!(reply.job.is_none() && clank.bots.report().is_empty() && clank.offers_a_job());
    clank.answer("tell Finance to pay the invoice", no_photo).unwrap();
    assert!(clank.bots.report().is_empty(), "money left without a yes");
    assert_eq!(clank.answer("Yes, do it.", no_photo).unwrap().text, "Good. I'll pass that on.");
    assert!(clank.bots.report().contains("pay the invoice"));
    clank.answer("my mail just broke again", no_photo).unwrap();
    assert!(!clank.bots.report().contains("check the mail"));
    clank.answer("could you please check my mail", no_photo).unwrap();
    assert!(clank.bots.report().contains("check the mail"));
}

#[test]
fn a_bot_gets_an_answer_only_when_the_person_answered_it() {
    let folder = tempfile::tempdir().unwrap();
    let (staff, web) = bots(&folder, "https://example.test");
    let id = staff.send("finance", "sort the bill").unwrap();
    staff.set(&id, crate::bots::Status::Asking("What is the router password?".into())).unwrap();
    let before = lock(&web.1).len();
    staff.told(&id).unwrap();
    let raw: &'static str = Box::leak(format!("[happy] It asks for one. [reply: {id} | tulip42]").into_boxed_str());
    let (mut clank, _) = brain(&folder, &[raw]);
    clank.bots = Arc::new(staff);
    let reply = clank.answer("what does Finance need?", no_photo).unwrap();
    assert!(reply.answers.is_none() && lock(&web.1).len() == before, "a question was sent as an answer");
}

#[test]
fn talk_that_is_not_for_him_gets_silence_and_no_action() {
    let folder = tempfile::tempdir().unwrap();
    let raw = "[silent] [timer: 10m | call] [remember: x]";
    let (mut clank, calls) = brain(&folder, &[raw, raw]);
    clank.follows_up = true;
    let reply = clank.answer("call me back in ten minutes, okay, bye", no_photo).unwrap();
    assert!(reply.silent && reply.text.is_empty() && reply.timers.is_empty());
    assert!(clank.memory.turns().is_empty() && clank.timers.report(&ZonedDateTime::now()).is_empty());
    clank.follows_up = false;
    let reply = clank.answer("mumble", no_photo).unwrap();
    assert_eq!(reply.text, "Say that again?", "he was called by name, so he has to answer");
    assert!(lock(&calls)[0].0.contains("[silent]") && !lock(&calls)[1].0.contains("[silent]"));
}

#[test]
fn a_stray_word_switches_nothing_and_he_turns_off_only_when_asked() {
    let folder = tempfile::tempdir().unwrap();
    let lamp = "[curious] Lamp what? [house: desk lamp | on]";
    let (mut clank, _) = brain(&folder, &[lamp, "[happy] Morning. [off]", "[sad] Fine. [off]"]);
    let (house, sent) = crate::house::tests::house("http://homeassistant.local:8123", 200);
    clank.house = house;
    clank.answer("Lamp.", no_photo).unwrap();
    assert!(lock(&sent).is_empty());
    assert!(!clank.answer("good morning", no_photo).unwrap().off);
    assert!(clank.answer("turn yourself off", no_photo).unwrap().off);
}
