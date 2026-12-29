pub fn simple(said: &str) -> String {
    said.chars().filter(|letter| letter.is_alphabetic() || *letter == ' ').collect::<String>().to_lowercase()
}

pub fn is_yes(said: &str) -> bool {
    let kept = simple(said);
    let mut words = kept.split_whitespace();
    let more = [
        "yes", "yeah", "please", "sure", "really", "do", "it", "turn", "off", "yourself", "clank", "go", "ahead", "im",
        "you", "can", "good", "night", "ok", "okay", "that", "remember", "pass", "send", "on",
    ];
    matches!(words.next(), Some("yes" | "yeah" | "yep" | "sure")) && words.all(|word| more.contains(&word))
}

pub fn needs_eyes(said: &str) -> bool {
    let said = said.to_lowercase().replace(|letter: char| !letter.is_alphanumeric(), " ");
    let words = said.split_whitespace().collect::<Vec<_>>().join(" ");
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
    sights.iter().any(|sight| words.find(sight).is_some_and(|at| at <= 15))
}

pub fn asks_to_see(said: &str) -> bool {
    let sights = [
        "see", "look", "looks", "looking", "photo", "picture", "read", "this", "that", "these", "those", "here", "it",
        "now", "color", "colour", "wearing", "holding", "camera", "watch", "show", "front", "desk", "room", "eyes",
        "am", "me",
    ];
    has_a_word(said, &sights)
}

pub fn asks_for_everyone(said: &str) -> bool {
    has_a_word(said, &["all", "every", "everyone", "everybody", "faces", "everything"])
}

pub fn asks_for_a_call(said: &str) -> bool {
    let said = said.to_lowercase();
    let words: Vec<_> = said.split(|letter: char| !letter.is_alphanumeric()).collect();
    let ways = ["put", "patch", "connect", "transfer", "talk", "speak", "chat", "call", "phone", "ring", "dial"];
    words.iter().any(|word| ways.contains(word)) || said.contains("get me ")
}

fn has_a_word(said: &str, wanted: &[&str]) -> bool {
    said.to_lowercase().split(|letter: char| !letter.is_alphanumeric()).any(|word| wanted.contains(&word))
}

pub fn asks_where(said: &str) -> bool {
    has_a_word(said, &["where", "find", "lost", "seen", "saw", "see", "left", "last", "desk", "missing", "remember"])
}

pub fn asks_to_meet(said: &str) -> bool {
    has_a_word(said, &["face", "recognize", "recognise", "remember", "know", "meet", "name"])
}

pub fn asks_to_learn_a_face(said: &str) -> bool {
    let learn = ["remember", "memorize", "memorise", "learn", "save", "recognize", "recognise", "meet"];
    let first = said.split(|letter: char| !letter.is_alphanumeric()).find(|word| !word.is_empty());
    let only_asks =
        first.is_some_and(|word| ["do", "did", "have", "who", "why"].contains(&word.to_lowercase().as_str()));
    let refuses = said.contains("n't") || said.contains("n’t") || has_a_word(said, &["forget", "stop", "not", "never"]);
    !only_asks && !refuses && has_a_word(said, &learn) && has_a_word(said, &["face"])
}

pub fn asks_to_forget(said: &str) -> bool {
    has_a_word(said, &["forget", "delete", "erase", "remove"])
}

pub fn asks_to_sleep(said: &str) -> bool {
    has_a_word(said, &["night", "goodnight", "sleep", "nap", "bed", "bedtime", "rest"])
}

pub fn asks_another_ai(said: &str) -> bool {
    let ais = [
        "ask", "asks", "asking", "opinion", "ai", "ais", "switch", "chatgpt", "gpt", "openai", "claude", "cloud",
        "grok",
    ];
    has_a_word(said, &ais)
}

pub fn names(said: &str, name: &str) -> bool {
    let first = name.split([',', ' ']).next().unwrap_or_default().to_lowercase();
    !first.is_empty() && has_a_word(said, &[first.as_str()])
}

pub fn asks_to_remember(said: &str) -> bool {
    has_a_word(said, &["remember", "memorize", "memorise"])
}

pub fn asks_to_turn_off(said: &str) -> bool {
    has_a_word(said, &["off", "shut", "shutdown", "down", "power", "quit"])
}

pub fn is_question(said: &str) -> bool {
    let starts = ["what", "who", "is", "are", "did", "does", "do", "how", "when", "why", "which", "has", "have"];
    let first = said.split(|letter: char| !letter.is_alphanumeric()).find(|word| !word.is_empty());
    said.trim_end().ends_with('?') || first.is_some_and(|word| starts.contains(&word.to_lowercase().as_str()))
}

pub fn is_about_money(words: &str) -> bool {
    let money =
        ["pay", "buy", "purchase", "order", "transfer", "wire", "approve", "donate", "subscribe", "sell", "spend"];
    has_a_word(words, &money) || (words.contains(['$', '€']) && has_a_word(words, &["send"]))
}

pub fn asks_for_a_job(said: &str, bots: &[String]) -> bool {
    let polite =
        ["please", "hey", "ok", "okay", "clank", "can", "could", "would", "will", "you", "and", "then", "now", "just"];
    let deeds = [
        "ask",
        "tell",
        "send",
        "check",
        "find",
        "book",
        "research",
        "email",
        "write",
        "draft",
        "schedule",
        "plan",
        "search",
        "forward",
        "arrange",
        "summarize",
    ];
    let said = said.to_lowercase();
    let mut words = said.split(|letter: char| !letter.is_alphanumeric()).filter(|word| !word.is_empty());
    let first = words.find(|word| !polite.contains(word));
    let told = ["need you to", "want you to"].iter().any(|phrase| said.contains(phrase));
    told || first.is_some_and(|word| deeds.contains(&word)) || (names_a_bot(&said, bots) && !is_question(&said))
}

pub fn asks_to_be_told(said: &str) -> bool {
    has_a_word(
        said,
        &[
            "when", "know", "tell", "remind", "if", "once", "until", "watch", "watching", "lookout", "eye", "stop",
            "cancel",
        ],
    )
}

pub fn asks_to_watch(said: &str) -> bool {
    has_a_word(said, &["watch", "watching", "notice", "noticing", "eyes", "camera", "look", "looking"])
}

pub fn names_a_bot(said: &str, bots: &[String]) -> bool {
    let bots = bots.join(" ").to_lowercase();
    let named = bots.split_whitespace().filter(|word| word.len() > 3);
    has_a_word(said, &named.chain(["bot", "bots", "agent", "agents"]).collect::<Vec<_>>())
}

pub fn is_about_bots(said: &str, bots: &[String]) -> bool {
    let said = said.to_lowercase();
    names_a_bot(&said, bots)
        || has_a_word(&said, &["job", "jobs", "task", "tasks", "news", "update", "updates"])
        || ["did they", "have they", "they say", "they said"].iter().any(|phrase| said.contains(phrase))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bots_come_up_only_when_the_person_brings_them_up() {
        let bots = ["chief of staff".to_string()];
        for said in ["What are my bots doing?", "Put me through to achieve the staff.", "What did they say?"] {
            assert!(is_about_bots(said, &bots), "{said}");
        }
        for said in ["What's the capital of France?", "How are you?", "Tell me a joke.", "What do you see?"] {
            assert!(!is_about_bots(said, &bots), "{said}");
        }
    }
}
