use crate::face::marks::{Ball, Look, Mark, Marks, PILL, blink, both, mood};
use crate::state::Mood;
use std::f32::consts::TAU;

const RIGHT: f32 = 276.9;
const TOP: f32 = -223.0;
const FLOOR: f32 = 177.0;

fn part(t: f32, from: f32, seconds: f32) -> f32 {
    ((t - from) / seconds).clamp(0.0, 1.0)
}

fn bounced(way: f32, length: f32) -> f32 {
    let way = way.rem_euclid(2.0 * length);
    way.min(2.0 * length - way)
}

const PAIR: (f32, f32) = (50.0, 46.0);
const SPEED: f32 = 150.0;
const STARTS: f32 = 1.2;
const LAST: f32 = 10.4;
const DEEP: f32 = FLOOR - TOP - 2.0 * PAIR.1;
const BETWEEN: f32 = 3.0 * DEEP / SPEED;

const HITS: f32 = 1.0 / 3.0;

fn misses_by(pick: f32) -> f32 {
    if pick < HITS { 0.0 } else { 12.0 + 21.0 * (pick - HITS) }
}

fn corner_side(pick: f32) -> f32 {
    side((pick * 16.0) as usize)
}

fn path(t: f32, pick: f32) -> (f32, f32) {
    let (way, edge) = ((t - LAST) * SPEED, RIGHT - PAIR.0);
    let x = edge - bounced(way - misses_by(pick), 2.0 * edge);
    (corner_side(pick) * x, TOP + PAIR.1 + bounced(way, DEEP))
}

fn small_pair(t: f32, pick: f32) -> Marks {
    let small = Mark { x: 32.0, y: 0.0, across: 0.0, down: -56.0, bend: 0.0, thick: 36.0 };
    let wide = Mark { x: 45.0, down: -60.0, thick: 64.0, ..small };
    let lid = Mark { x: 27.0, y: 24.0, across: 28.0, down: 0.0, bend: 14.0, thick: 16.0 };
    let passed = LAST + misses_by(pick) / SPEED;
    let last = t > passed - BETWEEN / 2.0;
    let since = if last { t - passed } else { t - passed + BETWEEN };
    let hope = part(since, -1.1, 0.7) * (1.0 - part(since, 0.05, 0.2));
    let sadness = part(since, 0.2, 0.35) * (1.0 - part(since, 1.4, 0.4));
    let (x, y) = path(t, pick);
    let grows = (hope * (wide.x + wide.thick / 2.0 - PAIR.0), hope * ((wide.thick - wide.down) / 2.0 - PAIR.1));
    let (x, y) = (x - corner_side(pick) * grows.0, if last { y + grows.1 } else { y - grows.1 });
    let marks = both(small.toward(wide, hope).toward(lid, sadness));
    marks.map(|mark| Mark { x: mark.x + x, y: mark.y + y, ..mark })
}

pub(super) fn corner(t: f32, pick: f32) -> Option<Look> {
    let hit = misses_by(pick) == 0.0;
    let after = t - LAST;
    let glides = |t: f32| Look { ease: 1.0, ..Look::at(small_pair(t, pick)) };
    let cheers = |y: f32| Look::at(mood(Mood::Happy).map(|mark| Mark { y, ..mark }));
    Some(match after {
        _ if t < STARTS => Look::at(small_pair(STARTS, pick)),
        after if after < 0.0 || !hit && after < 2.0 => glides(t),
        after if hit && after < 0.45 => glides(LAST),
        after if hit && (1.0..1.2).contains(&after) => cheers(-110.0),
        after if hit && after < 2.8 => cheers(0.0),
        after if !hit && after < 3.2 => Look::at(both(PILL)).blinking(blink(after, 2.6, 0.5)),
        _ => return None,
    })
}

const CROSSING: f32 = 1.25;
const SERVE: f32 = 0.675;
const TURNS_AT: f32 = 196.0;
const BALL: f32 = 26.0;
const TOO_LATE: f32 = 0.35;

fn side(turn: usize) -> f32 {
    if turn.is_multiple_of(2) { -1.0 } else { 1.0 }
}

fn crossings(pick: f32) -> usize {
    6 + (pick * 4.0).min(3.0) as usize
}

fn meets(turn: usize, pick: f32) -> f32 {
    match crossings(pick) {
        last if turn == last => -20.0,
        last if turn + 1 == last => 60.0,
        _ => -23.0 + 120.0 * (turn as f32 * 2.4 + pick * TAU).sin(),
    }
}

fn flight(t: f32, pick: f32) -> (usize, f32) {
    let flown = ((t - SERVE) / CROSSING).max(0.5);
    let turn = (flown as usize).min(crossings(pick) - 1);
    (turn, flown - turn as f32)
}

