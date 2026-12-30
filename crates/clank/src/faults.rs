use crate::{Plain, lock};
use anyhow::Result;
use std::collections::VecDeque;
use std::fmt::{Display, Formatter};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Hearing,
    Transcribing,
    Thinking,
    Speaking,
    Watching,
    Gadget,
    SmartHome,
    Motors,
    Weather,
    Memory,
    TurningOff,
}

impl Step {
    pub const ALL: [Self; 11] = [
        Self::Hearing,
        Self::Transcribing,
        Self::Thinking,
        Self::Speaking,
        Self::Watching,
        Self::Gadget,
        Self::SmartHome,
        Self::Motors,
        Self::Weather,
        Self::Memory,
        Self::TurningOff,
    ];
}

impl Display for Step {
    fn fmt(&self, out: &mut Formatter) -> std::fmt::Result {
        out.write_str(match self {
            Self::Hearing => "Hearing",
            Self::Transcribing => "Speech to text",
            Self::Thinking => "Thinking",
            Self::Speaking => "Speaking",
            Self::Watching => "Watching",
            Self::Gadget => "Gadget",
            Self::SmartHome => "Smart home",
            Self::Motors => "Motors",
            Self::Weather => "Weather",
            Self::Memory => "Memory",
            Self::TurningOff => "Turning off",
        })
    }
}

#[derive(Default)]
struct Board {
    broken: Vec<Step>,
    untold: VecDeque<Step>,
}

#[derive(Clone, Default)]
pub struct Faults(Arc<Mutex<Board>>);

impl Faults {
    pub fn failed(&self, step: Step, problem: &dyn Display) {
        eprintln!("{step} failed: {problem:#}");
        let mut board = lock(&self.0);
        if !board.broken.contains(&step) {
            board.broken.push(step);
            board.untold.push_back(step);
        }
    }

    pub fn worked(&self, step: Step) {
        let mut board = lock(&self.0);
        board.broken.retain(|broken| *broken != step);
        board.untold.retain(|untold| *untold != step);
    }

    pub fn blame<T>(&self, step: Step, done: Result<T>) -> Result<T> {
        done.inspect_err(|problem| {
            if !Plain::is_refusal(problem) {
                self.failed(step, problem);
            }
        })
    }

    pub fn check<T>(&self, step: Step, done: Result<T>) -> Result<T> {
        self.blame(step, done).inspect(|_| self.worked(step))
    }

    pub fn next(&self) -> Option<Step> {
        lock(&self.0).untold.pop_front()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::anyhow;

    #[test]
    fn a_fault_is_told_once_and_again_only_after_that_step_worked() {
        let faults = Faults::default();
        (0..9).for_each(|_| faults.failed(Step::Weather, &"offline"));
        assert_eq!((faults.next(), faults.next()), (Some(Step::Weather), None));
        faults.failed(Step::Weather, &"offline");
        faults.worked(Step::Motors);
        faults.failed(Step::Weather, &"offline");
        assert_eq!(faults.next(), None, "he admitted the same fault twice");
        faults.worked(Step::Weather);
        faults.failed(Step::Weather, &"offline");
        assert_eq!(faults.next(), Some(Step::Weather));
    }

    #[test]
    fn what_works_again_before_he_could_tell_is_not_told() {
        let faults = Faults::default();
        assert!(faults.check(Step::Weather, Err::<(), _>(anyhow!("offline"))).is_err());
        assert!(faults.blame(Step::Motors, Err::<(), _>(anyhow!("unplugged"))).is_err());
        faults.blame(Step::Motors, Ok(())).unwrap();
        faults.check(Step::Weather, Ok(())).unwrap();
        assert_eq!((faults.next(), faults.next()), (Some(Step::Motors), None));
    }

    #[test]
    fn a_refusal_is_not_his_fault() {
        let faults = Faults::default();
        let refused = faults.check(Step::Thinking, Err::<(), _>(Plain::refusal("No.")));
        assert_eq!((refused.unwrap_err().to_string().as_str(), faults.next()), ("No.", None));
        assert!(faults.check(Step::Thinking, Err::<(), _>(Plain::error("My AI key was not accepted."))).is_err());
        assert_eq!(faults.next(), Some(Step::Thinking));
    }
}
