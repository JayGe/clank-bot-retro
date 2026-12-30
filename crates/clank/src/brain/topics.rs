use crate::state::Trick;

const POLITE: [&str; 14] =
    ["please", "hey", "ok", "okay", "clank", "can", "could", "would", "will", "you", "and", "then", "now", "just"];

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

pub fn agrees_outright(said: &str) -> bool {
    let yes = ["yes", "yeah", "yep", "yup", "go ahead", "do it", "send it"];
    let polite = ["please", "thats right", "that is right", "okay", "ok", "sure", "now", "and", "thanks", "thank you"];
    let kept = simple(said);
    let words: Vec<_> = kept.split_whitespace().collect();
    let (mut rest, mut agreed) = (words.join(" "), false);
    while !rest.is_empty() {
        let after = |phrase: &&str| {
            let after = rest.strip_prefix(*phrase)?;
            (after.is_empty() || after.starts_with(' ')).then(|| after.trim_start().to_owned())
        };
        let agreeing = yes.iter().find_map(after);
        agreed |= agreeing.is_some();
        let Some(after) = agreeing.or_else(|| polite.iter().find_map(after)) else { return false };
        rest = after;
    }
    agreed && !said.contains('?')
}

pub fn brings_up_a_feature(said: &str, in_a_skill: bool) -> bool {
    let is_bug = has_a_word(said, &["bug", "bugs"]) && !has_a_word(said, &["stuck"]) && !in_a_skill;
    is_bug || has_a_word(said, &["feature", "features", "coder"])
}

