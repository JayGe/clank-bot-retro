pub mod idle;
pub mod motors;

use crate::state::Phase;
use clank_motion::{DOWN, PAN, UP};

const CLOSE_ENOUGH: f32 = 3.0;
const EAGERNESS: f32 = 0.6;

#[derive(Default)]
pub struct Neck {
    motion: clank_motion::Neck,
    toward: (f32, f32),
    pose: (f32, f32),
}

impl Neck {
    pub fn at(&self) -> (f32, f32) {
        self.motion.at()
    }

    pub fn target(&self) -> (f32, f32) {
        self.motion.target()
    }

    pub fn nudge(&mut self, pan: f32, tilt: f32) {
        self.face(self.toward.0 + pan, self.toward.1 + tilt);
    }

    pub fn face(&mut self, pan: f32, tilt: f32) {
        self.toward = (pan.clamp(-PAN, PAN), tilt.clamp(-DOWN, UP));
        self.aim();
    }

    pub fn follow(&mut self, (left, up): (f32, f32)) {
        let at = self.at();
        let turn = |toward: f32, seen: f32| {
            let gap = seen - toward;
            toward + if gap.abs() > CLOSE_ENOUGH { gap * EAGERNESS } else { 0.0 }
        };
        self.face(turn(self.toward.0, at.0 + left), turn(self.toward.1, at.1 + up));
    }

    pub fn pose(&mut self, phase: Phase) {
        self.pose = match phase {
            Phase::Idle => (0.0, 0.0),
            Phase::Listening => (0.0, 4.0),
            Phase::Thinking => (14.0, 6.0),
            Phase::Looking => (0.0, -3.0),
            Phase::Speaking => (0.0, 2.0),
        };
        self.aim();
    }

    fn aim(&mut self) {
        self.motion.aim(self.toward.0 + self.pose.0, self.toward.1 + self.pose.1);
    }

    pub fn step(&mut self, seconds: f32) {
        self.motion.step(seconds);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_turns_until_the_person_is_in_front_and_then_holds_still() {
        for person in [(35.0, 5.0), (-50.0, -6.0), (90.0, 40.0)] {
            let mut neck = Neck::default();
            neck.pose(Phase::Listening);
            let mut targets = Vec::new();
            for frame in 0..300 {
                neck.step(1.0 / 30.0);
                if frame % 6 == 0 {
                    neck.follow((person.0 - neck.at().0, person.1 - neck.at().1));
                    targets.push(neck.target());
                }
            }
            let want = (person.0.clamp(-PAN, PAN), (person.1.clamp(-DOWN, UP) + 4.0).min(UP));
            assert!((neck.at().0 - want.0).abs() <= CLOSE_ENOUGH, "{:?} for {person:?}", neck.at());
            assert!((neck.at().1 - want.1).abs() <= CLOSE_ENOUGH, "{:?} for {person:?}", neck.at());
            assert!(targets[40..].iter().all(|target| *target == targets[49]), "it kept hunting for {person:?}");
        }
    }

    #[test]
    fn a_glance_away_returns_to_the_person() {
        let mut neck = Neck::default();
        neck.face(-20.0, 3.0);
        neck.pose(Phase::Thinking);
        assert_eq!(neck.target(), (-6.0, 9.0));
        neck.pose(Phase::Idle);
        assert_eq!(neck.target(), (-20.0, 3.0));
    }
}
