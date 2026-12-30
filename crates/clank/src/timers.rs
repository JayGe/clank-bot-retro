use crate::{Plain, store};
use anyhow::Result;
use jiff::civil::{DateTime, Time};
use jiff::{Span, ToSpan, ZonedDateTime};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const MOST: usize = 50;
const LATE_SECONDS: i64 = 600;
const LOOK_EVERY: Duration = Duration::from_secs(1);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Timer {
    at: i64,
    label: String,
}

pub struct Timers {
    path: PathBuf,
    waiting: Vec<Timer>,
    looked: Option<Instant>,
}

fn moment(words: &str, now: &ZonedDateTime) -> Option<ZonedDateTime> {
    let words = words.trim();
    let at = if let Ok(span) = words.parse::<Span>() {
        now.checked_add(span).ok()?
    } else if let Ok(day) = words.parse::<DateTime>() {
        day.to_zoned_datetime(now.time_zone().clone()).ok()?
    } else {
        let hour = words.parse::<Time>().or_else(|_| Time::strptime("%I:%M %p", words)).ok()?;
        let today = now.date().to_datetime(hour).to_zoned_datetime(now.time_zone().clone()).ok()?;
        if today > *now { today } else { today.checked_add(1.day()).ok()? }
    };
    (at > *now && at <= now.checked_add(1.year()).ok()?).then_some(at)
}

fn spoken(at: &ZonedDateTime, now: &ZonedDateTime) -> String {
    let day = if at.date() == now.date() { String::new() } else { at.strftime("%A %-d %B at ").to_string() };
    format!("{day}{}", at.strftime("%H:%M:%S"))
}

impl Timers {
    pub fn open(path: PathBuf) -> Result<Self> {
        Ok(Self { waiting: store::load(&path)?, path, looked: None })
    }

    pub fn add(&mut self, when: &str, label: &str, now: &ZonedDateTime) -> Result<()> {
        let at = moment(when, now).ok_or_else(|| Plain::error("I didn't get the time for that timer."))?;
        let timer = Timer { at: at.timestamp().as_second(), label: label.trim().into() };
        let kept = store::update(&self.path, &mut self.waiting, |waiting| {
            let room = waiting.len() < MOST;
            if room {
                waiting.push(timer);
                waiting.sort_by_key(|timer| timer.at);
            }
            room
        })?;
        if kept { Ok(()) } else { Err(Plain::error("I have too many timers already.")) }
    }

    pub fn cancel(&mut self, label: &str) -> Result<()> {
        let label = label.trim().to_lowercase();
        let exact = |timer: &Timer| {
            let named = timer.label.to_lowercase();
            label == "all" || !label.is_empty() && (named == label || named.is_empty() && label == "timer")
        };
        let similar = |timer: &Timer| {
            let named = timer.label.to_lowercase();
            let mut words = label.split_whitespace().peekable();
            words.peek().is_some() && words.all(|word| named.split_whitespace().any(|known| known == word))
        };
        let found = store::update(&self.path, &mut self.waiting, |waiting| {
            let found = waiting.iter().filter(|timer| exact(timer)).count();
            if found > 0 {
                waiting.retain(|timer| !exact(timer));
                return found.min(1);
            }
            let found = waiting.iter().filter(|timer| similar(timer)).count();
            if found == 1 {
                waiting.retain(|timer| !similar(timer));
            }
            found
        })?;
        match found {
            0 => Err(Plain::error("I couldn't find that timer.")),
            1 => Ok(()),
            _ => Err(Plain::error("More than one timer fits that. Tell me which one.")),
        }
    }

