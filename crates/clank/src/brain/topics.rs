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

pub fn asks_to_watch(said: &str) -> bool {
    let said = said.to_lowercase();
    let mut words = said.split(|letter: char| !letter.is_alphanumeric());
    words.any(|word| ["watch", "watching", "notice", "noticing", "eyes", "camera", "look", "looking"].contains(&word))
}

pub fn is_about_bots(said: &str, bots: &[String]) -> bool {
    let (said, bots) = (said.to_lowercase(), bots.join(" ").to_lowercase());
    let named: Vec<_> = bots.split_whitespace().filter(|word| word.len() > 3).collect();
    let usual = ["bot", "bots", "job", "jobs", "task", "tasks", "agent", "agents", "news", "update", "updates"];
    let mut words = said.split(|letter: char| !letter.is_alphanumeric());
    words.any(|word| usual.contains(&word) || named.contains(&word))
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
