use crate::robot::shared::Event;
use crate::state::Rest;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const MOST_HELD: usize = 20;
const MOST_TURNS: usize = 20;
const A_LINE_LASTS: Duration = Duration::from_secs(300);
const A_CARD_KEEPS_HIM_UP: Duration = Duration::from_secs(120);

#[derive(Default)]
pub struct Mind {
    waiting: VecDeque<Event>,
    held: VecDeque<Event>,
    expected: Option<String>,
    turns: usize,
    pub(super) talked: Option<Instant>,
    pub(super) acted: Option<Instant>,
    pub(super) hushed: bool,
    pub(super) interrupted: bool,
    pub(super) asked_to_turn_off: bool,
}

fn longer_ago(moment: Option<Instant>, limit: Duration) -> bool {
    moment.is_some_and(|moment| moment.elapsed() > limit)
}

impl Mind {
    pub(super) fn queue(&mut self, event: Event) {
        self.waiting.push_back(event);
    }

    pub(super) fn next(&mut self) -> Option<Event> {
        let person = self.waiting.iter().position(|event| !matches!(event, Event::Card { .. }));
        self.waiting.remove(person.unwrap_or(0))
    }

    pub(super) fn hold(&mut self, event: Event) {
        if self.held.len() >= MOST_HELD {
            let spare = self.held.iter().position(|event| !matches!(event, Event::Card { job: Some(_), .. }));
            self.held.remove(spare.unwrap_or(0));
        }
        self.held.push_back(event);
    }

    pub(super) fn release(&mut self) -> VecDeque<Event> {
        std::mem::take(&mut self.held)
    }

    pub(super) fn person_began(&mut self) {
        self.turns = 0;
    }

    pub(super) fn may_go_on(&mut self) -> bool {
        self.turns += 1;
        self.turns <= MOST_TURNS
    }

    pub(super) fn expect(&mut self, job: Option<String>) {
        self.expected = job;
    }

    pub(super) fn was_expecting(&mut self, job: Option<&str>) -> bool {
        job.is_some() && self.expected.take_if(|expected| Some(expected.as_str()) == job).is_some()
    }

    pub(super) fn line_went_quiet(&self) -> bool {
        longer_ago(self.talked, A_LINE_LASTS)
    }

    pub(super) fn should_sleep(&self, rest: Rest, showing: bool) -> bool {
        rest == Rest::Awake && (!showing || longer_ago(self.acted, A_CARD_KEEPS_HIM_UP))
    }
}