    pub fn due(&mut self, now: &ZonedDateTime) -> Result<Option<String>> {
        if self.looked.is_some_and(|at| at.elapsed() < LOOK_EVERY) {
            return Ok(None);
        }
        self.looked = Some(Instant::now());
        store::refresh(&self.path, &mut self.waiting)?;
        let second = now.timestamp().as_second();
        if self.waiting.first().is_none_or(|timer| timer.at > second) {
            return Ok(None);
        }
        let first = store::update(&self.path, &mut self.waiting, |waiting| {
            waiting.first().is_some_and(|timer| timer.at <= second).then(|| waiting.remove(0))
        })?;
        Ok(first.map(|timer| match (timer.label.as_str(), second - timer.at > LATE_SECONDS) {
            ("", false) => "Time's up.".into(),
            (label, false) => format!("Time's up: {label}."),
            ("", true) => "A timer ended while I was away.".into(),
            (label, true) => format!("I was away when this was due: {label}."),
        }))
    }

    pub fn report(&self, now: &ZonedDateTime) -> String {
        let line = |timer: &Timer| {
            let at = jiff::Timestamp::from_second(timer.at).ok()?.to_zoned_datetime(now.time_zone().clone());
            Some(format!("\n- \"{}\" at {}", timer.label, spoken(&at, now)))
        };
        self.waiting.iter().filter_map(line).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> ZonedDateTime {
        "2026-12-28T14:00:00[America/New_York]".parse().unwrap()
    }

    #[test]
    fn times_are_read_the_way_people_say_them() {
        for (words, at) in [
            ("10m", "2026-12-28T14:10:00"),
            ("1h30m", "2026-12-28T15:30:00"),
            ("90s", "2026-12-28T14:01:30"),
            ("15:30", "2026-12-28T15:30:00"),
            ("3:30 PM", "2026-12-28T15:30:00"),
            ("07:30", "2026-12-29T07:30:00"),
            ("2026-12-30 09:00", "2026-12-30T09:00:00"),
        ] {
            assert_eq!(moment(words, &now()).unwrap().datetime().to_string(), at, "{words}");
        }
        for nonsense in ["", "soon", "-5m", "2020-01-01 10:00", "25:99", "9y"] {
            assert!(moment(nonsense, &now()).is_none(), "{nonsense}");
        }
    }

    #[test]
    fn a_timer_rings_once_even_after_a_restart() {
        let folder = tempfile::tempdir().unwrap();
        let open = || Timers::open(folder.path().join("timers.json")).unwrap();
        let mut timers = open();
        timers.add("10m", "tea", &now()).unwrap();
        timers.add("5m", "eggs", &now()).unwrap();
        assert_eq!(timers.report(&now()), "\n- \"eggs\" at 14:05:00\n- \"tea\" at 14:10:00");
        assert_eq!(open().due(&now()).unwrap(), None);
        let later = |minutes: i64| now().checked_add(minutes.minutes()).unwrap();
        assert_eq!(open().due(&later(6)).unwrap().unwrap(), "Time's up: eggs.");
        assert_eq!(open().due(&later(6)).unwrap(), None);
        assert_eq!(open().due(&later(60)).unwrap().unwrap(), "I was away when this was due: tea.");
    }

    #[test]
    fn cancelling_one_timer_leaves_the_others() {
        let folder = tempfile::tempdir().unwrap();
        let mut timers = Timers::open(folder.path().join("timers.json")).unwrap();
        for label in ["steak", "tea", "team call", "green tea", "black tea"] {
            timers.add("10m", label, &now()).unwrap();
        }
        timers.cancel("tea").unwrap();
        assert!(timers.cancel("tea").is_err() && timers.cancel(" ").is_err());
        timers.add("10m", "", &now()).unwrap();
        timers.cancel("timer").unwrap();
        timers.cancel("green").unwrap();
        assert_eq!(
            timers.waiting.iter().map(|timer| timer.label.as_str()).collect::<Vec<_>>(),
            ["steak", "team call", "black tea"]
        );
    }

    #[test]
    fn a_timer_can_be_cancelled_by_name() {
        let folder = tempfile::tempdir().unwrap();
        let mut timers = Timers::open(folder.path().join("timers.json")).unwrap();
        timers.add("10m", "Green tea", &now()).unwrap();
        assert!(timers.cancel("eggs").is_err());
        timers.cancel("tea").unwrap();
        assert!(timers.report(&now()).is_empty() && timers.cancel("all").is_err());
    }
}
