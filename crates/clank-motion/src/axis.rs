use crate::{DOWN, PAN, UP};

const FASTEST: f32 = 90.0;
const PUSH: f32 = 280.0;

#[derive(Clone, Copy, Debug, Default)]
struct Axis {
    at: f32,
    speed: f32,
}

impl Axis {
    fn step(&mut self, target: f32, seconds: f32) {
        let gap = target - self.at;
        let change = PUSH * seconds;
        let brakes_in_time = libm::sqrtf(change * change + 2.0 * PUSH * libm::fabsf(gap)) - change;
        let wanted = libm::copysignf(brakes_in_time.min(FASTEST), gap);
        self.speed += (wanted - self.speed).clamp(-change, change);
        self.at += self.speed * seconds;
    }

    fn halt(&mut self, seconds: f32) {
        let change = PUSH * seconds;
        self.speed -= self.speed.clamp(-change, change);
        self.at += self.speed * seconds;
    }

    fn keep_within(&mut self, low: f32, high: f32) {
        if self.at < low || self.at > high {
            (self.at, self.speed) = (self.at.clamp(low, high), 0.0);
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Neck {
    pan: Axis,
    tilt: Axis,
    target: (f32, f32),
}

impl Neck {
    pub fn at(&self) -> (f32, f32) {
        (self.pan.at, self.tilt.at)
    }

    pub fn target(&self) -> (f32, f32) {
        self.target
    }

    pub fn aim(&mut self, pan: f32, tilt: f32) {
        self.target = (pan.clamp(-PAN, PAN), tilt.clamp(-DOWN, UP));
    }

    pub fn step(&mut self, seconds: f32) {
        self.pan.step(self.target.0, seconds);
        self.tilt.step(self.target.1, seconds);
        self.stay_inside();
    }

    pub fn halt(&mut self, seconds: f32) {
        self.pan.halt(seconds);
        self.tilt.halt(seconds);
        self.stay_inside();
    }

    fn stay_inside(&mut self) {
        self.pan.keep_within(-PAN, PAN);
        self.tilt.keep_within(-DOWN, UP);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICK: f32 = 0.02;

    fn path(neck: &mut Neck, ticks: usize) -> Vec<(f32, f32)> {
        (0..ticks)
            .map(|_| {
                neck.step(TICK);
                neck.at()
            })
            .collect()
    }

    fn gentle(places: &[(f32, f32)]) -> bool {
        let speeds = |axis: fn(&(f32, f32)) -> f32| -> Vec<f32> {
            places.windows(2).map(|pair| (axis(&pair[1]) - axis(&pair[0])) / TICK).collect()
        };
        [speeds(|place| place.0), speeds(|place| place.1)].iter().all(|speeds| {
            speeds.iter().all(|speed| speed.abs() <= FASTEST + 0.1)
                && speeds.windows(2).all(|pair| (pair[1] - pair[0]).abs() <= PUSH * TICK + 0.1)
        })
    }

    #[test]
    fn moves_are_gentle_and_arrive_without_overshoot() {
        for (pan, tilt) in [(60.0, 15.0), (-60.0, -8.0), (3.0, 1.0), (0.4, -0.2)] {
            let mut neck = Neck::default();
            neck.aim(pan, tilt);
            let places = path(&mut neck, 200);
            assert!(gentle(&places), "too rough on the way to {pan}, {tilt}");
            assert!(
                (neck.at().0 - pan).abs() < 0.05 && (neck.at().1 - tilt).abs() < 0.05,
                "stopped at {:?}",
                neck.at()
            );
            assert!(places.iter().all(|place| place.0.abs() <= pan.abs() + 0.1 && place.1.abs() <= tilt.abs() + 0.1));
        }
    }

    #[test]
    fn changing_its_mind_never_jerks_or_leaves_the_limits() {
        let mut neck = Neck::default();
        let mut places = Vec::new();
        for (pan, tilt, ticks) in [(500.0, 500.0, 25), (-500.0, -500.0, 10), (20.0, 3.0, 7), (-60.0, 15.0, 90)] {
            neck.aim(pan, tilt);
            places.extend(path(&mut neck, ticks));
        }
        assert!(places.iter().all(|(pan, tilt)| pan.abs() <= PAN && (-DOWN..=UP).contains(tilt)));
        assert!(gentle(&places));
    }

    #[test]
    fn halting_slows_down_and_stays_put() {
        let mut neck = Neck::default();
        neck.aim(60.0, 0.0);
        path(&mut neck, 20);
        (0..40).for_each(|_| neck.halt(TICK));
        let rested = neck.at();
        neck.halt(TICK);
        assert!(neck.at() == rested && rested.0 < 60.0);
    }
}
