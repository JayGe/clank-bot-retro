use crate::face::canvas::{Bent, Canvas, Rgb, WHITE};
use crate::state::{Company, Mood, Phase, View};
use std::f32::consts::PI;

const WIDE: f32 = 100.0;
const EASE: f32 = 0.22;
const BARELY: f32 = 0.05;
const PER_DEGREE: f32 = 2.4;
const FARTHEST: (f32, f32) = (84.0, 32.0);
const GLANCE_SECONDS: f32 = 2.7;
const HOP_SECONDS: f32 = 0.42;
const HOPS: f32 = 5.0;
const LINES: f32 = 4.0;

#[derive(Clone, Copy)]
struct Mark {
    x: f32,
    y: f32,
    across: f32,
    down: f32,
    bend: f32,
    thick: f32,
}

type Marks = [Mark; 2];

impl Mark {
    fn toward(self, goal: Self, ease: f32) -> Self {
        let mix = |from: f32, to: f32| from + (to - from) * ease;
        Self {
            x: mix(self.x, goal.x),
            y: mix(self.y, goal.y),
            across: mix(self.across, goal.across),
            down: mix(self.down, goal.down),
            bend: mix(self.bend, goal.bend),
            thick: mix(self.thick, goal.thick),
        }
    }
}

fn mood(mood: Mood, side: f32) -> Mark {
    let pill = Mark { x: side * 78.0, y: 0.0, across: 16.0, down: -112.0, bend: 0.0, thick: 84.0 };
    let wide = Mark { x: side * WIDE, ..pill };
    match mood {
        Mood::Neutral => pill,
        Mood::Curious if side > 0.0 => Mark { y: -20.0, down: -150.0, ..pill },
        Mood::Curious => Mark { down: -76.0, ..pill },
        Mood::Surprised => Mark { x: side * 106.0, across: 0.0, down: -16.0, thick: 150.0, ..pill },
        Mood::Happy => Mark { across: 112.0, down: 0.0, bend: -70.0, thick: 44.0, ..wide },
        Mood::Love => Mark { across: 116.0, down: 0.0, bend: -92.0, thick: 60.0, ..wide },
        Mood::Sad => Mark { y: 26.0, across: 84.0, down: side * 50.0, bend: -14.0, thick: 54.0, ..wide },
        Mood::Offended => Mark { across: 92.0, down: side * -56.0, thick: 62.0, ..wide },
        Mood::Smug => Mark { y: side * -9.0, across: 88.0, down: -8.0, thick: 54.0, ..wide },
        Mood::Sleepy => Mark { y: 34.0, across: 100.0, down: 0.0, bend: 34.0, thick: 26.0, ..wide },
    }
}

fn guilty(side: f32) -> Mark {
    Mark { x: side * 68.0, y: 24.0, across: 0.0, down: -26.0, bend: 0.0, thick: 74.0 }
}

fn brow(eye: Mark, raised: f32) -> Mark {
    let side = eye.x.signum();
    let y = eye.y - 72.0 - 28.0 * raised;
    Mark { x: eye.x + side * 8.0, y, across: 62.0, down: side * 38.0, bend: -6.0, thick: 24.0 * raised }
}

pub(super) fn is_guilty(view: &View) -> bool {
    view.phase == Phase::Idle && !view.muted && view.card.is_none() && view.guilt.is_some()
}

fn is_busy(view: &View) -> bool {
    view.phase == Phase::Thinking || view.phase == Phase::Idle && view.busy
}

fn pose(view: &View) -> Marks {
    if is_guilty(view) {
        return [guilty(-1.0), guilty(1.0)];
    }
    if is_busy(view) {
        return [-1.0, 1.0].map(|side| Mark {
            x: side * 62.0,
            across: 32.0,
            down: -6.0,
            thick: 46.0,
            ..mood(Mood::Neutral, side)
        });
    }
    if view.phase == Phase::Listening {
        return [-1.0, 1.0].map(|side| Mark { x: side * 86.0, across: 0.0, thick: 100.0, ..mood(Mood::Neutral, side) });
    }
    if view.phase == Phase::Idle && view.muted {
        return [-1.0, 1.0].map(|side| Mark { across: 44.0, down: 0.0, thick: 60.0, ..mood(Mood::Neutral, side) });
    }
    let mood = if view.phase == Phase::Looking { Mood::Neutral } else { view.mood };
    let bored = view.phase == Phase::Idle && view.company == Company::Bored;
    let mood = if bored { Mood::Sleepy } else { mood };
    [self::mood(mood, -1.0), self::mood(mood, 1.0)]
}