fn ball_at(t: f32, pick: f32) -> (f32, f32) {
    let (turn, part) = flight(t, pick);
    let (top, deep) = (TOP + BALL / 2.0, FLOOR - TOP - BALL);
    let (from, to) = (meets(turn, pick) - top, meets(turn + 1, pick) - top);
    let to = match turn {
        _ if turn + 1 == crossings(pick) => -to,
        _ if turn % 3 != 1 => to,
        _ if from + to < deep => -to,
        _ => 2.0 * deep - to,
    };
    (side(turn) * TURNS_AT * (1.0 - 2.0 * part), top + bounced(from + (to - from) * part, deep))
}

fn paddle(t: f32, own: f32, pick: f32) -> Mark {
    let (turn, part) = flight(t, pick);
    let last = turn + 1 == crossings(pick);
    let late = ball_at(t - 0.15, pick).1;
    let rest = Mark { x: own * 232.0, y: -23.0, across: 0.0, down: -84.0, bend: 0.0, thick: 46.0 };
    let long = Mark { x: own * 229.0, down: -118.0, thick: 40.0, ..rest };
    let kicked = Mark { x: own * 238.0, down: -76.0, ..rest };
    let coming = side(turn + 1) == own;
    let paddle = match part {
        part if !coming && part < 0.1 && t > SERVE + CROSSING => Mark { y: meets(turn, pick), ..kicked },
        _ if !coming => Mark { y: (late - 23.0) / 2.0, ..rest },
        part if last && part * CROSSING > CROSSING + TOO_LATE => Mark { y: 60.0, ..long },
        part if last && part > 0.4 => Mark { y: -140.0, ..rest },
        part if part < 0.7 => Mark { y: late, ..rest },
        _ => {
            let far = (meets(turn + 1, pick) - meets(turn.saturating_sub(1), pick)).abs() > 90.0;
            Mark { y: meets(turn + 1, pick), ..if far { long } else { rest } }
        }
    };
    Mark { y: paddle.y.clamp(-140.0, 95.0), ..paddle }
}

