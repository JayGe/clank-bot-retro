use crate::face::games::{corner, pong};
use crate::face::marks::{ASLEEP, Ball, LISTENING, Look, Mark, Marks, PILL, blink, both, mood, shaking, slide};
use crate::state::Mood;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Expression,
    Reaction,
    Bored,
    Egg,
}

pub struct Act {
    pub name: &'static str,
    pub kind: Kind,
    pub(super) look: Drawing,
}

type Drawing = fn(f32, f32) -> Option<Look>;

const fn act(name: &'static str, kind: Kind, look: Drawing) -> Act {
    Act { name, kind, look }
}

impl Act {
    pub fn runs(&self, t: f32, pick: f32) -> bool {
        (self.look)(t, pick).is_some()
    }
}

pub(super) static DOUBTFUL: Act = act("Doubtful", Kind::Expression, |t, _| Some(doubtful(t)));
pub(super) static WINK: Act = act("Wink", Kind::Expression, |t, _| wink(t));
pub(super) static LAUGH: Act = act("Laugh", Kind::Expression, |t, _| Some(laugh(t)));
pub(super) static PHEW: Act = act("Phew", Kind::Expression, |t, _| Some(phew(t)));
pub(super) static GOT_IT: Act = act("Got it", Kind::Reaction, |t, _| got_it(t));
pub(super) static DOUBLE_TAKE: Act = act("Double take", Kind::Reaction, |t, _| double_take(t));
pub(super) static CAUGHT_PLAYING: Act = act("Caught playing", Kind::Reaction, |t, _| caught_playing(t));
pub(super) static MORNING_STRETCH: Act = act("Morning stretch", Kind::Reaction, |t, _| morning_stretch(t));
pub(super) static NODDING_OFF: Act = act("Nodding off", Kind::Bored, |t, _| nodding_off(t));
pub(super) static KEEP_UP: Act = act("Keep-up", Kind::Bored, keep_up);
pub(super) static PONG: Act = act("Pong", Kind::Bored, pong);
pub(super) static CORNER: Act = act("Corner", Kind::Bored, corner);
static THE_FLY: Act = act("The fly", Kind::Bored, the_fly);
static PUSHING_THE_WALL: Act = act("Pushing the wall", Kind::Bored, |t, _| pushing_the_wall(t));
static PEBBLES: Act = act("Pebbles", Kind::Bored, |t, _| pebbles(t));
pub(super) static ELEVEN_ELEVEN: Act = act("Eleven eleven", Kind::Egg, |t, _| eleven_eleven(t));
pub(super) static KAOMOJI: Act = act("Kaomoji", Kind::Egg, |t, _| kaomoji(t));
pub(super) static HEADS_OR_TAILS: Act = act("Heads or tails", Kind::Egg, heads_or_tails);
pub(super) static STARING_CONTEST: Act = act("Staring contest", Kind::Egg, staring_contest);
pub(super) static BOOP: Act = act("Boop", Kind::Egg, boop);

pub(super) static GAMES: [&Act; 6] = [&KEEP_UP, &PONG, &CORNER, &THE_FLY, &PUSHING_THE_WALL, &PEBBLES];

pub static ACTS: [&Act; 20] = [
    &DOUBTFUL,
    &WINK,
    &LAUGH,
    &PHEW,
    &GOT_IT,
    &DOUBLE_TAKE,
    &CAUGHT_PLAYING,
    &MORNING_STRETCH,
    &NODDING_OFF,
    &KEEP_UP,
    &PONG,
    &CORNER,
    &THE_FLY,
    &PUSHING_THE_WALL,
    &PEBBLES,
    &ELEVEN_ELEVEN,
    &KAOMOJI,
    &HEADS_OR_TAILS,
    &STARING_CONTEST,
    &BOOP,
];

const BAR: Mark = Mark { x: 100.0, across: 100.0, down: 0.0, thick: 22.0, ..PILL };

fn doubtful(t: f32) -> Look {
    let flat = Mark { x: -92.0, y: 14.0, across: 96.0, thick: 34.0, ..BAR };
    let tall = Mark { x: 84.0, y: -14.0, across: 18.0, down: -132.0, thick: 78.0, ..PILL };
    let look = Look::at([flat, if t < 0.1 { PILL } else { tall }]);
    Look { open: (t < 1.5).then_some(1.0), loud: [0.0, 1.0], ..look }
}