fn reading(now: f32) -> (f32, f32) {
    let hop = (now / HOP_SECONDS).floor();
    let line = (hop / HOPS).floor() % LINES;
    ((hop % HOPS) * 50.0 - 100.0, line * 20.0)
}

fn page(view: &View, place: &Place) -> f32 {
    match (place.toward, view.caption.is_empty()) {
        (Some(_), _) => -60.0,
        (None, true) => 80.0,
        (None, false) => 10.0,
    }
}

fn glance(view: &View, now: f32) -> (f32, f32) {
    if is_guilty(view) {
        let peeks = (now / GLANCE_SECONDS) as usize % 3 == 2;
        return if peeks { (0.0, 8.0) } else { (-74.0, 36.0) };
    }
    let turn = (now / GLANCE_SECONDS).floor();
    match view.phase {
        Phase::Idle => ((turn * 2.4).sin() * 62.0, (turn * 1.7).cos() * 26.0),
        Phase::Speaking => ((turn * 2.4).sin() * 22.0, 0.0),
        Phase::Listening => (0.0, 0.0),
        Phase::Thinking | Phase::Looking => (0.0, 0.0),
    }
}

fn at_the_talker(view: &View) -> Option<(f32, f32)> {
    let (left, up) = view.toward.filter(|_| matches!(view.phase, Phase::Listening | Phase::Speaking))?;
    let far = |angle: f32, most: f32| (angle * PER_DEGREE).clamp(-most, most);
    Some((far(left, FARTHEST.0), far(-up, FARTHEST.1)))
}

pub(super) struct Place {
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    pub toward: Option<(f32, f32)>,
}

pub(super) struct Eyes {
    pub accent: Rgb,
    marks: Option<Marks>,
    gaze: (f32, f32),
    guilt: f32,
    next_blink: f32,
    blink_from: f32,
}

impl Eyes {
    pub fn new(accent: Rgb) -> Self {
        Self { accent, marks: None, gaze: (0.0, 0.0), guilt: 0.0, next_blink: 0.0, blink_from: f32::MIN }
    }

    fn open(&mut self, now: f32) -> f32 {
        if now > self.next_blink {
            if self.next_blink > 0.0 {
                self.blink_from = now;
            }
            self.next_blink = now + 2.2 + (now * 7.31).sin().abs() * 3.8;
        }
        let progress = (now - self.blink_from) / 0.2;
        if (0.0..=1.0).contains(&progress) { 1.0 - 0.94 * (progress * PI).sin() } else { 1.0 }
    }

    pub fn draw(&mut self, canvas: &mut Canvas, view: &View, now: f32, place: &Place) {
        let goal = pose(view);
        let marks = self.marks.map_or(goal, |from| {
            let mut index = 0..;
            from.map(|mark| index.next().map_or(mark, |index: usize| mark.toward(goal[index], EASE)))
        });
        self.marks = Some(marks);
        let toward = if is_busy(view) {
            let (across, line) = reading(now);
            (across, line + page(view, place))
        } else {
            place.toward.or_else(|| at_the_talker(view)).unwrap_or_else(|| glance(view, now))
        };
        self.gaze.0 += (toward.0 - self.gaze.0) * EASE;
        self.gaze.1 += (toward.1 - self.gaze.1) * EASE;
        let open = self.open(now);
        let loud = match view.phase {
            Phase::Speaking => view.loudness.clamp(0.0, 1.0),
            Phase::Listening => view.loudness.clamp(0.0, 1.0) / 3.0,
            _ => 0.0,
        };
        self.guilt += (if is_guilty(view) { 1.0 } else { 0.0 } - self.guilt) * EASE;
        let color = if view.mood == Mood::Love && !is_busy(view) && !is_guilty(view) { self.accent } else { WHITE };
        for mark in marks {
            let shape = self.shape(mark, place, loud);
            canvas.bent(&Bent { open: open * (1.0 + 0.3 * loud), ..shape }, color);
            if self.guilt > BARELY {
                canvas.bent(&self.shape(brow(mark, self.guilt), place, loud), color);
            }
        }
    }

