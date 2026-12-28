use crate::sight::faces::direction;
use crate::sight::net::Point;
use crate::sight::things::{PERSON, Thing};
use crate::store;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

const SAVE_EVERY: i64 = 600;
const FORGETS_AFTER: i64 = 14 * 86400;
const TO_THE_SIDE: f32 = 15.0;
const UNMOVABLE: [&str; 6] = [PERSON, "chair", "couch", "bed", "table", "refrigerator"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Seen {
    at: i64,
    side: String,
    near: Option<String>,
}

pub struct Desk {
    path: PathBuf,
    seen: BTreeMap<String, Seen>,
    saved: i64,
}

fn side(angle: f32) -> &'static str {
    match angle {
        angle if angle > TO_THE_SIDE => "on your robot's left",
        angle if angle < -TO_THE_SIDE => "on your robot's right",
        _ => "right in front of your robot",
    }
}

fn ago(seconds: i64) -> String {
    match seconds {
        ..90 => "just now".into(),
        90..5400 => format!("{} minutes ago", (seconds + 30) / 60),
        5400..129_600 => format!("{} hours ago", (seconds + 1800) / 3600),
        _ => format!("{} days ago", (seconds + 43200) / 86400),
    }
}

impl Desk {
    pub fn open(path: PathBuf) -> Result<Self> {
        Ok(Self { seen: store::load(&path)?, path, saved: 0 })
    }

    pub fn look(&mut self, things: &[Thing], size: (u32, u32), facing: f32, now: i64) -> Result<()> {
        let kept: Vec<_> = things.iter().filter(|thing| !UNMOVABLE.contains(&thing.name)).collect();
        let mut news = false;
        for thing in &kept {
            let middle = thing.frame.middle();
            let distance = |other: &Thing| {
                let (x, y): Point = other.frame.middle();
                (x - middle.0).hypot(y - middle.1)
            };
            let others = kept.iter().filter(|other| other.name != thing.name);
            let near = others.min_by(|a, b| distance(a).total_cmp(&distance(b))).map(|other| other.name.to_owned());
            let fresh = Seen { at: now, side: side(facing + direction(middle, size).0).into(), near };
            let old = self.seen.insert(thing.name.into(), fresh.clone());
            news |= old.is_none_or(|old| (old.side, old.near) != (fresh.side, fresh.near));
        }
        if news && now - self.saved >= SAVE_EVERY / 10 || now - self.saved >= SAVE_EVERY && !kept.is_empty() {
            self.seen.retain(|_, seen| now - seen.at < FORGETS_AFTER);
            self.saved = now;
            store::write_private(&self.path, &serde_json::to_vec_pretty(&self.seen)?)?;
        }
        Ok(())
    }

    pub fn forget(&mut self) -> Result<()> {
        self.seen.clear();
        store::write_private(&self.path, b"{}")
    }

    pub fn report(&self, now: i64) -> String {
        let mut all: Vec<_> = self.seen.iter().collect();
        all.sort_by_key(|(_, seen)| -seen.at);
        let line = |(name, seen): (&String, &Seen)| {
            let near = seen.near.as_ref().map(|near| format!(", nearest thing: {near}")).unwrap_or_default();
            format!("\n- {name}: {}, {}{near}", ago(now - seen.at), seen.side)
        };
        all.into_iter().map(line).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sight::things::tests::thing;

    #[test]
    fn he_remembers_where_a_thing_was_after_it_is_gone_and_after_a_restart() {
        let folder = tempfile::tempdir().unwrap();
        let open = || Desk::open(folder.path().join("desk.json")).unwrap();
        let mut desk = open();
        let things = [thing("phone", 100.0), thing("cup", 180.0), thing("person", 110.0)];
        desk.look(&things, (640, 360), 0.0, 10_000).unwrap();
        desk.look(&[thing("cup", 600.0)], (640, 360), 0.0, 13_600).unwrap();
        let report = open().report(13_600);
        assert_eq!(
            report,
            "\n- cup: just now, on your robot's right\n- phone: 60 minutes ago, on your robot's left, nearest thing: cup"
        );
        desk.forget().unwrap();
        assert!(open().report(13_600).is_empty());
    }

    #[test]
    fn turning_the_head_does_not_move_the_desk() {
        let folder = tempfile::tempdir().unwrap();
        let mut desk = Desk::open(folder.path().join("desk.json")).unwrap();
        desk.look(&[thing("cup", 320.0)], (640, 360), 40.0, 1000).unwrap();
        assert!(desk.report(1000).contains("left"));
    }
}
