#[cfg(target_os = "linux")]
pub mod bluetooth;

use crate::state::{Card, Sender};
use std::collections::{BTreeMap, VecDeque};

const ADDED: u8 = 0;
const REMOVED: u8 = 2;
const WAS_THERE_ALREADY: u8 = 0b100;
const DETAILS: u8 = 0;
const APP: u8 = 1;
const APP_ID: u8 = 0;
const APP_NAME: u8 = 0;
const TITLE: u8 = 1;
const MESSAGE: u8 = 3;
const LONGEST_TITLE: u16 = 80;
const LONGEST_MESSAGE: u16 = 400;
const LONGEST_ANSWER: usize = 4096;
const MOST_WAITING: usize = 20;
const MOST_NAMES: usize = 200;

enum Asked {
    Details(u32),
    Name { app: String, words: String },
}

#[derive(Default)]
pub struct Inbox {
    waiting: VecDeque<u32>,
    asked: Option<Asked>,
    next: Option<Asked>,
    answer: Vec<u8>,
    names: BTreeMap<String, String>,
    current: u32,
    gone: bool,
}

fn attributes(mut bytes: &[u8], wanted: &[u8]) -> Option<Vec<String>> {
    let mut found = vec![String::new(); wanted.len()];
    for _ in wanted {
        let ([id, low, high], rest) = bytes.split_first_chunk::<3>()?;
        let (value, rest) = rest.split_at_checked(u16::from_le_bytes([*low, *high]).into())?;
        if let Some(place) = wanted.iter().position(|known| known == id) {
            found[place] = String::from_utf8_lossy(value).trim().into();
        }
        bytes = rest;
    }
    Some(found)
}

fn card(app: &str, words: String) -> Card {
    Card { title: app.into(), text: words, from: Sender::App }
}

impl Inbox {
    pub fn news(&mut self, packet: &[u8]) {
        let [event, flags, _category, _count, id @ ..] = packet else { return };
        let Ok(id) = <[u8; 4]>::try_from(id).map(u32::from_le_bytes) else { return };
        match *event {
            ADDED if flags & WAS_THERE_ALREADY == 0 && self.waiting.len() < MOST_WAITING => self.waiting.push_back(id),
            REMOVED => {
                self.waiting.retain(|waiting| *waiting != id);
                self.gone |= id == self.current;
            }
            _ => {}
        }
    }

    pub fn request(&mut self) -> Option<Vec<u8>> {
        if self.asked.is_some() {
            return None;
        }
        let asked = self.next.take().or_else(|| self.waiting.pop_front().map(Asked::Details))?;
        let mut request = Vec::new();
        match &asked {
            Asked::Details(id) => {
                (self.current, self.gone) = (*id, false);
                request.push(DETAILS);
                request.extend(id.to_le_bytes());
                request.push(APP_ID);
                for (attribute, longest) in [(TITLE, LONGEST_TITLE), (MESSAGE, LONGEST_MESSAGE)] {
                    request.push(attribute);
                    request.extend(longest.to_le_bytes());
                }
            }
            Asked::Name { app, .. } => {
                request.push(APP);
                request.extend(app.as_bytes());
                request.extend([0, APP_NAME]);
            }
        }
        self.answer.clear();
        self.asked = Some(asked);
        Some(request)
    }

    pub fn is_waiting(&self) -> bool {
        self.asked.is_some()
    }

    pub fn piece(&mut self, piece: &[u8]) -> Option<Card> {
        let start = match self.asked.as_ref()? {
            Asked::Details(id) => [&[DETAILS][..], &id.to_le_bytes()].concat(),
            Asked::Name { app, .. } => [&[APP][..], app.as_bytes(), &[0]].concat(),
        };
        self.answer.extend(piece);
        let checked = self.answer.len().min(start.len());
        if self.answer[..checked] != start[..checked] {
            self.answer.clear();
            return None;
        }
        if self.answer.len() > LONGEST_ANSWER {
            return self.give_up();
        }
        let rest = self.answer.get(start.len()..)?;
        match self.asked.take()? {
            Asked::Details(id) => {
                let Some(found) = attributes(rest, &[APP_ID, TITLE, MESSAGE]) else {
                    self.asked = Some(Asked::Details(id));
                    return None;
                };
                self.details(found)
            }
            Asked::Name { app, words } => {
                let Some(name) = attributes(rest, &[APP_NAME]).map(|found| found.concat()) else {
                    self.asked = Some(Asked::Name { app, words });
                    return None;
                };
                let name = if name.is_empty() { "Phone".into() } else { name };
                if self.names.len() < MOST_NAMES {
                    self.names.insert(app, name.clone());
                }
                (!self.gone).then(|| card(&name, words))
            }
        }
    }

    fn details(&mut self, found: Vec<String>) -> Option<Card> {
        let [app, title, message] = <[String; 3]>::try_from(found).ok()?;
        let words =
            if title.is_empty() || message.is_empty() { title + &message } else { format!("{title}: {message}") };
        if words.is_empty() || self.gone {
            return None;
        }
        if let Some(name) = self.names.get(&app) {
            return Some(card(name, words));
        }
        if app.is_empty() || app.contains('\0') {
            return Some(card("Phone", words));
        }
        self.next = Some(Asked::Name { app, words });
        None
    }