fn wink(t: f32) -> Option<Look> {
    let left = Mark { x: -80.0, down: -122.0, ..PILL };
    let right = match t {
        t if t < 0.13 => Mark { y: 6.0, down: -96.0, thick: 90.0, ..PILL },
        t if t < 0.8 => Mark { x: 88.0, y: 6.0, across: 92.0, down: 0.0, bend: -56.0, thick: 44.0 },
        t if t < 1.05 => Mark { down: -146.0, ..PILL },
        t if t < 1.2 => PILL,
        _ => return None,
    };
    Some(Look::at([left, right]))
}

fn laugh(t: f32) -> Look {
    let arch = Mark { x: 98.0, y: 6.0, across: 120.0, down: 0.0, bend: -44.0, thick: 40.0 };
    let height = |t: f32| match t {
        t if t < 0.2 || t % 0.4 < 0.2 => arch.y,
        t if t < 0.6 => -64.0,
        t if t < 1.0 => -60.0,
        t if t < 1.4 => -52.0,
        _ => arch.y,
    };
    let [left, right] = both(arch);
    let look = Look::at([Mark { y: height(t), ..left }, Mark { y: height(t - 0.07), ..right }]);
    Look { open: (t < 1.6).then_some(1.0), ..look }
}

fn phew(t: f32) -> Look {
    let breath = both(Mark { y: -14.0, down: -146.0, thick: 76.0, ..PILL });
    let lids = both(Mark { x: 98.0, y: 22.0, across: 104.0, down: 0.0, bend: 36.0, thick: 48.0 });
    let soft = both(Mark { y: 10.0, across: 22.0, down: -56.0, thick: 76.0, ..PILL });
    let look = Look::at(if t < 2.8 { slide(t, 0.5, 1.3, breath, lids) } else { soft });
    Look { open: (t < 3.3).then_some(1.0), ..look }
}

fn got_it(t: f32) -> Option<Look> {
    let nod = match t {
        t if t < 0.2 => Mark { y: 40.0, down: -84.0, thick: 104.0, ..LISTENING },
        t if t < 0.5 => Mark { y: -36.0, thick: 92.0, ..LISTENING },
        _ => return None,
    };
    Some(Look::at(both(nod)))
}

fn double_take(t: f32) -> Option<Look> {
    let peek = Mark { y: 10.0, across: 14.0, down: -60.0, thick: 72.0, ..PILL };
    let lid = mood(Mood::Sleepy)[0];
    Some(Look::at(match t {
        t if t < 0.3 => [lid, peek],
        t if t < 0.5 => [Mark { bend: 0.0, across: 50.0, ..lid }, peek],
        t if t < 1.0 => mood(Mood::Surprised),
        t if t < 1.35 => mood(Mood::Happy),
        _ => return None,
    }))
}

fn caught_playing(t: f32) -> Option<Look> {
    let round = both(Mark { x: 100.0, across: 0.0, down: -16.0, thick: 130.0, ..PILL });
    match t {
        t if t < 0.25 => Some(Look::at(round)),
        t if t < 1.25 => Some(Look::at(both(PILL)).looking(100.0, -50.0).blinking(blink(t, 0.8, 0.2))),
        t if t < 1.5 => Some(Look::at(mood(Mood::Happy))),
        _ => None,
    }
}

fn morning_stretch(t: f32) -> Option<Look> {
    let long = both(Mark { x: 104.0, across: 150.0, ..BAR });
    let tall = Mark { x: 70.0, y: -16.0, across: 0.0, down: -176.0, thick: 56.0, ..PILL };
    let low = Mark { y: 12.0, across: 30.0, down: -60.0, thick: 104.0, ..PILL };
    Some(match t {
        t if t < 0.9 => Look::at(slide(t, 0.0, 0.6, both(ASLEEP), long)),
        t if t < 1.7 => Look::at(shaking(both(tall), t, 6.0)),
        t if t < 2.05 => Look::at(both(low)),
        t if t < 2.6 => Look::at(both(PILL)).blinking(blink(t, 2.3, 0.2)),
        _ => return None,
    })
}

fn nodding_off(t: f32) -> Option<Look> {
    let heavy = both(Mark { x: 90.0, y: 26.0, across: 60.0, down: -20.0, thick: 44.0, ..PILL });
    let awake = both(Mark { y: -6.0, across: 14.0, down: -92.0, thick: 80.0, ..PILL });
    let sleepy = mood(Mood::Sleepy);
    let start = both(Mark { y: -14.0, across: 14.0, down: -160.0, thick: 84.0, ..PILL });
    Some(match t {
        t if t < 4.0 => Look::at(slide(t, 0.0, 4.0, both(PILL), heavy)),
        t if t < 6.0 => Look::at(slide(t, 4.0, 6.0, heavy, sleepy)),
        t if t < 6.25 => Look::at(start),
        t if t < 6.6 => Look::at(awake),
        t if t < 7.2 => Look::at(awake).looking(60.0, 0.0),
        t if t < 7.8 => Look::at(awake).looking(-60.0, 0.0),
        t if t < 11.0 => Look::at(slide(t, 8.0, 11.0, awake, sleepy)),
        _ => return None,
    })
}