pub fn stops_the_coder(said: &str) -> bool {
    let kept = simple(said);
    let order: Vec<_> = kept.split_whitespace().skip_while(|word| POLITE.contains(word)).collect();
    let short = ["it", "that", "this", "now", "please", "working", "the", "job"];
    match order.as_slice() {
        ["tell" | "ask", "the", "coder", "to", "stop" | "cancel", rest @ ..] => {
            rest.iter().all(|word| short.contains(word))
        }
        ["stop" | "cancel", rest @ ..] => rest.iter().any(|word| ["coder", "coders", "feature"].contains(word)),
        _ => false,
    }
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

pub fn asks_for_a_tour(said: &str) -> bool {
    let kept = simple(said);
    let words = kept.split_whitespace().filter(|word| !["please", "clank", "hey", "can", "you"].contains(word));
    let words = words.collect::<Vec<_>>().join(" ");
    ["show me around", "give me a tour", "lets start over", "get to know me"].contains(&words.as_str())
}

pub fn trick_in(said: &str) -> Option<Trick> {
    let leads = [
        "lets ",
        "do you want to ",
        "do ",
        "have ",
        "show me ",
        "a ",
        "another ",
        "how about ",
        "i want to ",
        "i wanna ",
        "i challenge you to ",
    ];
    let ends = [" clank", " please", " for me", " with me"];
    let sentences = said.split(['.', '!', '?']).map(simple);
    let mut sentences = sentences.filter(|one| one.split_whitespace().any(|word| !POLITE.contains(&word)));
    let first = sentences.next()?.replace("you are", "youre");
    if !sentences.all(|one| ["should", "shall"].contains(&one.split_whitespace().next().unwrap_or_default())) {
        return None;
    }
    let asked = first.split_whitespace().skip_while(|word| POLITE.contains(word)).collect::<Vec<_>>().join(" ");
    let mut asked = ends.iter().fold(asked.as_str(), |left, end| left.strip_suffix(end).unwrap_or(left));
    while let Some(rest) = leads.iter().find_map(|lead| asked.strip_prefix(lead)) {
        asked = rest;
    }
    Some(match asked {
        "flip a coin" | "flip the coin" | "flip another coin" | "flip it again" | "flip the coin again" => Trick::Toss,
        "toss a coin" | "toss the coin" | "throw a coin" | "coin flip" | "coin toss" | "heads or tails" => Trick::Toss,
        "kaomoji" | "kaomojis" | "emoticons" | "text faces" | "your faces" | "some faces" => Trick::Faces,
        "make faces" | "make some faces" | "make a face" => Trick::Faces,
        "staring contest" => Trick::Staring,
        "what do you do when youre bored" | "what you do when youre bored" => Trick::Game,
        "play pong" | "play a game of pong" | "game of pong" => Trick::Pong,
        "hit the corner" | "play the corner game" | "corner game" => Trick::Corner,
        _ => return None,
    })
}

pub fn agrees(said: &str) -> bool {
    let yes = ["yes", "yeah", "yep", "yup", "sure", "correct", "right", "okay", "ok", "absolutely", "please"];
    let kept = simple(said);
    let no = ["no", "not", "nope", "dont", "wrong", "never"];
    let words: Vec<_> = kept.split_whitespace().collect();
    words.iter().take(3).any(|word| yes.contains(word)) && !words.iter().any(|word| no.contains(word))
}

pub fn skips(said: &str) -> bool {
    let kept = simple(said);
    let words: Vec<_> = kept.split_whitespace().collect();
    words.contains(&"skip")
        || matches!(words.as_slice(), ["later"] | ["not", "now"] | ["no"] | ["no", "thanks"] | ["never", "mind"])
}

pub fn town_in(said: &str) -> String {
    let said = said.trim().trim_end_matches(['.', '!']).replace('’', "'");
    let leads = ["i'm in ", "i am in ", "i live in ", "we're in ", "we live in ", "it's ", "in "];
    let low = said.to_lowercase();
    let lead = leads.iter().find(|lead| low.starts_with(**lead)).map_or(0, |lead| lead.len());
    said.get(lead..).unwrap_or(&said).trim().to_owned()
}

pub fn number_in(said: &str) -> Option<u8> {
    let small = [
        "zero",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
    ];
    let tens = ["twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
    let mut total: Option<usize> = None;
    for word in said.to_lowercase().split(|letter: char| !letter.is_alphanumeric()).filter(|word| !word.is_empty()) {
        let place = |list: &[&str]| list.iter().position(|one| *one == word);
        let value = word.parse().ok().or_else(|| place(&small)).or_else(|| place(&tens).map(|at| (at + 2) * 10));
        match (value, total) {
            (Some(value), Some(so_far)) if so_far >= 20 && so_far % 10 == 0 && value < 10 => {
                return u8::try_from(so_far + value).ok();
            }
            (Some(value), None) => total = Some(value),
            (None, _) if word == "hundred" => return Some(100),
            _ => {}
        }
    }
    total.and_then(|total| u8::try_from(total).ok()).filter(|total| *total <= 100)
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
    let first = words.find(|word| !POLITE.contains(word));
    let told = ["need you to", "want you to"].iter().any(|phrase| said.contains(phrase));
    told || first.is_some_and(|word| deeds.contains(&word)) || (names_a_bot(&said, bots) && !is_question(&said))
}

pub fn asks_to_switch(said: &str) -> bool {
    let polite = [
        "hey", "clank", "please", "can", "could", "would", "will", "you", "and", "then", "now", "okay", "ok", "just",
        "go", "ahead",
    ];
    let things = ["light", "lights", "lamp", "lamps", "fan", "heater", "heating", "plug", "tv", "television", "blinds"];
    let kept = simple(said);
    let order: Vec<_> = kept.split_whitespace().skip_while(|word| polite.contains(word)).collect();
    let Some(first) = order.first() else { return false };
    let names_a_thing = order.iter().any(|word| things.contains(word));
    let short = order.len() <= 4 && things.contains(first) && order.iter().any(|word| ["on", "off"].contains(word));
    short || (names_a_thing && ["turn", "switch", "dim", "shut", "put"].contains(first))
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

fn asks_what_this_is(said: &str) -> bool {
    let kept = simple(said);
    let asks_why = kept.starts_with("why") || kept.starts_with("how");
    !asks_why && ["is this", "are these", "whats this", "whos this"].iter().any(|words| kept.contains(words))
}

pub fn is_stuck(said: &str) -> bool {
    let kept = simple(said);
    let ways =
        ["stuck", "dont know why", "do not know why", "doesnt work", "does not work", "cant decide", "cannot decide"];
    ways.iter().any(|words| kept.contains(words))
}

fn negations(said: &str) -> usize {
    let no = ["no", "not", "never", "nobody", "nothing", "none", "neither", "nor", "without", "cannot"];
    let said = said.to_lowercase().replace('’', "'");
    let words = said.split(|letter: char| !letter.is_alphanumeric() && letter != '\'');
    words.filter(|word| no.contains(word) || word.ends_with("n't")).count()
}

pub fn told_us(said: &str, fact: &str) -> bool {
    if negations(fact) < negations(said) {
        return false;
    }
    let (said, fact) = (simple(said), simple(fact));
    let heard = |word: &str| {
        let start: String = word.chars().take(4).collect();
        said.split_whitespace().any(|one| one.starts_with(&start))
    };
    fact.split_whitespace().all(|word| ["is", "a", "an", "the", "and", "has", "called"].contains(&word) || heard(word))
}

fn is_a_short_order(said: &str) -> bool {
    let orders = [
        "be quiet",
        "speak up",
        "talk softer",
        "talk a bit softer",
        "speak softer",
        "speak a bit softer",
        "go to bed",
        "power down",
        "fewer jokes",
        "less jokes",
        "more jokes",
    ];
    let said = said.to_lowercase();
    let words = said.split(|letter: char| !letter.is_alphanumeric()).filter(|word| !word.is_empty());
    let order = words.skip_while(|word| POLITE.contains(word)).collect::<Vec<_>>().join(" ");
    let is_a_timer = [" minute for ", " minutes for ", " hour for ", " hours for "].iter().any(|length| {
        order.split_once(length).is_some_and(|(number, _)| number.split(' ').all(|word| number_in(word).is_some()))
    });
    is_a_timer || orders.iter().any(|one| order.starts_with(one))
}

pub fn asks_to_act(said: &str) -> bool {
    let deeds = [
        "timer",
        "alarm",
        "remind",
        "reminder",
        "cancel",
        "wake",
        "volume",
        "louder",
        "quieter",
        "humor",
        "funny",
        "funnier",
        "honesty",
        "honest",
        "forget",
        "photo",
        "picture",
        "see",
        "seeing",
        "desk",
        "holding",
        "wearing",
        "sleep",
        "goodnight",
        "weather",
        "rain",
        "switch",
        "call",
        "chatgpt",
        "claude",
        "grok",
    ];
    let kept = simple(said);
    has_a_word(said, &deeds)
        || asks_to_watch(said)
        || asks_to_remember(said)
        || asks_what_this_is(said)
        || is_a_short_order(said)
        || ["good night", "tell me when", "let me know when", "an eye on", "i live in", "shut yourself"]
            .iter()
            .any(|words| kept.contains(words))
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
    fn a_trick_is_asked_for_in_plain_words_and_never_by_accident() {
        let asked = [
            ("Flip a coin.", Trick::Toss),
            ("Hey Clank, can you flip a coin for me?", Trick::Toss),
            ("Let's flip a coin, please.", Trick::Toss),
            ("Flip a coin. Should I have pizza?", Trick::Toss),
            ("Heads or tails?", Trick::Toss),
            ("Do a coin toss.", Trick::Toss),
            ("Flip it again.", Trick::Toss),
            ("Staring contest!", Trick::Staring),
            ("I challenge you to a staring contest.", Trick::Staring),
            ("Let’s have a staring contest.", Trick::Staring),
            ("Do a kaomoji for me, please.", Trick::Faces),
            ("Show me your faces.", Trick::Faces),
            ("Make a face.", Trick::Faces),
            ("What do you do when you're bored?", Trick::Game),
            ("Show me what you do when you’re bored.", Trick::Game),
            ("What do you do when you are bored?", Trick::Game),
            ("Hey, Clank! Flip a coin. Please.", Trick::Toss),
            ("Flip another coin.", Trick::Toss),
            ("How about a coin flip?", Trick::Toss),
            ("I want to have a staring contest.", Trick::Staring),
            ("Do your faces.", Trick::Faces),
            ("Play Pong.", Trick::Pong),
            ("Can you play Pong for me?", Trick::Pong),
            ("Let's play a game of Pong.", Trick::Pong),
            ("Hit the corner!", Trick::Corner),
            ("Play the corner game, please.", Trick::Corner),
        ];
        let missed: Vec<_> = asked.iter().filter(|(said, trick)| trick_in(said) != Some(*trick)).collect();
        let others = [
            "Don't flip a coin.",
            "Why do people flip a coin before a match?",
            "I lost a staring contest yesterday.",
            "Have you ever won a staring contest?",
            "I have a staring contest tomorrow.",
            "How many faces do you know?",
            "Forget all faces.",
            "What do you do?",
            "",
            "Flip a coin and set a timer for ten minutes.",
            "Flip a coin. Can you set a timer for ten minutes?",
            "Flip a coin. Then tell me a joke.",
            "Can you flip a coin and tell me a joke?",
            "How do you flip a coin?",
            "How do you flip a coin in Python?",
            "How do I toss a coin fairly?",
            "I flip a coin when I can't decide.",
            "I toss a coin.",
            "Do you flip a coin to decide things?",
            "Do you flip a coin?",
            "I want to throw a coin in the fountain today.",
            "Heads or tails, why is it called that?",
            "Flip the coin over, what is on the back?",
            "Coin toss odds, are they really fifty fifty?",
            "Flip a coin three times.",
            "Faces.",
            "I make faces.",
            "Do you have faces?",
            "I have a staring contest.",
            "How do you play Pong?",
            "Who made Pong?",
            "I play Pong.",
            "What is in the corner?",
        ];
        let taken: Vec<_> = others.iter().filter(|said| trick_in(said).is_some()).collect();
        assert!(missed.is_empty() && taken.is_empty(), "missed: {missed:#?}, taken: {taken:#?}");
    }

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
