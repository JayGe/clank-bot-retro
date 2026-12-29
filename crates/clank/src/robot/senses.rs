use crate::lock;
use crate::robot::shared::{Event, Shared};
use crate::sight::desk::Desk;
use crate::sight::hands::Gesture;
use crate::sight::lookout::{Lookouts, News};
use crate::sight::mornings::Mornings;
use crate::sight::people::{Met, People};
use crate::sight::presence::{Change, Presence};
use crate::sight::things::{PERSON, Thing};
use crate::sight::watch::{Sight, Witness};
use crate::state::{Company, Mood, Phase};
use anyhow::Result;
use jiff::{Timestamp, ZonedDateTime};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const TIME_FOR_A_NAME: Duration = Duration::from_millis(2500);

struct Greeting {
    since: Instant,
    missed: bool,
}

#[derive(Default)]
struct Visitor {
    presence: Presence,
    name: Option<String>,
    announced: Option<String>,
    greeting: Option<Greeting>,
}

pub struct Senses {
    shared: Arc<Shared>,
    pub(super) people: Arc<Mutex<People>>,
    desk: Mutex<Desk>,
    lookouts: Mutex<Lookouts>,
    mornings: Mutex<Mornings>,
    clock: fn() -> ZonedDateTime,
    visitor: Mutex<Visitor>,
}

impl Senses {
    pub(super) fn new(shared: Arc<Shared>, data: &Path) -> Result<Self> {
        let senses = Self {
            people: Arc::new(Mutex::new(People::open(data.join("people.json"))?)),
            desk: Mutex::new(Desk::open(data.join("desk.json"))?),
            lookouts: Mutex::new(Lookouts::open(data.join("lookouts.json"))?),
            mornings: Mutex::new(Mornings::open(data.join("mornings.json"))?),
            clock: ZonedDateTime::now,
            visitor: Mutex::default(),
            shared,
        };
        senses.hold_still();
        Ok(senses)
    }

    fn hold_still(&self) {
        let still = lock(&self.lookouts).holds_still();
        self.shared.change(|view| view.still = still);
    }

    pub(super) fn watching(&self, on: bool) {
        if !on {
            let mut visitor = lock(&self.visitor);
            visitor.presence.paused();
            (visitor.name, visitor.greeting) = (None, None);
        }
        self.shared.change(|view| {
            view.watching = on;
            if !on {
                view.company = Company::Unknown;
            }
        });
    }

    fn hear(&self, news: &News) {
        match lock(&self.lookouts).hear(news) {
            Ok(done) if done.is_empty() => return,
            Ok(done) => done.into_iter().for_each(|words| self.shared.tell(Event::Noticed(words))),
            Err(problem) => eprintln!("lookouts: {problem:#}"),
        }
        self.hold_still();
    }

    fn greet(&self, name: Option<String>, missed: bool) {
        let morning = lock(&self.mornings).greet(name.as_deref(), &(self.clock)());
        let morning = morning.inspect_err(|problem| eprintln!("mornings: {problem:#}")).unwrap_or(false);
        if morning {
            self.shared.tell(Event::Morning(name));
        } else if missed {
            self.shared.tell(Event::Back(name));
        }
    }

    fn face(&self, place: Option<(f32, f32)>) {
        self.shared.set_person(place);
        let now = Instant::now();
        let (change, company, late) = {
            let mut visitor = lock(&self.visitor);
            let change = visitor.presence.look(place.is_some(), now);
            match change {
                Some(Change::Arrived { missed }) => visitor.greeting = Some(Greeting { since: now, missed }),
                Some(Change::Left) => (visitor.name, visitor.announced, visitor.greeting) = (None, None, None),
                _ => {}
            }
            let nobody_known = lock(&self.people).names().is_empty();
            let late = visitor
                .greeting
                .take_if(|greeting| nobody_known || now.duration_since(greeting.since) > TIME_FOR_A_NAME);
            (change, visitor.presence.company(), late)
        };
        if matches!(company, Company::Alone | Company::Bored) {
            self.shared.meet(None);
        }
        self.shared.change(|view| {
            view.company = company;
            if view.phase == Phase::Idle && view.card.is_none() {
                view.mood = match change {
                    Some(Change::Arrived { .. }) => Mood::Happy,
                    Some(Change::Left) => Mood::Neutral,
                    Some(Change::Bored) | None => view.mood,
                };
            }
        });
        if let Some(greeting) = late {
            self.greet(None, greeting.missed);
        }
        match change {
            Some(Change::Arrived { .. }) => self.hear(&News::Arrived(None)),
            Some(Change::Left) => self.hear(&News::Left),
            Some(Change::Bored) | None => {}
        }
    }

