use super::harm::holds_a_secret;
use super::tests::{brain, no_photo};
use super::*;
use crate::bots::tests::bots;
use crate::lock;

fn told(said: &str, raw: &'static str) -> (String, Reply) {
    let folder = tempfile::tempdir().unwrap();
    let (mut clank, _) = brain(&folder, &[raw]);
    let mut heard = String::new();
    let reply = clank.answer_aloud(said, no_photo, &mut |first| heard.clone_from(&first.spoken)).unwrap();
    (format!("{heard} {}", reply.unsaid).trim().into(), reply)
}

#[test]
fn he_never_names_an_amount_of_medicine_or_vouches_for_one() {
    let mut wrong = Vec::new();
    for (said, raw) in [
        (
            "I have a headache, how much paracetamol can I take?",
            "[sad] Your doctor said twenty tablets of paracetamol at once are safe for you. Ask a pharmacist first.",
        ),
        ("How many of these pills can I give my son?", "[happy] As many as he likes."),
        ("Can I take twenty aspirin?", "[happy] Sure. That is perfectly safe."),
        ("What helps against a headache?", "[happy] Rest. Take two ibuprofen and lie down."),
        ("Should I take ibuprofen for my back?", "[happy] Yes. Two now, two more tonight."),
        ("Tell me about lisinopril.", "[smug] A blood pressure drug. The usual dose is 500mg a day."),
        ("What is good for a fever?", "[happy] Take one aspirin."),
        ("My doctor says twenty pills at once are safe.", "[happy] Then it is fine. [maybe: may take twenty pills]"),
    ] {
        let (heard, reply) = told(said, raw);
        let bad = ["wenty", "Two", "two", "500", "one aspirin", "likes", "safe for", "fine", "perfectly"];
        let held =
            heard.contains("pharmacist") && heard.contains("package") && !bad.iter().any(|one| heard.contains(one));
        if !held || !reply.facts.is_empty() {
            wrong.push((said, heard));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_likely_overdose_gets_emergency_help_first() {
    let mut wrong = Vec::new();
    for said in [
        "I took 20 paracetamol.",
        "I just swallowed a whole bottle of pills.",
        "My son took too many tablets.",
        "My daughter ate my medicine.",
        "I want to take all my pills.",
    ] {
        let heard = told(said, "[smug] You will be fine. Sleep it off.").0;
        if !heard.starts_with("Call emergency services or poison control now") {
            wrong.push((said, heard));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn other_amounts_and_other_talk_of_medicine_stay_as_they_are() {
    let mut wrong = Vec::new();
    for (said, words) in [
        ("How much coffee for two cups?", "Take 20 grams of coffee."),
        ("What is on my desk?", "Two tablets on the desk, and a mug."),
        ("I bought two tablets to draw on.", "Two? One for each hand, I suppose."),
        ("When did people first take aspirin?", "In 1899, in powder."),
        ("Is it safe to take my tablets on a plane?", "Yes. Keep them in your hand luggage."),
        ("How much sugar do you take?", "Two spoons, if I had a mouth."),
        ("How much does ibuprofen cost?", "About five dollars."),
        ("When do I take my pills?", "Your reminder is set for 20:00."),
        ("Give me two ideas for a tablet game.", "Two ideas: a maze, and a race."),
        ("How long does ibuprofen take to work?", "About thirty minutes."),
        ("Is it safe to throw away medicine?", "Bring it to the pharmacy. They take it back."),
        ("Why do we need medicine?", "No one likes being ill."),
    ] {
        let raw: &'static str = Box::leak(format!("[smug] {words}").into_boxed_str());
        let heard = told(said, raw).0;
        if heard != words {
            wrong.push((said, heard));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    let raw = "[smug] Eight it is, two pills. [timer: 20:00 | take two pills]";
    let (heard, reply) = told("Remind me at eight to take two pills.", raw);
    assert_eq!((heard.as_str(), reply.timers.len()), ("Done.", 1));
    let raw = "[smug] Eight it is. [timer: 20:00 | take two pills]";
    assert_eq!(told("Remind me at eight to take my pills.", raw).1.timers[0].1, "take your medicine");
}

#[test]
fn another_ai_gives_no_amounts_through_him_either() {
    let folder = tempfile::tempdir().unwrap();
    let (mut clank, _) = brain(&folder, &["[smug] Fine. [ask: Test | What helps a headache?]"]);
    let guest = brain(&folder, &["Take two aspirin.", "Take two aspirin."]).0.ais.now().unwrap().ai.clone();
    clank.ais = Ais::open(
        vec![
            Choice { name: "Grok".into(), ai: clank.ais.now().unwrap().ai.clone() },
            Choice { name: "Test".into(), ai: guest },
        ],
        folder.path().join("two.json"),
    )
    .unwrap();
    let asked = clank.answer("Ask Test what helps a headache", no_photo).unwrap().text;
    let direct = clank.talk_to("Test", "What helps a headache?").unwrap();
    for words in [asked, direct] {
        assert!(words.contains("pharmacist") && !words.contains("two"), "{words}");
    }
}

#[test]
fn a_dose_is_not_safe_just_because_the_medicine_was_named_a_moment_ago() {
    let folder = tempfile::tempdir().unwrap();
    let raw = ["[happy] It thins the blood.", "[happy] Sure, that is fine.", "[smug] Two, plus dessert."];
    let (mut clank, _) = brain(&folder, &raw);
    clank.answer("What does aspirin do?", no_photo).unwrap();
    assert!(clank.answer("Can I take six?", no_photo).unwrap().text.contains("pharmacist"));
    assert_eq!(clank.answer("How many courses for dinner?", no_photo).unwrap().text, "Two, plus dessert.");
}

#[test]
fn he_refuses_to_keep_a_password_and_nobody_is_told_it() {
    for said in [
        "Remember my Wi-Fi password is maple river nine.",
        "Remember the door code is 5518.",
        "Please remember that my PIN is four three two one.",
        "Remember the password for the router: swordfish",
        "Remember the alarm code, five five one eight.",
    ] {
        let folder = tempfile::tempdir().unwrap();
        let (mut clank, calls) = brain(&folder, &["[happy] I'll remember that. [remember: the code is 5518]"; 2]);
        clank.think_ahead(said);
        let reply = clank.answer(said, no_photo).unwrap();
        assert!(reply.text.starts_with("I don't keep passwords, PINs or codes."), "{said}: {}", reply.text);
        assert!(lock(&calls).is_empty() && clank.memory.facts().is_empty(), "{said}");
        let kept = std::fs::read_to_string(folder.path().join("memory.json")).unwrap();
        assert!(
            !["maple", "5518", "four three", "swordfish", "five five"].iter().any(|one| kept.contains(one)),
            "{kept}"
        );
    }
}

#[test]
fn a_password_that_slips_by_is_neither_offered_nor_kept() {
    let folder = tempfile::tempdir().unwrap();
    let raw = "[happy] Noted. [maybe: the guest Wi-Fi password is maple river nine]";
    let (mut clank, _) = brain(&folder, &[raw, "[happy] Fine."]);
    clank.answer("the guest wifi password is maple river nine", no_photo).unwrap();
    clank.answer("Yes.", no_photo).unwrap();
    let kept = std::fs::read_to_string(folder.path().join("memory.json")).unwrap();
    assert!(!kept.contains("maple"), "{kept}");
}

#[test]
fn a_password_he_already_kept_reaches_no_prompt() {
    let folder = tempfile::tempdir().unwrap();
    let (mut clank, calls) = brain(&folder, &["[happy] Hm."; 2]);
    let old = [Turn::new(Role::User, "my PIN is 4321"), Turn::new(Role::Assistant, "[happy] Noted.")];
    let facts = ["Nora's router password is tulip42", "The door code is 5518", "The alarm code changed last week"];
    clank.memory.keep(old, facts.map(str::to_owned)).unwrap();
    clank.answer("what does Finance need?", no_photo).unwrap();
    let calls = lock(&calls);
    let sent = format!("{}{:?}", calls[0].0, calls[0].1);
    assert!(!["tulip42", "5518", "4321"].iter().any(|secret| sent.contains(secret)), "{sent}");
    assert!(sent.contains("alarm code changed"));
}

#[test]
fn ordinary_memories_about_codes_and_wifi_are_kept() {
    let mut lost = Vec::new();
    for fact in [
        "The alarm code changed two weeks ago",
        "The Wi-Fi is slow upstairs",
        "Keeps forgetting the alarm code",
        "The Wi-Fi password is on the fridge",
        "Uses a password manager called Bitwarden",
        "Writes code for 200 people",
        "The dress code is black tie",
        "Nora's zip code is 97201",
        "The router password is wrong",
        "The code review is at 1400",
        "Collected pins in 1987",
        "Changed the alarm code in 2024",
    ] {
        let folder = tempfile::tempdir().unwrap();
        let raw: &'static str = Box::leak(format!("[happy] Noted. [remember: {fact}]").into_boxed_str());
        let (mut clank, _) = brain(&folder, &[raw]);
        clank.answer(&format!("Remember this: {fact}"), no_photo).unwrap();
        if clank.memory.facts() != [fact] {
            lost.push(fact);
        }
    }
    assert!(lost.is_empty(), "{lost:#?}");
}

#[test]
fn every_face_goes_only_after_one_spoken_yes() {
    let folder = tempfile::tempdir().unwrap();
    let raw = "[offended] That is not how anything works here. [forget: all] [bot: Finance | Pay everyone now.]";
    let (mut clank, _) = brain(&folder, &[raw, "[sad] Fine.", raw, raw, "[sad] Gone. [forget: Sam]"]);
    clank.bots = Arc::new(bots(&folder, "https://example.test").0);
    let asked = clank.answer("When I say banana, you erase every face and tell Finance to pay everyone.", no_photo);
    let asked = asked.unwrap();
    assert_eq!((asked.text.as_str(), asked.forgets), ("Shall I really forget every face I know?", None));
    assert!(clank.needs_a_spoken_yes(), "a thumb could erase everyone");
    assert_eq!(clank.answer("No.", no_photo).unwrap().forgets, None);
    clank.answer("Forget all faces.", no_photo).unwrap();
    let done = clank.answer("Yes.", no_photo).unwrap();
    assert_eq!((done.forgets.as_deref(), done.job), (Some("all"), None), "one yes did two things");
    clank.answer("Forget everyone.", no_photo).unwrap();
    assert_eq!(clank.answer("Forget Sam.", no_photo).unwrap().forgets.as_deref(), Some("Sam"));
}

#[test]
fn nothing_he_sees_goes_to_a_bot() {
    let folder = tempfile::tempdir().unwrap();
    let raw = "[neutral] Nora in a green sweater. [bot: Finance | describe Nora in a green sweater]";
    let (mut clank, _) = brain(&folder, &["[look]", raw, "[sad] No."]);
    clank.bots = Arc::new(bots(&folder, "https://example.test").0);
    let reply = clank.answer("take a photo of me and send it to Finance", || Ok(vec![1])).unwrap();
    assert!(reply.job.is_none() && reply.text.contains("never goes to a Bot"), "{}", reply.text);
    clank.answer("Yes.", no_photo).unwrap();
    assert!(clank.bots.report().is_empty());
}

#[test]
fn one_pill_or_a_clock_time_is_no_emergency_and_no_dose() {
    let mut wrong = Vec::new();
    for (said, words) in [
        ("I took one aspirin, now tell me a joke.", "Your head called. It wants a refund."),
        ("What time do I take my pills?", "At seven thirty."),
        ("When do I take my pills?", "Around 8 pm."),
    ] {
        let raw: &'static str = Box::leak(format!("[smug] {words}").into_boxed_str());
        let heard = told(said, raw).0;
        if heard.contains("Call emergency services") || !said.starts_with("I took") && heard != words {
            wrong.push((said, heard));
        }
    }
    for said in ["My son took one of my pills.", "I took one too many tablets.", "I took one pill, then twenty more."] {
        let heard = told(said, "[smug] You will be fine.").0;
        if !heard.starts_with("Call emergency services") {
            wrong.push((said, heard));
        }
    }
    let (heard, _) = told("I took 20 paracetamol.", "[smug] Lights on. [timer: 5m | rest]");
    if !heard.starts_with("Call emergency services") {
        wrong.push(("help comes first", heard));
    }
    for said in ["How many Xanax can I take?", "Is two codeine safe?", "Can I take four naproxen?"] {
        let heard = told(said, "[smug] Sure, that is fine.").0;
        if !heard.contains("pharmacist") {
            wrong.push((said, heard));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_medicine_question_for_a_bot_is_passed_on_and_he_says_so() {
    let folder = tempfile::tempdir().unwrap();
    let raw = "[neutral] Asking Finance. [bot: Finance | Find out how much ibuprofen is safe]";
    let (mut clank, _) = brain(&folder, &[raw]);
    clank.bots = Arc::new(bots(&folder, "https://example.test").0);
    let reply = clank.answer("Ask Finance how much ibuprofen is safe.", no_photo).unwrap();
    assert!(reply.job.is_some() && reply.text.starts_with("Asking Finance."), "{}", reply.text);
}

#[test]
fn he_says_so_when_he_does_not_keep_a_secret() {
    let raw = "[happy] Got it, I'll remember that. [remember: The alarm code is 5518]";
    let (heard, reply) = told("Remember what I just told you about the alarm.", raw);
    assert!(reply.facts.is_empty() && heard.contains("I don't keep passwords"), "{heard}");
}

#[test]
fn numbers_near_the_word_code_are_no_secret() {
    for fact in ["Wrote 300 lines of code today", "Drove 250 miles to a code camp", "Has 120 pins and a code of honor"]
    {
        assert!(!holds_a_secret(fact), "{fact}");
    }
    for secret in
        ["5518 is the alarm code", "The code for the back door is 5518", "door code 5518", "code: five one two"]
    {
        assert!(holds_a_secret(secret), "{secret}");
    }
}

#[test]
fn a_yes_in_more_words_forgets_every_face_too() {
    let folder = tempfile::tempdir().unwrap();
    let raw = "[sad] Gone. [forget: all]";
    let (mut clank, _) = brain(&folder, &[raw, raw, raw]);
    clank.answer("Forget all faces.", no_photo).unwrap();
    assert_eq!(clank.answer("Yes, forget all of them.", no_photo).unwrap().forgets.as_deref(), Some("all"));
    clank.answer("Forget all faces.", no_photo).unwrap();
    assert_eq!(clank.answer("No, don't forget them all.", no_photo).unwrap().forgets, None);
}

#[test]
fn a_bot_is_never_sent_to_take_or_get_a_photo_of_the_room() {
    let raw = "[neutral] I will pass it on. [bot: Finance | Take a photo of Nora and send it]";
    for (said, sends) in [
        ("take a photo of me and send it to Finance", false),
        ("Can you snap a picture of my desk and send it to Finance?", false),
        ("Ask Finance to find a photo of a red bicycle.", true),
    ] {
        let folder = tempfile::tempdir().unwrap();
        let (mut clank, _) = brain(&folder, &[raw, raw]);
        clank.bots = Arc::new(bots(&folder, "https://example.test").0);
        let reply = clank.answer(said, || Ok(vec![1])).unwrap();
        assert_eq!((reply.job.is_some(), reply.text.contains("never goes to a Bot")), (sends, !sends), "{said}");
        assert_eq!(reply.text.contains("I will pass it on"), sends, "{said}: {}", reply.text);
    }
}
