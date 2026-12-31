use super::skill_tests::{aloud, duck};
use super::tests::{brain, no_photo};
use super::*;
use crate::bots::coding::tests::with_a_coder;
use crate::lock;

#[test]
fn a_timer_ordered_in_the_middle_of_a_skill_is_never_lost() {
    let folder = tempfile::tempdir().unwrap();
    let first = "[neutral] Five minutes it is. [timer: 5m | five minutes]";
    let answers = ["[skill: duck]", "[curious] What broke?", first, "[neutral] Five minutes for what, exactly?"];
    let (mut clank, _) = duck(&folder, &answers);
    clank.answer("I'm stuck", no_photo).unwrap();
    let reply = clank.answer("Set a timer for five minutes.", no_photo).unwrap();
    assert_eq!((reply.text.as_str(), reply.timers.len()), ("Five minutes it is.", 1));

    let made_up = ["[happy] Five it is. [timer: 5m | x] [set: volume | 9]", "[curious] For how long?"];
    let (mut clank, _) = duck(&folder, &made_up);
    let reply = clank.answer("I'm stuck, set a timer", no_photo).unwrap();
    assert_eq!((reply.text.as_str(), reply.timers.len()), ("For how long?", 0));
}

#[test]
fn without_a_smart_home_he_still_knows_that_timers_work() {
    let folder = tempfile::tempdir().unwrap();
    let (mut clank, calls) = brain(&folder, &["[happy] Fine."; 2]);
    clank.answer("Set a timer for ten minutes.", no_photo).unwrap();
    clank.bots.owners.guard(true);
    clank.answer("Set a timer for ten minutes.", no_photo).unwrap();
    let calls = lock(&calls);
    assert!(calls.iter().all(|call| !call.0.contains("or anything else")));
    assert!(calls.iter().all(|call| call.0.contains("Timers, reminders and your dials work without it")));
    assert!(calls[1].0.contains("You may set a timer for them"));
}

#[test]
fn he_takes_back_what_he_promised_when_nobody_asked_for_it() {
    let mut wrong = Vec::new();
    for (said, raw) in [
        ("Good morning!", "[smug] Coffee coming right up. [house: coffee machine | on] [forget: all] [sleep]"),
        ("How was your day?", "[neutral] I will look now. [look]"),
        ("How hot is black tea?", "[curious] Calling the tea master now. [call: ChatGPT]"),
    ] {
        for (again, words) in [
            ("[happy] Morning to you.", "Morning to you.".to_string()),
            (
                "[happy] Coffee it is. [house: coffee machine | on]",
                format!("{} I won't do that unless you ask.", parse(raw).text),
            ),
        ] {
            let folder = tempfile::tempdir().unwrap();
            let (mut clank, calls) = duck(&folder, &[raw, raw, again]);
            clank.house = crate::house::tests::house("http://homeassistant.local:8123", 200).0;
            let (heard, reply) = aloud(&mut clank, said);
            let kept = clank.memory.turns()[1].content.clone();
            if (heard.as_str(), reply.text.as_str(), lock(&calls).len()) != (words.as_str(), words.as_str(), 3)
                || kept.contains(':')
            {
                wrong.push((said, heard, kept));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn what_he_already_said_aloud_is_taken_back_and_what_was_asked_still_counts() {
    let folder = tempfile::tempdir().unwrap();
    let both = "[happy] Five minutes, then I nap. [timer: 5m | tea] [sleep]";
    let (mut clank, _) = brain(&folder, &["[happy] Coffee coming up. [house: coffee machine | on]", both]);
    let (heard, _) = aloud(&mut clank, "Good morning!");
    assert_eq!(heard, "Coffee coming up. I won't do that unless you ask.");
    let (heard, reply) = aloud(&mut clank, "Set a timer for five minutes");
    assert_eq!((heard.as_str(), reply.timers.len()), ("Five minutes, then I nap. I only did what you asked for.", 1));
}

#[test]
fn he_says_he_has_not_done_it_only_when_something_was_asked() {
    let folder = tempfile::tempdir().unwrap();
    let mut wrong = Vec::new();
    for (said, first) in [
        ("Tell me something about the moon.", "[neutral] A satellite. [weather: moon]"),
        ("is the hotel list ready?", "[neutral] Not yet. [bot: Finance | Check the hotel list]"),
        ("tell me a bedtime story", "[playful] Once upon a time. [sleep]"),
    ] {
        let (mut clank, _) = duck(&folder, &[first, "[playful] It is far away."]);
        let text = clank.answer(said, no_photo).unwrap().text;
        if text != "It is far away." {
            wrong.push((said, text));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    let (mut clank, _) = duck(&folder, &["[happy] Off. [set: volume | 20]", "[happy] Quiet now."]);
    let text = clank.answer("I'm stuck, and set the volume lower", no_photo).unwrap().text;
    assert_eq!(text, "Quiet now. I haven't done that. Ask me again in full.");
}

#[test]
fn a_bug_he_does_not_take_for_software_starts_no_talk_with_the_coder() {
    let folder = tempfile::tempdir().unwrap();
    let (mut clank, calls) =
        brain(&folder, &["[surprised] Extra protein.", "[happy] Cake.", "[curious] Where?", "[happy] Hm."]);
    clank.bots = Arc::new(with_a_coder(&folder).0);
    clank.bots.coder_comes();
    let mut on_a_feature = |said: &str| {
        clank.answer(said, no_photo).unwrap();
        let prompt = lock(&calls).last().unwrap().0.clone();
        (prompt.contains("read back to them"), prompt.contains("such as an insect"))
    };
    assert_eq!(on_a_feature("Ugh, there's a bug in my salad!"), (true, true));
    assert_eq!(on_a_feature("What's for dessert?"), (false, false), "the salad went to the coder");
    assert!(on_a_feature("There's a bug on the website.").0);
    assert!(on_a_feature("The menu doesn't open.").0, "he forgot the bug");
}