const HEADER: f32 = 1.2;
const TOUCH: f32 = -24.0;
const FIRST_TOUCH: f32 = 0.8;

fn side(turn: f32) -> f32 {
    if turn.rem_euclid(2.0) < 1.0 { -1.0 } else { 1.0 }
}

fn ball(t: f32, headers: f32) -> Option<Ball> {
    let flight = (t - FIRST_TOUCH) / HEADER;
    let (turn, part) = (flight.floor(), flight.rem_euclid(1.0));
    let from = 78.0 * side(turn);
    let far = if turn == headers - 1.0 { -side(turn) * 158.0 } else { -from };
    let gone = (t - FIRST_TOUCH - headers * HEADER) / 0.45;
    let falls = Ball {
        x: side(headers) * (158.0 + 28.0 * gone),
        y: TOUCH + 152.0 * gone,
        wide: 26.0 * (2.0 - 2.0 * gone).min(1.0),
    };
    match t {
        t if t < FIRST_TOUCH => {
            let y = -150.0 + (TOUCH + 150.0) * (t / FIRST_TOUCH).powi(2);
            Some(Ball { x: -78.0, y, wide: 26.0 * (t / 0.2).min(1.0) })
        }
        _ if turn < headers => {
            Some(Ball { x: from + (far - from) * part, y: TOUCH - 456.0 * part * (1.0 - part), wide: 26.0 })
        }
        _ => (gone < 1.0).then_some(falls),
    }
}

fn head(t: f32, own: f32, headers: f32) -> Mark {
    let head = Mark { x: own * 78.0, y: 40.0, across: 0.0, down: -40.0, ..PILL };
    let flight = (t - FIRST_TOUCH) / HEADER;
    let turn = flight.round();
    let since = (flight - turn) * HEADER;
    match since {
        _ if turn >= headers || side(turn) != own => head,
        since if (-0.15..0.0).contains(&since) => Mark { y: 52.0, down: -20.0, thick: 94.0, ..head },
        since if (0.0..0.15).contains(&since) => Mark { y: 28.0, ..head },
        _ => head,
    }
}

fn keep_up(t: f32, pick: f32) -> Option<Look> {
    let headers = 3.0 + (pick * 5.0).floor().min(4.0);
    let loser = side(headers);
    let after = t - FIRST_TOUCH - headers * HEADER;
    let heads = |jumps: bool| {
        [-1.0, 1.0].map(|own| {
            let head = head(t, own, headers);
            if jumps && own == loser { Mark { y: 5.0, down: -60.0, ..head } } else { head }
        })
    };
    let blame = [-1.0, 1.0].map(|own| match own == loser {
        true => Mark { x: own * 78.0, y: 48.0, down: -60.0, thick: 70.0, ..PILL },
        false => Mark { x: own * 78.0, down: -130.0, ..PILL },
    });
    let look = match after {
        after if after < 0.0 => Look::at(heads((-0.7..-0.3).contains(&after))),
        after if after < 1.4 => Look::at(heads(false)).looking(40.0 * loser, 30.0),
        after if after < 3.1 => Look::at(blame).looking(20.0 * loser, 0.0),
        after if after < 3.8 => Look::at(blame).blinking(blink(after, 3.1, 0.7)),
        _ => return None,
    };
    Some(Look { ball: ball(t, headers), ..look })
}

fn fly(t: f32, pick: f32) -> Option<Ball> {
    let buzz = ((t * 17.0).sin() * 5.0, (t * 23.0).cos() * 5.0);
    let around = ((t * 1.6 + pick * TAU).sin() * 130.0, -132.0 + (t * 2.3).cos() * 12.0);
    let down = ((t - 4.0) / 1.2).clamp(0.0, 1.0);
    let side = (1.0 - 2.0 * down).max(0.0);
    let (x, y, wide) = match t {
        t if t < 4.6 => (around.0 * side, around.1, 1.0),
        t if t < 5.2 => (0.0, around.1 + (4.0 - around.1) * (2.0 * down - 1.0), 1.0),
        t if t < 7.6 => return Some(Ball { x: 0.0, y: 4.0, wide: 20.0 }),
        t if (8.9..11.2).contains(&t) => (128.0 + 25.0 * (t - 10.5).max(0.0), -126.0, (11.2 - t) * 4.0),
        _ => return None,
    };
    Some(Ball { x: x + buzz.0 * side.max(0.4), y: y + buzz.1, wide: 20.0 * wide.min(1.0) })
}