    pub fn give_up(&mut self) -> Option<Card> {
        self.answer.clear();
        match self.asked.take()? {
            Asked::Details(_) => None,
            Asked::Name { words, .. } => (!self.gone).then(|| card("Phone", words)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn news(event: u8, flags: u8, id: u32) -> Vec<u8> {
        [&[event, flags, 4, 1][..], &id.to_le_bytes()].concat()
    }

    fn attribute(id: u8, value: &str) -> Vec<u8> {
        [&[id][..], &u16::try_from(value.len()).unwrap().to_le_bytes(), value.as_bytes()].concat()
    }

    fn details(id: u32, app: &str, title: &str, message: &str) -> Vec<u8> {
        let parts = [attribute(APP_ID, app), attribute(TITLE, title), attribute(MESSAGE, message)].concat();
        [&[DETAILS][..], &id.to_le_bytes(), &parts].concat()
    }

    fn name(app: &str, name: &str) -> Vec<u8> {
        [&[APP][..], app.as_bytes(), &[0], &attribute(APP_NAME, name)].concat()
    }

    fn feed(inbox: &mut Inbox, answer: &[u8], size: usize) -> Option<Card> {
        let cards: Vec<_> = answer.chunks(size).filter_map(|piece| inbox.piece(piece)).collect();
        assert!(cards.len() < 2);
        cards.into_iter().next()
    }

    #[test]
    fn a_message_arrives_in_pieces_and_shows_the_name_of_its_app() {
        for size in [1, 20, 500] {
            let mut inbox = Inbox::default();
            inbox.news(&news(ADDED, 0, 7));
            assert_eq!(inbox.request().unwrap(), [0, 7, 0, 0, 0, 0, 1, 80, 0, 3, 144, 1]);
            assert_eq!(feed(&mut inbox, &details(7, "com.apple.MobileSMS", "Sam", "running late ☕"), size), None);
            assert_eq!(inbox.request().unwrap(), b"\x01com.apple.MobileSMS\0\0");
            let shown = feed(&mut inbox, &name("com.apple.MobileSMS", "Messages"), size).unwrap();
            assert_eq!(shown, card("Messages", "Sam: running late ☕".into()));
            inbox.news(&news(ADDED, 0, 8));
            inbox.request().unwrap();
            let again = feed(&mut inbox, &details(8, "com.apple.MobileSMS", "Sam", "here"), size).unwrap();
            assert_eq!(again, card("Messages", "Sam: here".into()));
            assert!(inbox.request().is_none());
        }
    }

    #[test]
    fn only_new_messages_that_are_still_there_are_fetched() {
        let mut inbox = Inbox::default();
        inbox.news(&news(ADDED, WAS_THERE_ALREADY, 1));
        inbox.news(&news(1, 0, 2));
        inbox.news(&news(ADDED, 0, 3));
        inbox.news(&news(REMOVED, 0, 3));
        inbox.news(&[ADDED, 0, 4]);
        assert!(inbox.request().is_none());
        (0..500).for_each(|id| inbox.news(&news(ADDED, 0, id)));
        assert_eq!(std::iter::from_fn(|| inbox.request().inspect(|_| drop(inbox.give_up()))).count(), MOST_WAITING);
    }

    #[test]
    fn a_phone_that_stops_answering_does_not_stop_the_next_message() {
        let mut inbox = Inbox::default();
        inbox.news(&news(ADDED, 0, 1));
        inbox.news(&news(ADDED, 0, 2));
        inbox.request().unwrap();
        assert!(inbox.is_waiting() && inbox.request().is_none() && inbox.give_up().is_none());
        inbox.request().unwrap();
        assert_eq!(inbox.piece(&details(2, "x", "Sam", "")), None);
        inbox.request().unwrap();
        assert_eq!(inbox.give_up().unwrap(), card("Phone", "Sam".into()));
    }

    #[test]
    fn one_late_answer_does_not_lose_the_next_messages() {
        let mut inbox = Inbox::default();
        (1..=5).for_each(|id| inbox.news(&news(ADDED, 0, id)));
        inbox.names.insert("x".into(), "Messages".into());
        inbox.request().unwrap();
        inbox.give_up();
        let mut shown = Vec::new();
        for id in 1..=5 {
            inbox.request();
            shown.extend(feed(&mut inbox, &details(id, "x", "Sam", "a longer message than fits in one piece"), 20));
        }
        assert_eq!(shown.len(), 4);
    }

    #[test]
    fn a_message_already_read_on_the_phone_is_not_shown() {
        let mut inbox = Inbox::default();
        inbox.news(&news(ADDED, 0, 1));
        inbox.request().unwrap();
        inbox.piece(&details(1, "x", "Sam", "hi"));
        inbox.request().unwrap();
        inbox.news(&news(REMOVED, 0, 1));
        assert_eq!(inbox.piece(&name("x", "Messages")), None);
    }

    #[test]
    fn data_nobody_asked_for_is_not_collected() {
        let mut inbox = Inbox::default();
        (0..100).for_each(|_| drop(inbox.piece(&[1; 500])));
        assert!(inbox.answer.is_empty());
    }

    proptest::proptest! {
        #[test]
        fn rubbish_from_a_phone_never_crashes_him(
            pieces in proptest::collection::vec(proptest::collection::vec(proptest::prelude::any::<u8>(), 0..40), 0..40),
            honest in proptest::prelude::any::<bool>(),
        ) {
            let mut inbox = Inbox::default();
            for piece in pieces {
                inbox.news(&news(ADDED, 0, 1));
                inbox.request();
                if honest {
                    inbox.piece(&[DETAILS, 1, 0, 0, 0]);
                }
                inbox.piece(&piece);
                inbox.news(&piece);
                assert!(inbox.answer.len() <= LONGEST_ANSWER);
            }
        }
    }
}
