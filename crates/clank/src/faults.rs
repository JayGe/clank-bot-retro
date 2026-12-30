use crate::{Plain, lock};
use anyhow::Result;
use std::collections::VecDeque;
use std::fmt::{Display, Formatter};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const STEADY: Duration = Duration::from_secs(60);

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
    broken: Vec<(Step, Instant)>,
    untold: VecDeque<Step>,
}

#[derive(Clone, Default)]
pub struct Faults(Arc<Mutex<Board>>);

impl Faults {
    pub fn failed(&self, step: Step, problem: &dyn Display) {
        eprintln!("{step} failed: {problem:#}");
        let mut board = lock(&self.0);
        if board.broken.iter().all(|(broken, _)| *broken != step) {
            board.untold.push_back(step);
        }
        board.broken.retain(|(broken, _)| *broken != step);
        board.broken.push((step, Instant::now()));
    }

    pub fn worked(&self, step: Step) {
        let mut board = lock(&self.0);
        board.broken.retain(|(broken, _)| *broken != step);
        board.untold.retain(|untold| *untold != step);
    }

    pub fn works_again(&self, step: Step) {
        let steady = lock(&self.0).broken.iter().all(|(broken, at)| *broken != step || at.elapsed() >= STEADY);
        if steady {
            self.worked(step);
        }
    }

    #[cfg(test)]
    pub fn a_while_later(&self) {
        lock(&self.0).broken.iter_mut().for_each(|(_, at)| *at = at.checked_sub(STEADY).unwrap());
    }

    pub fn check_all<T>(&self, step: Step, all: impl Iterator<Item = Result<T>>) -> Vec<Result<T>> {
        let all: Vec<_> = all.map(|done| self.blame(step, done)).collect();
        let broke = all.iter().filter_map(|done| done.as_ref().err()).any(|problem| !Plain::is_refusal(problem));
        if !broke && all.iter().any(Result::is_ok) {
            self.worked(step);
        }
        all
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
    fn a_step_that_works_between_two_faults_a_moment_apart_does_not_work_again_yet() {
        let faults = Faults::default();
        for told in [Some(Step::Memory), None, None] {
            faults.failed(Step::Memory, &"full");
            assert_eq!(faults.next(), told);
            faults.works_again(Step::Memory);
        }
        faults.a_while_later();
        faults.works_again(Step::Memory);
        faults.failed(Step::Memory, &"full");
        assert_eq!(faults.next(), Some(Step::Memory));
    }

    #[test]
    fn several_at_once_worked_only_if_none_of_them_broke() {
        let (works, breaks) = (|| Ok(()), || Err(anyhow!("offline")));
        let refuses = || Err(Plain::refusal("No."));
        for all in [vec![works(), breaks()], vec![breaks(), works()], vec![breaks(), refuses()]] {
            let faults = Faults::default();
            faults.check_all(Step::SmartHome, all.into_iter());
            assert_eq!(faults.next(), Some(Step::SmartHome));
        }
        let faults = Faults::default();
        faults.failed(Step::SmartHome, &"offline");
        faults.check_all(Step::SmartHome, std::iter::once(refuses()));
        faults.check_all(Step::SmartHome, std::iter::empty::<Result<()>>());
        assert_eq!(faults.next(), Some(Step::SmartHome));
        faults.check_all(Step::SmartHome, [works(), refuses()].into_iter());
        faults.failed(Step::SmartHome, &"offline");
        assert_eq!(faults.next(), Some(Step::SmartHome));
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