fn the_fly(t: f32, pick: f32) -> Option<Look> {
    let eyes = both(Mark { y: 24.0, down: -70.0, thick: 80.0, ..PILL });
    let near = both(Mark { x: 84.0, y: 4.0, across: 10.0, down: -40.0, thick: 60.0, ..PILL });
    let nearer = near.map(|mark| Mark { x: mark.x * 70.0 / 84.0, ..mark });
    let ready = both(Mark { x: 112.0, y: 4.0, across: 0.0, down: -90.0, thick: 60.0, ..PILL });
    let clap = ready.map(|mark| Mark { x: mark.x * 38.0 / 112.0, ..mark });
    let ball = fly(t, pick);
    let after = ball.map_or((0.0, 0.0), |ball| (ball.x * 0.4, -14.0));
    let look = match t {
        t if t < 5.2 => Look::at(eyes).looking(after.0, after.1),
        t if t < 7.1 => Look::at(slide(t, 5.4, 7.0, near, nearer)),
        t if t < 7.4 => Look::at(ready),
        t if t < 8.2 => Look::at(clap),
        t if t < 8.9 => Look::at(slide(t, 8.2, 8.8, clap, eyes)),
        t if t < 11.2 => Look::at(eyes).looking(after.0, after.1),
        _ => return None,
    };
    Some(Look { ball, ..look })
}

fn pushing_the_wall(t: f32) -> Option<Look> {
    let pressed = Mark { x: 244.0, across: 0.0, down: -140.0, thick: 64.0, ..PILL };
    let behind = Mark { x: 140.0, across: 40.0, down: -100.0, ..PILL };
    let back = [behind, pressed].map(|mark| Mark { x: mark.x - 34.0, ..mark });
    let shove = [Mark { x: 156.0, ..behind }, Mark { x: 254.0, down: -156.0, thick: 44.0, ..pressed }];
    let past = both(PILL).map(|mark| Mark { x: mark.x - 12.0, ..mark });
    Some(match t {
        t if t < 2.9 => Look::at(slide(t, 0.0, 2.5, both(PILL), [behind, pressed])),
        t if t < 5.5 => Look::at(if (t - 2.9) % 1.3 < 0.45 { back } else { shove }),
        t if t < 6.0 => Look::at([behind, pressed]),
        t if t < 8.6 => Look::at(slide(t, 6.0, 8.5, [behind, pressed], past)),
        t if t < 9.5 => Look::at(both(PILL)).blinking(blink(t, 8.9, 0.5)),
        _ => return None,
    })
}

fn pebbles(t: f32) -> Option<Look> {
    let under = Mark { x: 0.0, y: 62.0, across: 120.0, thick: 64.0, ..BAR };
    let lifted = Mark { x: 104.0, y: -80.0, across: 60.0, down: -30.0, thick: 60.0, ..PILL };
    let rest = Mark { x: 0.0, y: -8.0, across: 120.0, thick: 56.0, ..BAR };
    let slips = Mark { x: 180.0, y: -30.0, across: 60.0, down: 40.0, thick: 60.0, ..PILL };
    let lands = Mark { x: 184.0, y: 82.0, across: 84.0, down: 0.0, thick: 44.0, ..PILL };
    let lies = Mark { x: 180.0, y: 64.0, across: 60.0, thick: 60.0, ..lands };
    let squash = both(Mark { down: -84.0, thick: 100.0, ..PILL });
    let rock = |t: f32| {
        let most = [14.0, -22.0, 30.0][(t as usize).min(2)];
        let lean = most * (t * PI).sin().abs();
        Mark { x: lean / 2.8, y: rest.y - lean.abs() / 2.0, down: lean, ..rest }
    };
    Some(match t {
        t if t < 1.8 => Look::at([slide(t, 0.4, 1.8, both(PILL), both(under))[0], lifted]),
        t if t < 3.0 => Look::at(slide(t, 1.8, 2.6, [under, lifted], [under, rest])),
        t if t < 4.0 => Look::at([under, rest]),
        t if t < 6.6 => Look::at([under, rock(t - 4.0)]),
        t if t < 6.85 => Look::at([under, slips]),
        t if t < 7.1 => Look::at([under, lands]),
        t if t < 8.2 => Look::at([under, lies]),
        t if t < 8.4 => Look::at(squash),
        t if t < 9.2 => Look::at(both(PILL)),
        t if t < 10.0 => Look::at(both(PILL)).looking(-60.0, 0.0),
        t if t < 10.8 => Look::at(both(PILL)).looking(60.0, 0.0),
        _ => return None,
    })
}

