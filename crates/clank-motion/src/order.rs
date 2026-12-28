use crate::MOST_ZERO;
use core::fmt::{Display, Formatter, Result};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fit {
    pub pan_zero: f32,
    pub tilt_zero: f32,
    pub pan_backwards: bool,
    pub tilt_backwards: bool,
}

impl Fit {
    pub fn pulses(&self, (pan, tilt): (f32, f32)) -> (u16, u16) {
        (pulse(pan, self.pan_zero, self.pan_backwards), pulse(tilt, self.tilt_zero, self.tilt_backwards))
    }
}

fn pulse(angle: f32, zero: f32, backwards: bool) -> u16 {
    let turned = if backwards { -angle } else { angle };
    let turned = turned + zero.clamp(-MOST_ZERO, MOST_ZERO);
    libm::roundf(1500.0 + turned * 2000.0 / 180.0) as u16
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Order {
    Aim { pan: f32, tilt: f32, fit: Fit },
    Update,
}

impl Order {
    pub fn read(line: &str) -> Option<Self> {
        let mut words = line.split_ascii_whitespace();
        let order = match words.next()? {
            "aim" => {
                let mut tenths = || words.next()?.parse::<i16>().ok().map(|tenths| f32::from(tenths) / 10.0);
                let (pan, tilt, pan_zero, tilt_zero) = (tenths()?, tenths()?, tenths()?, tenths()?);
                let mut backwards = || match words.next()? {
                    "0" => Some(false),
                    "1" => Some(true),
                    _ => None,
                };
                let (pan_backwards, tilt_backwards) = (backwards()?, backwards()?);
                Self::Aim { pan, tilt, fit: Fit { pan_zero, tilt_zero, pan_backwards, tilt_backwards } }
            }
            "update" => Self::Update,
            _ => return None,
        };
        words.next().is_none().then_some(order)
    }
}

impl Display for Order {
    fn fmt(&self, out: &mut Formatter<'_>) -> Result {
        let tenths = |angle: f32| libm::roundf(angle * 10.0) as i16;
        match self {
            Self::Aim { pan, tilt, fit } => writeln!(
                out,
                "aim {} {} {} {} {} {}",
                tenths(*pan),
                tenths(*tilt),
                tenths(fit.pan_zero),
                tenths(fit.tilt_zero),
                u8::from(fit.pan_backwards),
                u8::from(fit.tilt_backwards)
            ),
            Self::Update => writeln!(out, "update"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orders_survive_the_wire() {
        let fit = Fit { pan_zero: -3.5, tilt_zero: 1.2, pan_backwards: true, tilt_backwards: false };
        for order in [Order::Aim { pan: -42.3, tilt: 7.0, fit }, Order::Update] {
            assert_eq!(Order::read(&order.to_string()), Some(order));
        }
    }

    #[test]
    fn half_or_damaged_orders_are_ignored() {
        for line in [
            "",
            "aim",
            "aim 10 20",
            "aim 10 20 0 0 0",
            "aim 10 20 0 0 0 2",
            "aim 1 2 3 4 0 0 9",
            "aim x 2 3 4 0 0",
            "up",
        ] {
            assert_eq!(Order::read(line), None, "{line:?} was obeyed");
        }
    }

    #[test]
    fn the_middle_is_1500_and_a_wild_zero_is_limited() {
        assert_eq!(Fit::default().pulses((0.0, 0.0)), (1500, 1500));
        assert_eq!(Fit::default().pulses((45.0, -8.0)), (2000, 1411));
        let odd = Fit { pan_zero: 3000.0, tilt_zero: -3000.0, pan_backwards: true, tilt_backwards: true };
        assert_eq!(odd.pulses((60.0, 15.0)), (1000, 1167));
    }
}