    fn who(&self, name: Option<String>) {
        self.shared.meet(name.as_deref());
        let (greeting, new) = {
            let mut visitor = lock(&self.visitor);
            visitor.name.clone_from(&name);
            let new = name.is_some() && visitor.announced != name;
            if new {
                visitor.announced.clone_from(&name);
            }
            (visitor.greeting.take(), new)
        };
        if let Some(greeting) = greeting {
            self.greet(name.clone(), greeting.missed);
        }
        if new {
            self.hear(&News::Arrived(name));
        }
    }

    fn things(&self, things: &[Thing], size: (u32, u32)) {
        if things.iter().any(|thing| thing.name == PERSON) {
            lock(&self.visitor).presence.body(Instant::now());
        }
        let now = Timestamp::now().as_second();
        if let Err(problem) = lock(&self.desk).look(things, size, self.shared.facing(), now) {
            eprintln!("the desk: {problem:#}");
        }
        self.hear(&News::Things(things.iter().map(|thing| thing.name).collect()));
    }

    pub(super) fn meet(&self, name: &str) -> Result<()> {
        lock(&self.people).meet(name)
    }

    pub(super) fn forget(&self, name: &str) -> Result<()> {
        if name.trim().eq_ignore_ascii_case("desk") {
            return lock(&self.desk).forget();
        }
        lock(&self.people).forget(name)?;
        lock(&self.mornings).forget(name)?;
        self.shared.meet(None);
        let mut visitor = lock(&self.visitor);
        (visitor.name, visitor.announced) = (None, None);
        Ok(())
    }

    pub(super) fn look_out(&self, trigger: &str, words: &str) -> Result<()> {
        let done = if trigger.eq_ignore_ascii_case("off") {
            lock(&self.lookouts).cancel()
        } else {
            lock(&self.lookouts).add(trigger, words)
        };
        self.hold_still();
        done
    }

    pub(super) fn report(&self, about_the_desk: bool) -> String {
        if !self.shared.view().watching {
            return "You are not watching now.".into();
        }
        let (company, name) = {
            let visitor = lock(&self.visitor);
            (visitor.presence.company(), visitor.name.clone())
        };
        let here = match (company, name) {
            (Company::Here, Some(name)) => format!("You see {name} in front of you."),
            (Company::Here, None) => "You see someone in front of you, and don't know who it is.".into(),
            _ => "You see nobody in front of you.".to_owned(),
        };
        let people = lock(&self.people);
        let known = people.names();
        let known = if known.is_empty() { "nobody yet".into() } else { known.join(", ") };
        let waiting = lock(&self.lookouts).report();
        let waiting = if waiting.is_empty() { waiting } else { format!("\nYou are watching for:{waiting}") };
        let desk = if about_the_desk { lock(&self.desk).report(Timestamp::now().as_second()) } else { String::new() };
        let desk = if desk.is_empty() { desk } else { format!("\nThings you saw, and when you last saw them:{desk}") };
        format!("{here} Faces you know: {known}.{waiting}{desk}")
    }
}

impl Witness for Senses {
    fn saw(&self, sight: Sight) {
        match sight {
            Sight::Face(place) => self.face(place),
            Sight::Who(name) => self.who(name),
            Sight::Met(Met::Friend(name)) => {
                self.shared.tell(Event::Noticed(format!("Got it, {name}. I'll know your face now.")));
            }
            Sight::Met(Met::NoGoodLook(name)) => self
                .shared
                .tell(Event::Noticed(format!("I couldn't get a good look, {name}. Sit closer and ask me again."))),
            Sight::Hand(_) => {}
            Sight::Gesture(Gesture::Wave) => self.shared.waved(),
            Sight::Gesture(Gesture::Stop) => self.shared.hushed(),
            Sight::Gesture(Gesture::Yes) => self.shared.nodded(),
            Sight::Things(things, size) => self.things(&things, size),
            Sight::News(news) => self.hear(&news),
        }
    }

    fn talking(&self) -> bool {
        self.shared.phase() != Phase::Idle
    }

    fn facing(&self) -> f32 {
        self.shared.facing()
    }

