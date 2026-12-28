use crate::state::Phase;

pub const PAN: f32 = 60.0;
pub const UP: f32 = 20.0;
pub const DOWN: f32 = 10.0;
const DEGREES_PER_SECOND: f32 = 120.0;

#[derive(Default)]
pub struct Neck {
    pub pan: f32,
    pub tilt: f32,
    target: (f32, f32),
}

impl Neck {
    pub fn aim(&mut self, pan: f32, tilt: f32) {
        self.target = (pan.clamp(-PAN, PAN), tilt.clamp(-DOWN, UP));
    }

    pub fn nudge(&mut self, pan: f32, tilt: f32) {
        self.aim(self.target.0 + pan, self.target.1 + tilt);
    }

    pub fn pose(&mut self, phase: Phase) {
        let (pan, tilt) = match phase {
            Phase::Idle => (0.0, 0.0),
            Phase::Listening => (0.0, 6.0),
            Phase::Thinking => (18.0, 10.0),
            Phase::Looking => (0.0, -4.0),
            Phase::Speaking => (0.0, 2.0),
        };
        self.aim(pan, tilt);
    }

    pub fn step(&mut self, seconds: f32) {
        let reach = DEGREES_PER_SECOND * seconds;
        self.pan += (self.target.0 - self.pan).clamp(-reach, reach);
        self.tilt += (self.target.1 - self.tilt).clamp(-reach, reach);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_inside_its_limits_and_moves_gradually() {
        let mut neck = Neck::default();
        neck.aim(500.0, -500.0);
        neck.step(0.05);
        assert_eq!(neck.pan, 6.0);
        (0..200).for_each(|_| neck.step(0.05));
        assert_eq!((neck.pan, neck.tilt), (PAN, -DOWN));
    }
}
