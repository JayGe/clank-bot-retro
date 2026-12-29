use crate::sight::things::NAMES;
use crate::{Plain, store};
use anyhow::Result;
use image::{RgbImage, imageops};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const MOST: usize = 20;
const QUIET_FOR: Duration = Duration::from_secs(60);
const LOOKS: usize = 2;
const BAD_LOOKS: usize = 5;
const CHANGED: f32 = 0.006;
const SMALL: (u32, u32) = (64, 36);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trigger {
    Arrives(Option<String>),
    Leaves,
    Appears(String),
    Disappears(String),
    Stops,
    Moves,
    Fails,
}

impl Trigger {
    pub fn read(words: &str) -> Result<Self> {
        let words = words.trim().to_lowercase();
        let (kind, what) = words.split_once(' ').unwrap_or((&words, ""));
        let what = what.trim();
        let known = || {
            let name = NAMES.iter().find(|name| name.eq_ignore_ascii_case(what));
            name.map(|name| (*name).to_owned())
                .ok_or_else(|| Plain::error(format!("I can't recognize a {what} by myself, so I can't watch for it.")))
        };
        Ok(match kind {
            "arrives" => Self::Arrives((!what.is_empty() && what != "someone").then(|| what.to_owned())),
            "leaves" => Self::Leaves,
            "appears" => Self::Appears(known()?),
            "disappears" => Self::Disappears(known()?),
            "stops" => Self::Stops,
            "moves" => Self::Moves,
            "fails" => Self::Fails,
            _ => return Err(Plain::error("I didn't get what to watch for.")),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Lookout {
    trigger: Trigger,
    words: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum News {
    Arrived(Option<String>),
    Left,
    Things(Vec<&'static str>),
    Stopped,
    Moved,
    Print { failed: bool },
}

pub struct Lookouts {
    path: PathBuf,
    waiting: Vec<Lookout>,
    looks: Vec<(Trigger, bool, usize)>,
    bad: usize,
}

impl Lookouts {
    pub fn open(path: PathBuf) -> Result<Self> {
        Ok(Self { waiting: store::load(&path)?, path, looks: Vec::new(), bad: 0 })
    }

    pub fn add(&mut self, trigger: &str, words: &str) -> Result<()> {
        let lookout = Lookout { trigger: Trigger::read(trigger)?, words: words.trim().chars().take(120).collect() };
        self.looks.retain(|(trigger, _, _)| *trigger != lookout.trigger);
        self.bad = 0;
        let kept = store::update(&self.path, &mut self.waiting, |waiting| {
            let room = waiting.len() < MOST;
            if room {
                waiting.push(lookout);
            }
            room
        })?;
        if kept { Ok(()) } else { Err(Plain::error("I'm watching for too many things already.")) }
    }

    pub fn cancel(&mut self) -> Result<()> {
        self.looks.clear();
        store::update(&self.path, &mut self.waiting, Vec::clear)
    }

    pub fn holds_still(&self) -> bool {
        self.waiting.iter().any(|one| matches!(one.trigger, Trigger::Stops | Trigger::Moves | Trigger::Fails))
    }

    pub fn watches_a_print(&self) -> bool {
        self.waiting.iter().any(|one| one.trigger == Trigger::Fails)
    }

    pub fn report(&self) -> String {
        self.waiting.iter().map(|one| format!("\n- {:?}: \"{}\"", one.trigger, one.words)).collect()
    }

    pub fn hear(&mut self, news: &News) -> Result<Vec<String>> {
        let (looks, bad) = (&mut self.looks, &mut self.bad);
        let met = |trigger: &Trigger| match (trigger, news) {
            (Trigger::Arrives(None), News::Arrived(_))
            | (Trigger::Leaves, News::Left)
            | (Trigger::Stops, News::Stopped)
            | (Trigger::Moves, News::Moved) => true,
            (Trigger::Fails, News::Print { failed }) => {
                *bad = if *failed { *bad + 1 } else { bad.saturating_sub(1) };
                *bad >= BAD_LOOKS
            }
            (Trigger::Arrives(Some(wanted)), News::Arrived(Some(name))) => *wanted == name.to_lowercase(),
            (Trigger::Appears(wanted) | Trigger::Disappears(wanted), News::Things(names)) => {
                let there = names.contains(&wanted.as_str());
                let wanted = there == matches!(trigger, Trigger::Appears(_));
                if !looks.iter().any(|(known, _, _)| known == trigger) {
                    looks.push((trigger.clone(), false, 0));
                }
                let Some((_, ready, count)) = looks.iter_mut().find(|(known, _, _)| known == trigger) else {
                    return false;
                };
                *count = if wanted == *ready { *count + 1 } else { 0 };
                let sure = *count >= LOOKS;
                if sure && !*ready {
                    (*ready, *count) = (true, 0);
                    return false;
                }
                sure
            }
            _ => false,
        };
        let done: Vec<bool> = self.waiting.iter().map(|one| &one.trigger).map(met).collect();
        if !done.contains(&true) {
            return Ok(Vec::new());
        }
        let ended: Vec<Lookout> =
            self.waiting.iter().zip(&done).filter(|(_, done)| **done).map(|(one, _)| one.clone()).collect();
        let finished = ended.iter().any(|one| one.trigger == Trigger::Stops);
        store::update(&self.path, &mut self.waiting, |waiting| {
            waiting.retain(|one| !ended.contains(one) && !(finished && one.trigger == Trigger::Fails));
        })?;
        self.looks.retain(|(trigger, _, _)| !ended.iter().any(|one| one.trigger == *trigger));
        Ok(ended.into_iter().map(|one| one.words).collect())
    }
}

#[derive(Default)]
pub struct Motion {
    last: Option<Vec<u8>>,
    facing: f32,
    moved: Option<Instant>,
}

impl Motion {
    pub fn look(&mut self, picture: &RgbImage, facing: f32, now: Instant) -> Option<News> {
        let small = imageops::thumbnail(picture, SMALL.0, SMALL.1);
        let light: Vec<u8> = imageops::grayscale(&small).into_raw();
        let turned = (facing - std::mem::replace(&mut self.facing, facing)).abs() > 0.2;
        let last = self.last.replace(light.clone()).filter(|last| !turned && last.len() == light.len())?;
        let brighter: i64 = light.iter().zip(&last).map(|(a, b)| i64::from(*a) - i64::from(*b)).sum();
        let drift = brighter / light.len() as i64;
        let different = light.iter().zip(&last).filter(|(a, b)| (i64::from(**a) - i64::from(**b) - drift).abs() > 18);
        if different.count() as f32 / light.len() as f32 > CHANGED {
            let began = self.moved.replace(now).is_none();
            return began.then_some(News::Moved);
        }
        let quiet = self.moved.is_some_and(|moved| now.duration_since(moved) >= QUIET_FOR);
        quiet.then(|| self.moved = None).map(|()| News::Stopped)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    fn lookouts(folder: &tempfile::TempDir) -> Lookouts {
        Lookouts::open(folder.path().join("lookouts.json")).unwrap()
    }

    #[test]
    fn he_tells_once_and_remembers_the_rest_after_a_restart() {
        let folder = tempfile::tempdir().unwrap();
        let mut all = lookouts(&folder);
        all.add("arrives Sam", "Sam is here").unwrap();
        all.add("arrives", "Someone is here").unwrap();
        assert_eq!(all.hear(&News::Arrived(None)).unwrap(), ["Someone is here"]);
        let mut again = lookouts(&folder);
        assert_eq!(again.hear(&News::Arrived(Some("Alex".into()))).unwrap(), [""; 0]);
        assert_eq!(again.hear(&News::Arrived(Some("Sam".into()))).unwrap(), ["Sam is here"]);
        assert_eq!(again.hear(&News::Arrived(Some("Sam".into()))).unwrap(), [""; 0]);
    }

    #[test]
    fn a_thing_must_change_and_one_missed_look_is_not_a_change() {
        let folder = tempfile::tempdir().unwrap();
        let mut all = lookouts(&folder);
        all.add("disappears cup", "The cup is gone").unwrap();
        let mut hear = |names: &[&'static str]| all.hear(&News::Things(names.to_vec())).unwrap().len();
        assert_eq!([hear(&[]), hear(&[]), hear(&[])], [0; 3], "it was never there");
        assert_eq!([hear(&["cup"]), hear(&["cup"]), hear(&["cup"]), hear(&[]), hear(&["cup"])], [0; 5]);
        assert_eq!([hear(&[]), hear(&[])], [0, 1]);
    }

    #[test]
    fn a_print_has_failed_only_after_many_bad_looks_and_is_let_go_when_it_is_done() {
        let folder = tempfile::tempdir().unwrap();
        let mut all = lookouts(&folder);
        let look = |all: &mut Lookouts, failed| all.hear(&News::Print { failed }).unwrap().len();
        all.add("fails", "Spaghetti!").unwrap();
        for failed in [true, true, true, true, false, false, true, true] {
            assert_eq!(look(&mut all, failed), 0);
        }
        assert_eq!((look(&mut all, true), all.watches_a_print()), (1, false));
        all.add("fails", "Spaghetti!").unwrap();
        all.add("stops", "It's done.").unwrap();
        assert_eq!((0..4).map(|_| look(&mut all, true)).sum::<usize>(), 0, "he kept the old bad looks");
        assert_eq!(all.hear(&News::Stopped).unwrap(), ["It's done."]);
        assert!(!all.watches_a_print());
    }

    #[test]
    fn he_admits_what_he_cannot_recognize() {
        for words in ["appears unicorn", "disappears keys", "explodes", ""] {
            assert!(Trigger::read(words).is_err(), "{words}");
        }
        assert_eq!(Trigger::read("Appears tv").unwrap(), Trigger::Appears("TV".into()));
    }

    #[test]
    fn stillness_counts_only_after_movement_and_not_while_his_head_turns() {
        let (mut motion, start) = (Motion::default(), Instant::now());
        let picture = |x: i64| {
            let mut picture = RgbImage::from_pixel(640, 360, Rgb([90; 3]));
            imageops::replace(&mut picture, &RgbImage::from_pixel(80, 80, Rgb([220; 3])), x, 100);
            picture
        };
        let mut look =
            |second: u64, x: i64, facing: f32| motion.look(&picture(x), facing, start + Duration::from_secs(second));
        assert_eq!((look(0, 0, 0.0), look(100, 0, 0.0), look(101, 300, 20.0)), (None, None, None));
        assert_eq!((look(102, 0, 20.0), look(103, 200, 20.0)), (Some(News::Moved), None));
        assert_eq!((look(140, 200, 20.0), look(164, 200, 20.0)), (None, Some(News::Stopped)));
        assert_eq!(look(300, 200, 20.0), None);
    }
}