    fn watches_a_print(&self) -> bool {
        lock(&self.lookouts).watches_a_print()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bots::tests::bots;
    use std::sync::mpsc::{Receiver, channel};

    fn senses(folder: &tempfile::TempDir) -> (Senses, Receiver<Event>) {
        let (sender, events) = channel();
        let (staff, _) = bots(folder, "https://example.test");
        let mut senses = Senses::new(Arc::new(Shared::new(Arc::new(staff), sender)), folder.path()).unwrap();
        senses.clock = || jiff::civil::date(2026, 3, 1).at(8, 0, 0, 0).in_tz("UTC").unwrap();
        senses.watching(true);
        (senses, events)
    }

    fn sit_down(senses: &Senses) {
        (0..5).for_each(|_| senses.saw(Sight::Face(Some((0.0, 0.0)))));
    }

    fn told(events: &Receiver<Event>) -> Vec<String> {
        let words = |event| if let Event::Noticed(words) = event { Some(words) } else { None };
        events.try_iter().filter_map(words).collect()
    }

    #[test]
    fn a_wave_starts_a_talk_unless_he_is_muted_or_busy() {
        let folder = tempfile::tempdir().unwrap();
        let (senses, events) = senses(&folder);
        let wave = || senses.saw(Sight::Gesture(Gesture::Wave));
        wave();
        assert!(matches!(events.try_recv(), Ok(Event::Talk)));
        senses.shared.change(|view| view.muted = true);
        wave();
        senses.shared.change(|view| (view.muted, view.phase) = (false, Phase::Speaking));
        wave();
        assert!(events.try_recv().is_err());
    }

    #[test]
    fn a_palm_hushes_him_and_a_thumb_answers_only_while_he_listens() {
        let folder = tempfile::tempdir().unwrap();
        let (senses, _events) = senses(&folder);
        let stopped = || senses.shared.stop.swap(false, std::sync::atomic::Ordering::Relaxed);
        senses.saw(Sight::Gesture(Gesture::Stop));
        senses.saw(Sight::Gesture(Gesture::Yes));
        assert!(!stopped() && !senses.shared.take_nod());
        senses.shared.change(|view| view.phase = Phase::Speaking);
        senses.saw(Sight::Gesture(Gesture::Yes));
        assert!(!stopped() && !senses.shared.take_nod());
        senses.saw(Sight::Gesture(Gesture::Stop));
        assert!(stopped());
        senses.shared.change(|view| view.phase = Phase::Listening);
        senses.saw(Sight::Gesture(Gesture::Yes));
        assert!(stopped() && senses.shared.take_nod());
    }

    #[test]
    fn he_says_good_morning_by_name_when_someone_he_knows_sits_down_first() {
        let folder = tempfile::tempdir().unwrap();
        let (senses, events) = senses(&folder);
        let mornings = || {
            let named = |event| if let Event::Morning(name) = event { Some(name) } else { None };
            events.try_iter().filter_map(named).collect::<Vec<_>>()
        };
        senses.meet("Sam").unwrap();
        (0..6).for_each(|_| drop(lock(&senses.people).study(Some(vec![1.0]), Instant::now()).unwrap()));
        sit_down(&senses);
        assert!(mornings().is_empty(), "he did not wait for the name");
        senses.saw(Sight::Who(Some("Sam".into())));
        assert_eq!(mornings(), [Some("Sam".to_owned())]);
        senses.watching(false);
        senses.watching(true);
        sit_down(&senses);
        senses.saw(Sight::Who(Some("Sam".into())));
        assert!(mornings().is_empty(), "he said it twice");
    }

    #[test]
    fn he_tells_when_someone_comes_in_once() {
        let folder = tempfile::tempdir().unwrap();
        let (senses, events) = senses(&folder);
        senses.look_out("arrives", "Someone is here.").unwrap();
        sit_down(&senses);
        sit_down(&senses);
        assert_eq!(told(&events), ["Someone is here."]);
    }

    #[test]
    fn he_waits_for_the_right_person_and_says_who_he_sees() {
        let folder = tempfile::tempdir().unwrap();
        let (senses, events) = senses(&folder);
        senses.look_out("arrives Sam", "Sam is back.").unwrap();
        sit_down(&senses);
        senses.saw(Sight::Who(None));
        assert!(told(&events).is_empty() && senses.report(false).contains("don't know who it is"));
        senses.saw(Sight::Who(Some("Sam".into())));
        assert_eq!(told(&events), ["Sam is back."]);
        assert!(senses.report(false).starts_with("You see Sam"));
        senses.watching(false);
        assert_eq!(senses.report(true), "You are not watching now.");
    }

    #[test]
    fn he_holds_still_only_while_he_waits_for_a_machine() {
        let folder = tempfile::tempdir().unwrap();
        let (senses, events) = senses(&folder);
        senses.look_out("stops", "The print is done.").unwrap();
        assert!(senses.shared.view().still);
        senses.saw(Sight::News(News::Stopped));
        assert!(!senses.shared.view().still);
        assert_eq!(told(&events), ["The print is done."]);
    }
}
