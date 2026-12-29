pub const SOUNDS: [&str; 6] = ["pause", "laugh", "chuckle", "sigh", "tsk", "exhale"];
const STYLES: [&str; 2] = ["whisper", "emphasis"];

#[derive(Debug, PartialEq, Eq)]
pub enum Piece<'a> {
    Words(&'a str),
    Tag { name: String, value: &'a str },
    Style { name: String, closing: bool },
}

fn tag(inside: &str) -> Option<Piece<'_>> {
    let (name, value) = inside.split_once(':').unwrap_or((inside, ""));
    let name = name.trim();
    let named = !name.is_empty() && name.chars().all(|letter| letter.is_ascii_alphabetic());
    named.then(|| Piece::Tag { name: name.to_lowercase(), value: value.trim() })
}

fn style(inside: &str) -> Option<Piece<'_>> {
    let name = inside.trim_start_matches('/').trim();
    let named = !name.is_empty() && name.chars().all(|letter| letter.is_ascii_alphabetic() || letter == '-');
    named.then(|| Piece::Style { name: name.to_lowercase(), closing: inside.starts_with('/') })
}

pub fn pieces(text: &str) -> Vec<Piece<'_>> {
    let mut found = Vec::new();
    let (mut words, mut at) = (0, 0);
    while let Some(open) = text[at..].find(['[', '<']).map(|offset| at + offset) {
        let (close, read): (char, fn(&str) -> Option<Piece<'_>>) =
            if text[open..].starts_with('[') { (']', tag) } else { ('>', style) };
        let end = text[open..].find(close).map(|offset| open + offset);
        at = open + 1;
        if let Some((end, piece)) = end.and_then(|end| Some((end, read(&text[open + 1..end])?))) {
            found.extend([Piece::Words(&text[words..open]), piece]);
            (words, at) = (end + 1, end + 1);
        }
    }
    found.push(Piece::Words(&text[words..]));
    found
}

pub fn bare(word: &str) -> String {
    word.chars().filter(|letter| letter.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn tidy(text: &str) -> String {
    let mut text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    for mark in [".", ",", "!", "?"] {
        text = text.replace(&format!(" {mark}"), mark);
    }
    text
}

pub fn speakable(text: &str) -> String {
    let kept = pieces(text).into_iter().map(|piece| match piece {
        Piece::Words(words) => words.into(),
        Piece::Tag { name, .. } if SOUNDS.contains(&name.as_str()) => format!("[{name}]"),
        Piece::Style { name, closing } if STYLES.contains(&name.as_str()) => {
            format!("<{}{name}>", if closing { "/" } else { "" })
        }
        _ => String::new(),
    });
    tidy(&kept.collect::<String>())
}

pub fn plain(text: &str) -> String {
    let words = pieces(text).into_iter().filter_map(|piece| match piece {
        Piece::Words(words) => Some(words),
        _ => None,
    });
    tidy(&words.collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sounds_are_spoken_but_not_shown() {
        let raw = "[offended] [Sigh] A HomePod. <whisper>How sad.</whisper> <script>x</script> [bot: a | b]";
        assert_eq!(speakable(raw), "[sigh] A HomePod. <whisper>How sad.</whisper> x");
        assert_eq!(plain(raw), "A HomePod. How sad. x");
    }

    #[test]
    fn ordinary_brackets_survive() {
        for words in ["3 < 5 and 7 > 6", "an [unfinished thought", "list[0] é <", "a < b"] {
            assert_eq!(plain(words), words);
        }
    }

    proptest::proptest! {
        #[test]
        fn no_tag_from_an_ai_is_ever_shown(before in "[a-z <>\\[\\]é]{0,20}", name in "[a-z]{1,9}", value in "[a-z |:]{0,20}") {
            let shown = plain(&format!("{before} [{name}: {value}]"));
            assert!(!shown.contains(&format!("[{name}:")), "{shown}");
            assert_eq!(plain(&shown.replace(['[', ']', '<', '>'], "")), tidy(&shown.replace(['[', ']', '<', '>'], "")));
        }

        #[test]
        fn any_words_at_all_can_be_read(raw in ".{0,200}") {
            let _ = (plain(&raw), speakable(&raw));
        }
    }
}
