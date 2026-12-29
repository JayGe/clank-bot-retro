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

pub fn asks_to_be_told(said: &str) -> bool {
    has_a_word(said, &["when", "if", "once", "until", "watch", "watching", "lookout", "eye", "stop", "cancel"])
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
