use crate::store;
use anyhow::Result;
use jiff::ZonedDateTime;
use std::collections::BTreeMap;
use std::path::PathBuf;

const HOURS: std::ops::Range<i8> = 5..12;
const SOMEONE: &str = "";

pub struct Mornings {
    path: PathBuf,
    greeted: BTreeMap<String, String>,
}

impl Mornings {
    pub fn open(path: PathBuf) -> Result<Self> {
        Ok(Self { greeted: store::load(&path)?, path })
    }

    pub fn is_due(&self, name: Option<&str>, now: &ZonedDateTime) -> bool {
        let today = now.date().to_string();
        let mut days = self.greeted.iter().filter(|(who, _)| name.is_none_or(|name| *who == name));
        HOURS.contains(&now.hour()) && !days.any(|(_, day)| *day == today)
    }

    pub fn greet(&mut self, name: Option<&str>, now: &ZonedDateTime) -> Result<bool> {
        let due = self.is_due(name, now);
        if due {
            let (who, today) = (name.unwrap_or(SOMEONE).to_owned(), now.date().to_string());
            store::update(&self.path, &mut self.greeted, |greeted| {
                greeted.retain(|_, day| *day == today);
                greeted.insert(who, today.clone());
            })?;
        }
        Ok(due)
    }

    pub fn forget(&mut self, name: &str) -> Result<()> {
        let all = name.trim().eq_ignore_ascii_case("all");
        store::update(&self.path, &mut self.greeted, |greeted| {
            greeted.retain(|who, _| !all && !who.eq_ignore_ascii_case(name.trim()));
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_gets_one_good_morning_a_day_and_none_at_night() {
        let folder = tempfile::tempdir().unwrap();
        let open = || Mornings::open(folder.path().join("mornings.json")).unwrap();
        let at = |day: i8, hour: i8| jiff::civil::date(2026, 3, day).at(hour, 0, 0, 0).in_tz("UTC").unwrap();
        let greet = |name: Option<&str>, day, hour| open().greet(name, &at(day, hour)).unwrap();
        assert!(!greet(Some("Sam"), 1, 4) && !greet(Some("Sam"), 1, 12));
        assert!(greet(Some("Sam"), 1, 8) && !greet(Some("Sam"), 1, 9));
        assert!(greet(Some("Alex"), 1, 9) && !greet(None, 1, 10));
        assert!(greet(None, 2, 8) && greet(Some("Sam"), 2, 8));
        open().forget("sam").unwrap();
        assert!(open().is_due(Some("Sam"), &at(2, 9)) && !open().is_due(None, &at(2, 9)));
    }
}