fn eleven_eleven(t: f32) -> Option<Look> {
    let ones = both(Mark { x: 44.0, across: 0.0, down: -150.0, thick: 34.0, ..PILL });
    let wink = Mark { across: 60.0, down: 0.0, bend: -36.0, thick: 30.0, ..ones[1] };
    match t {
        t if t < 0.9 => Some(Look::at(both(PILL)).looking(-90.0, 50.0)),
        t if t < 4.5 => Some(Look::at(ones)),
        t if t < 5.1 => Some(Look::at([ones[0], wink])),
        t if t < 5.6 => Some(Look::at(both(PILL))),
        _ => None,
    }
}

fn kaomoji(t: f32) -> Option<Look> {
    const EACH: f32 = 1.4;
    let happy = mood(Mood::Happy);
    let dot = Mark { x: 96.0, across: 0.0, down: -1.0, ..PILL };
    let faces = [
        happy,
        both(BAR),
        [Mark { x: -96.0, thick: 84.0, ..dot }, Mark { thick: 128.0, ..dot }],
        both(Mark { x: 60.0, y: 50.0, thick: 40.0, ..dot }),
        [happy[0], BAR],
    ];
    let turn = (t / EACH) as usize;
    match faces.get(turn) {
        Some(face) => Some(Look::at(*face).blinking(if turn > 0 { blink(t % EACH, -0.1, 0.2) } else { 1.0 })),
        None => (t < EACH * 5.0 + 2.0).then(|| Look::at(mood(Mood::Smug))),
    }
}

pub(super) const LANDS: f32 = 1.8;

fn heads_or_tails(t: f32, pick: f32) -> Option<Look> {
    let edge = both(Mark { x: 90.0, across: 84.0, thick: 14.0, ..BAR });
    let round = both(Mark { x: 90.0, across: 0.0, down: -1.0, thick: 130.0, ..PILL });
    let heads = both(Mark { x: 100.0, across: 0.0, down: -1.0, thick: 140.0, ..PILL });
    let tails = both(Mark { x: 96.0, across: 110.0, thick: 34.0, ..BAR });
    let squash = both(Mark { x: 100.0, y: 16.0, across: 50.0, down: 0.0, thick: 70.0, ..PILL });
    let tossed = |marks: Marks| marks.map(|mark| Mark { y: 20.0 - 110.0 * (t / LANDS * PI).sin(), ..mark });
    Some(Look::at(match t {
        t if t < LANDS => tossed(if t % 0.6 < 0.3 { edge } else { round }),
        t if t < LANDS + 0.13 => squash,
        t if t < LANDS + 2.13 => [tails, heads][usize::from(pick < 0.5)],
        _ => return None,
    }))
}

fn staring_contest(t: f32, pick: f32) -> Option<Look> {
    let stare = both(Mark { x: 70.0, across: 0.0, thick: 92.0, ..PILL });
    let tired = stare.map(|mark| Mark { down: -80.0, ..mark });
    let lost = 11.0 + 4.0 * pick;
    Some(match t - lost {
        t if t < -5.0 => Look::at(stare),
        t if t < 0.0 => Look::at(shaking(slide(t, -5.0, 0.0, stare, tired), t, 12.0)),
        t if t < 0.6 => Look::at(stare).blinking(blink(t % 0.2, 0.0, 0.15)),
        t if t < 1.6 => Look::at(both(PILL)).looking(80.0, 10.0),
        t if t < 3.1 => Look::at(mood(Mood::Smug)),
        _ => return None,
    })
}

fn boop(t: f32, side: f32) -> Option<Look> {
    let (poked, ease) = match t {
        t if t < 0.13 => (Mark { across: 90.0, down: 0.0, thick: 20.0, ..LISTENING }, 0.4),
        t if t < 0.46 => (Mark { y: -10.0, down: -200.0, thick: 72.0, ..LISTENING }, 0.25),
        _ => return None,
    };
    let [left, right] = both(LISTENING);
    let look = Look::at(if side < 0.5 { [both(poked)[0], right] } else { [left, poked] });
    Some(Look { ease, ..look })
}