    fn shape(&self, mark: Mark, place: &Place, loud: f32) -> Bent {
        let nearer = 1.0 - 0.002 * self.gaze.0 * mark.x.signum();
        Bent {
            x: place.x + (mark.x + self.gaze.0) * place.scale,
            y: place.y + (mark.y + self.gaze.1 - 26.0 * loud) * place.scale,
            across: mark.across * nearer * place.scale,
            down: mark.down * place.scale,
            bend: mark.bend * place.scale,
            thick: mark.thick * nearer * place.scale,
            open: 1.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::face::canvas::SCREEN;

    fn lit(phase: Phase, loudness: f32) -> Vec<(usize, usize)> {
        let mut canvas = Canvas::new(SCREEN, 1.0).unwrap();
        let view = View { phase, loudness, ..View::default() };
        let place = Place { x: 360.0, y: 360.0, scale: 1.0, toward: Some((0.0, 0.0)) };
        Eyes::new(WHITE).draw(&mut canvas, &view, 0.3, &place);
        let pixels: Vec<u32> = canvas.pixels().collect();
        (0..pixels.len()).filter(|at| pixels[*at] == 0x00f0_ece2).map(|at| (at % 720, at / 720)).collect()
    }

    fn columns(lit: &[(usize, usize)]) -> usize {
        let seen = |x: usize| lit.iter().any(|(at, _)| *at == x);
        (1..720).filter(|x| seen(*x) && !seen(x - 1)).count()
    }

    #[test]
    fn he_always_has_two_plain_eyes() {
        assert_eq!((columns(&lit(Phase::Idle, 0.0)), columns(&lit(Phase::Thinking, 0.0))), (2, 2));
    }

    #[test]
    fn he_reads_line_after_line_while_he_works() {
        let hops: Vec<_> = (0..20).map(|hop| reading((hop as f32 + 0.5) * HOP_SECONDS)).collect();
        for line in hops.chunks(5) {
            assert!(line.windows(2).all(|two| two[0].0 < two[1].0 && two[0].1 == two[1].1), "{line:?}");
        }
        let starts: Vec<_> = hops.iter().step_by(5).collect();
        assert!(starts.windows(2).all(|two| two[0].0 == two[1].0 && two[0].1 < two[1].1), "{starts:?}");
    }

    #[test]
    fn his_eyes_are_smaller_and_lower_while_he_reads() {
        let seen = |view: View| {
            let mut canvas = Canvas::new(SCREEN, 1.0).unwrap();
            let (mut eyes, place) = (Eyes::new(WHITE), Place { x: 360.0, y: 290.0, scale: 1.3, toward: None });
            (0..30).for_each(|_| eyes.draw(&mut canvas, &view, 0.3, &place));
            (eyes.marks.unwrap()[1].thick, eyes.gaze.1)
        };
        let awake = seen(View::default());
        for view in [View { phase: Phase::Thinking, ..View::default() }, View { busy: true, ..View::default() }] {
            let reads = seen(view);
            assert!(reads.0 < awake.0 * 0.75 && reads.1 > awake.1 + 40.0, "{reads:?} after {awake:?}");
        }
    }

    #[test]
    fn his_eyes_move_with_his_voice() {
        let top = |loudness: f32| lit(Phase::Speaking, loudness).iter().map(|(_, y)| *y).min().unwrap();
        assert!(top(1.0) + 30 < top(0.0));
    }

    #[test]
    fn his_eyes_go_to_the_talker_while_he_listens_and_speaks() {
        let gaze = |phase: Phase, toward: Option<(f32, f32)>| {
            let mut canvas = Canvas::new(SCREEN, 1.0).unwrap();
            let mut eyes = Eyes::new(WHITE);
            let (view, place) =
                (View { phase, toward, ..View::default() }, Place { x: 360.0, y: 360.0, scale: 1.0, toward: None });
            (0..30).for_each(|_| eyes.draw(&mut canvas, &view, 0.3, &place));
            eyes.gaze
        };
        for phase in [Phase::Listening, Phase::Speaking] {
            let (left, right) = (gaze(phase, Some((25.0, 8.0))), gaze(phase, Some((-25.0, 8.0))));
            assert!(left.0 > 50.0 && right.0 < -50.0 && left.1 < -10.0, "{left:?} and {right:?}");
        }
        for phase in [Phase::Idle, Phase::Thinking] {
            assert_eq!(gaze(phase, Some((25.0, 8.0))), gaze(phase, None));
        }
    }

    #[test]
    fn he_never_jumps_from_one_look_to_another() {
        let mut canvas = Canvas::new(SCREEN, 1.0).unwrap();
        let mut eyes = Eyes::new(WHITE);
        let place = Place { x: 360.0, y: 360.0, scale: 1.0, toward: None };
        let mut last = None::<Marks>;
        for frame in 0..90 {
            let mood = Mood::ALL[frame / 10].1;
            eyes.draw(&mut canvas, &View { mood, ..View::default() }, frame as f32 / 30.0, &place);
            let now = eyes.marks.unwrap();
            let moved = last.map_or(0.0, |last| (last[0].down - now[0].down).abs());
            assert!(moved < 50.0, "jumped {moved} at frame {frame}");
            last = Some(now);
        }
    }
}