pub(super) fn pong(t: f32, pick: f32) -> Option<Look> {
    let after = t - SERVE - CROSSING * crossings(pick) as f32;
    let loser = side(crossings(pick));
    let (x, y) = ball_at(t, pick);
    let wide = BALL * part(t, 0.7, 0.2);
    let ball = (t > 0.7 && x.abs() < RIGHT + BALL).then_some(Ball { x, y, wide });
    let ends = |own: f32| {
        let cheers = if (1.1..1.3).contains(&after) { -90.0 } else { -30.0 };
        match own == loser {
            true => Mark { x: own * 205.0, y: 80.0, across: 84.0, down: 0.0, bend: 24.0, thick: 26.0 },
            false => Mark { x: own * 205.0, y: cheers, across: 84.0, down: 0.0, bend: -56.0, thick: 40.0 },
        }
    };
    let look = match after {
        after if after < 0.8 => Look::at([paddle(t, -1.0, pick), paddle(t, 1.0, pick)]),
        after if after < 2.8 => Look::at([ends(-1.0), ends(1.0)]),
        after if after < 4.2 => Look::at(both(PILL)).blinking(blink(after, 3.5, 0.5)),
        _ => return None,
    };
    Some(Look { ball, ..look })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 30.0;

    fn picks() -> impl Iterator<Item = f32> {
        (0..800).map(|run| run as f32 / 800.0)
    }

    fn drawn(look: fn(f32, f32) -> Option<Look>, pick: f32) -> Vec<(f32, Marks, Option<Ball>)> {
        let mut now = both(PILL);
        let looks = (0..750).map(|frame| frame as f32 * FRAME).map_while(|t| look(t, pick).map(|look| (t, look)));
        let eased = looks.map(|(t, look)| {
            now = [0, 1].map(|eye| now[eye].toward(look.marks[eye], look.ease));
            (t, now, look.ball)
        });
        eased.collect()
    }

    fn reach(mark: &Mark) -> (f32, f32) {
        ((mark.across.abs() + mark.thick) / 2.0, (mark.down.abs() + mark.thick) / 2.0)
    }

    fn gap(ball: &Ball, mark: &Mark) -> f32 {
        let along = ((ball.y - mark.y) / mark.down.abs().max(1.0)).clamp(-0.5, 0.5) * mark.down.abs();
        (ball.x - mark.x).hypot(ball.y - mark.y - along) - (ball.wide + mark.thick) / 2.0
    }

    #[test]
    fn both_games_last_twelve_to_twenty_seconds() {
        for (name, game) in [("pong", pong as fn(f32, f32) -> Option<Look>), ("corner", corner)] {
            for pick in picks() {
                let seconds = drawn(game, pick).len() as f32 * FRAME;
                assert!((12.0..20.0).contains(&seconds), "{name} takes {seconds} s with {pick}");
            }
        }
    }

    #[test]
    fn the_corner_path_is_straight_and_turns_only_at_an_edge() {
        for pick in picks().step_by(50) {
            let mut last = path(STARTS, pick);
            for step in 1..9000 {
                let now = path(STARTS + step as f32 / 1000.0, pick);
                let (x, y) = ((now.0 - last.0).abs(), (now.1 - last.1).abs());
                let at_side = RIGHT - PAIR.0 - now.0.abs() < 0.4;
                let at_top_or_floor = (now.1 - TOP - PAIR.1).min(FLOOR - PAIR.1 - now.1) < 0.4;
                let even = |moved: f32| (moved - SPEED / 1000.0).abs() < 0.01;
                assert!((even(x) || at_side) && (even(y) || at_top_or_floor), "{x} and {y} at step {step} with {pick}");
                last = now;
            }
        }
    }

    #[test]
    fn what_is_drawn_follows_that_path_and_touches_the_edges() {
        for pick in picks().step_by(50) {
            let mut nearest = [f32::MAX; 3];
            for (t, [left, right], _) in drawn(corner, pick).into_iter().filter(|(t, ..)| *t > STARTS + 0.1) {
                let ((wide, tall), (x, y)) = (reach(&right), path(t, pick));
                let edges =
                    [left.x - wide + RIGHT, RIGHT - right.x - wide, right.y - tall - TOP, FLOOR - right.y - tall];
                assert!(edges.iter().all(|edge| *edge > -0.1), "{edges:?} at {t} with {pick}");
                if t < STARTS + 1.0 {
                    let middle = ((left.x + right.x) / 2.0, right.y);
                    assert!((middle.0 - x).hypot(middle.1 - y) < 0.5, "{middle:?} is not {x}, {y} at {t} with {pick}");
                }
                let seen = [edges[0].min(edges[1]), edges[2], edges[3]];
                nearest = [0, 1, 2].map(|edge| nearest[edge].min(seen[edge]));
            }
            assert!(nearest.iter().all(|edge| *edge < 5.1), "never reaches an edge: {nearest:?} with {pick}");
        }
    }

    #[test]
    fn one_run_in_three_hits_the_corner_and_every_other_run_just_misses() {
        let mut hits = 0;
        for pick in picks() {
            let steps = (STARTS * 100.0) as usize..=(LAST * 100.0) as usize + 100;
            let nearest = steps.map(|step| {
                let (x, y) = path(step as f32 / 100.0, pick);
                (RIGHT - PAIR.0 - x.abs()).max((y - TOP - PAIR.1).min(FLOOR - PAIR.1 - y))
            });
            let nearest = nearest.fold(f32::MAX, f32::min);
            assert!(nearest < 0.1 || (5.0..15.0).contains(&nearest), "{nearest} with {pick}");
            hits += usize::from(nearest < 0.1);
        }
        assert!((260..=275).contains(&hits), "{hits} of 800");
    }

    #[test]
    fn every_ball_is_returned_but_the_last() {
        for pick in picks().step_by(9) {
            let (frames, crossings) = (drawn(pong, pick), crossings(pick));
            let nearest = |from: f32, eye: usize| {
                let near = frames.iter().filter(|(t, ..)| (from - 0.2..from + 0.4).contains(t));
                near.filter_map(|(_, marks, ball)| Some(gap(ball.as_ref()?, &marks[eye]))).fold(f32::MAX, f32::min)
            };
            for turn in 1..=crossings {
                let near = nearest(SERVE + turn as f32 * CROSSING, usize::from(side(turn) > 0.0));
                let fits = if turn < crossings { (-6.0..6.0).contains(&near) } else { near > 4.0 };
                assert!(fits, "ball {turn} of {crossings} is {near} from the paddle with {pick}");
            }
        }
    }

    #[test]
    fn the_paddles_are_upright_and_stay_on_the_screen() {
        for pick in picks().step_by(9) {
            for (t, marks, ball) in drawn(pong, pick).into_iter().filter(|(t, ..)| *t > 1.0) {
                for mark in marks {
                    let (wide, tall) = reach(&mark);
                    assert!(mark.x.abs() + wide < RIGHT, "too wide at {t} with {pick}");
                    assert!(mark.y - tall > TOP && mark.y + tall < FLOOR, "too tall at {t} with {pick}");
                    assert!(ball.is_none() || tall > wide * 2.0, "no paddle at {t} with {pick}");
                }
                assert!(ball.is_none_or(|ball| ball.y - 13.0 > TOP - 0.1 && ball.y + 13.0 < FLOOR + 0.1));
            }
        }
    }
}
