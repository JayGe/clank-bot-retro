use crate::character::Character;
use crate::{Plain, store};
use anyhow::Result;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

const VOLUME: &str = "volume";
const WATCHING: &str = "watching";
const CLOCK: &str = "clock";
const QUIETEST: u8 = 10;

#[derive(Clone, Default)]
pub struct Clock(Arc<AtomicBool>);

impl Clock {
    pub fn is_twelve_hour(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    pub fn style(&self) -> &'static str {
        if self.is_twelve_hour() { "%-I:%M %p" } else { "%H:%M" }
    }
}

pub struct Dials {
    pub clock: Clock,
    path: PathBuf,
    name: String,
    usual: [(&'static str, u8); 3],
    changed: BTreeMap<String, u8>,
}

fn moved(from: u8, value: &str) -> Option<u8> {
    let value = value.trim().trim_end_matches('%');
    let by = |words: &str| words.trim().parse::<u8>().ok().filter(|by| *by <= 100 && !words.contains('+'));
    match (value.strip_prefix('+'), value.strip_prefix('-')) {
        (Some(more), _) => by(more).map(|more| (from + more).min(100)),
        (_, Some(less)) => by(less).map(|less| from.saturating_sub(less)),
        _ => by(value),
    }
}

impl Dials {
    pub fn open(path: PathBuf, character: &Character) -> Result<Self> {
        let usual = [(VOLUME, 100), ("humor", character.humor), ("honesty", character.honesty)];
        let changed: BTreeMap<String, u8> = store::load(&path)?;
        let clock = Clock::default();
        clock.0.store(changed.get(CLOCK) == Some(&12), Ordering::Relaxed);
        Ok(Self { clock, changed, path, name: character.name.clone(), usual })
    }

    fn place(&self, dial: &str) -> String {
        if dial == VOLUME { dial.into() } else { format!("{} {dial}", self.name) }
    }

    fn value(&self, dial: &str, usual: u8) -> u8 {
        self.changed.get(&self.place(dial)).copied().unwrap_or(usual).min(100)
    }

    pub fn volume(&self) -> f32 {
        (f32::from(self.value(VOLUME, 100).max(QUIETEST)) / 100.0).powi(2)
    }

    pub fn watching(&self) -> bool {
        self.changed.get(WATCHING) != Some(&0)
    }

    pub fn watch(&mut self, on: bool) -> Result<()> {
        store::update(&self.path, &mut self.changed, |changed| changed.insert(WATCHING.into(), on.into())).map(drop)
    }

    fn tell_time(&mut self, hours: &str) -> Result<()> {
        let hours = match hours.trim() {
            "12" => 12,
            "24" => 24,
            _ => return Err(Plain::error("I know the 12-hour clock and the 24-hour clock.")),
        };
        store::update(&self.path, &mut self.changed, |changed| changed.insert(CLOCK.into(), hours))?;
        self.clock.0.store(hours == 12, Ordering::Relaxed);
        Ok(())
    }

    pub fn set(&mut self, dial: &str, value: &str) -> Result<()> {
        let dial = dial.trim().to_lowercase();
        if dial == CLOCK {
            return self.tell_time(value);
        }
        let known = self.usual.iter().find(|(name, _)| *name == dial);
        let value = known.and_then(|(name, usual)| moved(self.value(name, *usual), value));
        let Some(value) = value else {
            return Err(Plain::error("I can set my volume, humor and honesty, from 0 to 100."));
        };
        let place = self.place(&dial);
        store::update(&self.path, &mut self.changed, |changed| changed.insert(place, value)).map(drop)
    }

    pub fn manner(&self) -> &'static str {
        let humor =
            self.usual.iter().find(|(name, _)| *name == "humor").map_or(0, |(name, usual)| self.value(name, *usual));
        match humor {
            0 => {
                "At this humor you never joke, tease, boast or give a comeback, not even when teased: agree or answer in plain facts."
            }
            1..=30 => "At this humor a joke is rare and small.",
            31..=69 => "At this humor you joke now and then.",
            70..=89 => "At this humor most answers have a dry tease in them.",
            _ => {
                "At this humor every single answer has a whole absurd joke in it, over the top, with a punch line, after the true answer. A funny comparison is not enough."
            }
        }
    }

    pub fn report(&self) -> String {
        let shown = self.usual.iter().map(|(name, usual)| format!("{name} {}", self.value(name, *usual)));
        shown.collect::<Vec<_>>().join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn character(name: &str) -> Character {
        Character::read(&format!("name: {name}\nvoice: x\ncolor: #000000\nhumor: 60\n\nx")).unwrap()
    }

    #[test]
    fn a_dial_stays_where_it_was_put_and_belongs_to_one_character() {
        let folder = tempfile::tempdir().unwrap();
        let open = |name: &str| Dials::open(folder.path().join("dials.json"), &character(name)).unwrap();
        let mut dials = open("Clank");
        assert_eq!(dials.report(), "volume 100, humor 60, honesty 90");
        dials.set("Humor", "75%").unwrap();
        dials.set("volume", "50").unwrap();
        assert_eq!(open("Clank").report(), "volume 50, humor 75, honesty 90");
        assert_eq!(open("Juno").report(), "volume 50, humor 60, honesty 90");
    }

    #[test]
    fn more_and_less_start_from_where_the_dial_is() {
        let folder = tempfile::tempdir().unwrap();
        let mut dials = Dials::open(folder.path().join("dials.json"), &character("Clank")).unwrap();
        for (value, now) in [("+30%", 90), ("+60", 100), ("-15", 85), ("- 100", 0), ("+ 5", 5), ("60", 60)] {
            dials.set("humor", value).unwrap();
            assert!(dials.report().contains(&format!("humor {now},")), "{value}: {}", dials.report());
        }
    }

    #[test]
    fn told_to_stop_watching_he_still_does_not_after_a_restart() {
        let folder = tempfile::tempdir().unwrap();
        let open = |name: &str| Dials::open(folder.path().join("dials.json"), &character(name)).unwrap();
        assert!(open("Clank").watching());
        open("Clank").watch(false).unwrap();
        assert!(!open("Clank").watching() && !open("Juno").watching());
        open("Clank").watch(true).unwrap();
        assert!(open("Clank").watching());
    }

    #[test]
    fn he_tells_the_time_the_way_he_was_asked_to_even_after_a_restart() {
        let folder = tempfile::tempdir().unwrap();
        let open = |name: &str| Dials::open(folder.path().join("dials.json"), &character(name)).unwrap();
        let shown = |dials: &Dials| {
            [(0, 5), (13, 45)]
                .map(|(hour, minute)| jiff::civil::time(hour, minute, 0, 0).strftime(dials.clock.style()).to_string())
        };
        let mut dials = open("Clank");
        let screen = dials.clock.clone();
        assert_eq!(shown(&dials), ["00:05", "13:45"]);
        dials.set("Clock", " 12 ").unwrap();
        assert!(screen.is_twelve_hour() && dials.set("clock", "13").is_err());
        assert_eq!(shown(&open("Juno")), ["12:05 AM", "1:45 PM"]);
        dials.set("clock", "24").unwrap();
        assert_eq!(shown(&open("Clank")), ["00:05", "13:45"]);
    }

    #[test]
    fn a_wrong_dial_changes_nothing_and_he_never_goes_silent() {
        let folder = tempfile::tempdir().unwrap();
        let mut dials = Dials::open(folder.path().join("dials.json"), &character("Clank")).unwrap();
        for (dial, value) in
            [("speed", "50"), ("humor", "101"), ("humor", "lots"), ("humor", "+"), ("humor", "--5"), ("", "")]
        {
            assert!(dials.set(dial, value).is_err(), "{dial} {value}");
        }
        dials.set("volume", "0").unwrap();
        assert!(dials.volume() > 0.0 && dials.volume() < 0.05);
    }
}
