fn simple(said: &str) -> String {
    said.chars().filter(|letter| letter.is_alphabetic() || *letter == ' ').collect::<String>().to_lowercase()
}

pub fn is_enough(said: &str) -> bool {
    let enough = ["you", "thank you", "thanks", "thats all", "never mind", "nothing", "stop", "no thanks", "be quiet"];
    enough.contains(&simple(said).trim())
}

pub fn is_yes(said: &str) -> bool {
    let kept = simple(said);
    let mut words = kept.split_whitespace();
    let more = [
        "yes", "yeah", "please", "sure", "really", "do", "it", "turn", "off", "yourself", "clank", "go", "ahead", "im",
        "you", "can", "good", "night", "ok", "okay",
    ];
    matches!(words.next(), Some("yes" | "yeah" | "yep" | "sure")) && words.all(|word| more.contains(&word))
}

pub fn is_goodbye(said: &str, name: &str) -> bool {
    let kept = simple(said);
    let words: Vec<_> = kept.split_whitespace().collect();
    let short = words.len() <= 4 && words.iter().any(|word| matches!(*word, "goodbye" | "bye"));
    short
        || matches!(words.as_slice(), ["hang", "up", ..])
        || kept.trim_start().starts_with(&format!("back to {}", name.to_lowercase()))
}

pub fn is_for_him(said: &str, name: &str) -> bool {
    let (kept, name) = (simple(said), name.to_lowercase());
    let words = kept.split_whitespace().collect::<Vec<_>>().join(" ");
    let greeted = ["hey ", "hi ", "okay ", "ok "].iter().find_map(|hello| words.strip_prefix(hello));
    let named =
        greeted.unwrap_or(&words).strip_prefix(&name).is_some_and(|rest| rest.is_empty() || rest.starts_with(' '));
    let sights = [
        "what do you see",
        "what can you see",
        "what are you seeing",
        "what are you looking at",
        "what am i holding",
        "what am i wearing",
        "can you see me",
        "can you see this",
        "do you see me",
        "do you see this",
        "look at me",
        "look at this",
    ];
    named || sights.iter().any(|sight| words.starts_with(sight))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_real_goodbye_ends_a_call() {
        for said in ["Goodbye.", "Okay, bye!", "Hang up.", "Back to Clank, please.", "Thanks, goodbye."] {
            assert!(is_goodbye(said, "Clank"), "{said} did not hang up");
        }
        for said in ["Did they say goodbye to the old plan?", "Buy milk.", "Should I hang up the picture?", ""] {
            assert!(!is_goodbye(said, "Clank"), "{said} hung up");
        }
    }

    #[test]
    fn enough_and_yes_are_whole_answers() {
        assert!(is_enough("Stop!") && is_enough("That's all.") && !is_enough("Stop the timer."));
        assert!(is_yes("Yes, please.") && !is_yes("Not yet.") && !is_yes("Yesterday was fun."));
        assert!(
            is_yes("Yes, turn yourself off.")
                && is_yes("Yes, I'm sure.")
                && !is_yes("Yes, what is the weather tomorrow?")
        );
    }

    #[test]
    fn his_name_and_his_eyes_are_his_even_during_a_call() {
        for said in ["What do you see?", "Clank, how are you?", "Hey, Clank!", "What am I holding?"] {
            assert!(is_for_him(said, "Clank"), "{said} went to the Bot");
        }
        for said in ["What do you think?", "Tell Clank to wait.", "Clankers are fun.", "Look at my calendar.", ""] {
            assert!(!is_for_him(said, "Clank"), "{said} stayed with Clank");
        }
    }
}
