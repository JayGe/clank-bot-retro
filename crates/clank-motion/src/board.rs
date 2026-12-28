use crate::{Fit, Neck, Order};

const TRUST: f32 = 0.5;
const REST: f32 = 5.0;
const MOST_PER_SECOND: f32 = 1200.0;
const SETTLED: f32 = 0.03;
const HELD: f32 = 1.2;
const LONGEST_LINE: usize = 64;

#[derive(Default)]
pub struct Board {
    neck: Neck,
    fit: Fit,
    silent: f32,
    awake: bool,
    sent: Option<(u16, u16)>,
}

impl Board {
    pub fn obey(&mut self, order: Order) {
        if let Order::Aim { pan, tilt, fit } = order {
            self.neck.aim(pan, tilt);
            (self.fit, self.silent, self.awake) = (fit, 0.0, true);
        }
    }

    pub fn step(&mut self, seconds: f32) -> Option<(u16, u16)> {
        self.silent += seconds;
        if self.silent < TRUST {
            self.neck.step(seconds);
        } else {
            self.neck.halt(seconds);
        }
        self.awake &= self.silent < REST;
        self.awake.then(|| {
            let wanted = self.fit.pulses(self.neck.at());
            let most = (MOST_PER_SECOND * seconds) as u16 + 1;
            let lost = self.silent >= TRUST;
            let near = |wanted: u16, last: u16| match wanted.abs_diff(last) > most {
                true if lost => last,
                _ => wanted.clamp(last.saturating_sub(most), last.saturating_add(most)),
            };
            let now = self.sent.map_or(wanted, |last| (near(wanted.0, last.0), near(wanted.1, last.1)));
            *self.sent.insert(now)
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Tap,
    Hold,
}

impl Press {
    pub const ALL: [(&'static str, Press); 2] = [("tap", Press::Tap), ("hold", Press::Hold)];

    pub fn word(self) -> &'static str {
        Self::ALL[self as usize].0
    }

    pub fn read(line: &str) -> Option<Self> {
        Self::ALL.iter().find(|(word, _)| *word == line.trim()).map(|(_, press)| *press)
    }
}

#[derive(Default)]
pub struct Button {
    down: bool,
    bouncing: f32,
    held: f32,
}

impl Button {
    pub fn step(&mut self, down: bool, seconds: f32) -> Option<Press> {
        self.bouncing = if down == self.down { 0.0 } else { self.bouncing + seconds };
        if self.bouncing >= SETTLED {
            (self.down, self.bouncing, self.held) = (down, 0.0, 0.0);
            return down.then_some(Press::Tap);
        }
        let before = self.held;
        self.held += if self.down { seconds } else { 0.0 };
        (before < HELD && self.held >= HELD).then_some(Press::Hold)
    }
}

pub struct Lines {
    kept: [u8; LONGEST_LINE],
    length: usize,
}

impl Default for Lines {
    fn default() -> Self {
        Self { kept: [0; LONGEST_LINE], length: 0 }
    }
}

impl Lines {
    pub fn feed(&mut self, bytes: &[u8], mut line: impl FnMut(&str)) {
        for byte in bytes {
            if *byte == b'\n' {
                if let Some(Ok(words)) = self.kept.get(..self.length).map(core::str::from_utf8) {
                    line(words);
                }
                self.length = 0;
            } else {
                if let Some(place) = self.kept.get_mut(self.length) {
                    *place = *byte;
                }
                self.length = (self.length + 1).min(LONGEST_LINE + 1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICK: f32 = 0.02;

    fn aim(pan: f32) -> Order {
        Order::Aim { pan, tilt: 0.0, fit: Fit::default() }
    }

    #[test]
    fn motors_stay_limp_until_told_where_to_go() {
        let mut board = Board::default();
        assert_eq!((0..100).find_map(|_| board.step(TICK)), None);
        board.obey(aim(0.0));
        assert_eq!(board.step(TICK), Some((1500, 1500)));
    }

    #[test]
    fn a_lost_connection_stops_the_head_then_rests_the_motors() {
        let mut board = Board::default();
        board.obey(aim(60.0));
        let pulses: Vec<_> = (0..300).map(|_| board.step(TICK)).collect();
        let stopped = pulses[60].unwrap();
        assert!((1600..2100).contains(&stopped.0), "stopped at {stopped:?}");
        assert!(pulses[60..240].iter().all(|pulse| *pulse == Some(stopped)));
        assert_eq!(pulses[260], None);
        board.obey(aim(60.0));
        assert!(board.step(TICK).unwrap().0.abs_diff(stopped.0) < 10, "it jumped when the connection came back");
    }

    #[test]
    fn changing_the_fit_turns_the_head_gently_and_stops_without_a_connection() {
        let mut board = Board::default();
        let mut follow = |order: Order, orders: usize| {
            let step = |at| {
                if at < orders {
                    board.obey(order);
                }
                board.step(TICK).unwrap().0
            };
            (0..150).map(step).collect::<Vec<_>>()
        };
        assert_eq!(follow(aim(60.0), 150)[149], 2167);
        let backwards = Fit { pan_backwards: true, ..Fit::default() };
        let order = Order::Aim { pan: 60.0, tilt: 0.0, fit: backwards };
        let interrupted = follow(order, 1);
        assert_eq!(interrupted[149], interrupted[30], "it kept turning without a connection");
        assert!((1400..1700).contains(&interrupted[149]), "{}", interrupted[149]);
        let turned = follow(order, 150);
        assert_eq!(turned[149], 833);
        for pulses in [interrupted, turned] {
            assert!(pulses.windows(2).all(|pair| pair[0].abs_diff(pair[1]) <= 25), "it jumped");
        }
    }

    #[test]
    fn the_button_ignores_bounces_and_knows_a_long_press() {
        let mut button = Button::default();
        let mut press = |pattern: &str| -> Vec<Press> {
            pattern.chars().filter_map(|state| button.step(state == '#', 0.005)).collect()
        };
        assert_eq!(press("#.#..#.....#.#."), []);
        assert_eq!(press(&"#".repeat(40)), [Press::Tap]);
        assert_eq!(press(&".".repeat(40)), []);
        assert_eq!(press(&"#".repeat(1000)), [Press::Tap, Press::Hold]);
        assert_eq!(press(&".".repeat(40)), []);
    }

    #[test]
    fn presses_survive_the_wire() {
        for (word, press) in Press::ALL {
            assert_eq!((press.word(), Press::read(word)), (word, Some(press)));
        }
        assert_eq!(Press::read("tapp"), None);
    }

    #[test]
    fn lines_are_rejoined_and_endless_ones_dropped() {
        let (mut lines, mut heard) = (Lines::default(), Vec::new());
        for piece in ["ai", "m 1\nup", "date\n", &"x".repeat(500), "\nupdate\n"] {
            lines.feed(piece.as_bytes(), |line| heard.push(line.to_owned()));
        }
        assert_eq!(heard, ["aim 1", "update", "update"]);
    }

    proptest::proptest! {
        #[test]
        fn no_message_can_push_the_motors_past_their_limits(
            messages in proptest::collection::vec(("-?[0-9]{1,5}", "-?[0-9]{1,5}", "[01] [01]", ".{0,20}"), 1..12)
        ) {
            let (mut board, mut lines) = (Board::default(), Lines::default());
            for (pan, tilt, backwards, noise) in messages {
                lines.feed(format!("{noise}\naim {pan} {tilt} 0 0 {backwards}\n").as_bytes(), |line| {
                    if let Some(order) = Order::read(line) {
                        board.obey(order);
                    }
                });
                for _ in 0..40 {
                    let (pan, tilt) = board.step(TICK).unwrap_or((1500, 1500));
                    assert!((833..=2167).contains(&pan) && (1333..=1667).contains(&tilt), "{pan} {tilt}");
                }
            }
        }
    }
}
