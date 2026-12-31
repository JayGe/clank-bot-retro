use crate::sight::faces::Face;
use crate::sight::net::Turn;
use crate::sight::people::{PLACES, SIDE};
use image::{GrayImage, RgbImage, imageops};
use std::ops::Range;
use std::time::{Duration, Instant};

const EYES_AND_NOSE: Range<usize> = 0..3;
const MOUTH: Part = Part { across: 36..76, down: 80..108 };
const REST: Part = Part { across: 34..78, down: 42..74 };
const LARGE_ENOUGH: f32 = 60.0;
const SHAKE: i32 = 2;
const NEWEST: f32 = 0.25;
const MOVES: f32 = 0.05;
const MOST_IN_ONE_LOOK: f32 = 0.15;
const MORE_THAN_THE_OTHERS: f32 = 2.0;
const SURE_AFTER: usize = 3;
const MISSED_FOR: Duration = Duration::from_secs(1);

struct Part {
    across: Range<i32>,
    down: Range<i32>,
}

impl Part {
    fn difference(&self, now: &GrayImage, before: &GrayImage, (right, low): (i32, i32)) -> f32 {
        let places = self.down.clone().flat_map(|y| self.across.clone().map(move |x| (x, y)));
        let light = |picture: &GrayImage, x: i32, y: i32| f32::from(picture.get_pixel(x as u32, y as u32)[0]);
        let gaps: Vec<f32> = places.map(|(x, y)| light(now, x, y) - light(before, x + right, y + low)).collect();
        let brighter = gaps.iter().sum::<f32>() / gaps.len() as f32;
        gaps.iter().map(|gap| (gap - brighter).abs()).sum::<f32>() / gaps.len() as f32
    }

    fn change(&self, now: &GrayImage, before: &GrayImage) -> f32 {
        let shifts = (-SHAKE..=SHAKE).flat_map(|right| (-SHAKE..=SHAKE).map(move |low| (right, low)));
        shifts.map(|shift| self.difference(now, before, shift)).fold(f32::MAX, f32::min)
    }
}

fn contrast(look: &GrayImage) -> f32 {
    let count = look.as_raw().len() as f32;
    let middle = look.as_raw().iter().map(|light| f32::from(*light)).sum::<f32>() / count;
    look.as_raw().iter().map(|light| (f32::from(*light) - middle).abs()).sum::<f32>() / count
}

struct Person {
    face: Face,
    look: GrayImage,
    talks: f32,
}

impl Person {
    fn new(picture: &RgbImage, face: Face) -> Self {
        let straight = Turn::matching(&face.marks[EYES_AND_NOSE], &PLACES[EYES_AND_NOSE]).cut(picture, SIDE);
        Self { face, look: imageops::grayscale(&straight), talks: 0.0 }
    }

    fn follows(&mut self, before: &Self, voice: bool) {
        let change = |part: &Part| part.change(&self.look, &before.look);
        let moved = (change(&MOUTH) - change(&REST)) / contrast(&self.look).max(1.0);
        let moved = moved.clamp(0.0, MOST_IN_ONE_LOOK);
        self.talks = if voice { before.talks + (moved - before.talks) * NEWEST } else { before.talks };
    }
}

#[derive(Default)]
pub struct Talker {
    people: Vec<Person>,
    seen: Option<Instant>,
    chosen: Option<usize>,
    leading: (Option<usize>, usize),
}

impl Talker {
    pub fn look(&mut self, picture: &RgbImage, faces: &[Face], voice: bool, now: Instant) -> Option<Face> {
        let mut faces: Vec<Face> = faces.iter().filter(|face| face.frame.width >= LARGE_ENOUGH).copied().collect();
        faces.sort_by(|a, b| a.frame.x.total_cmp(&b.frame.x));
        let same = faces.len() == self.people.len();
        if same || self.seen.is_none_or(|seen| now.duration_since(seen) > MISSED_FOR) {
            if !same || faces.len() < 2 {
                *self = Self::default();
            }
            if faces.len() > 1 {
                self.seen = Some(now);
                self.compare(faces.into_iter().map(|face| Person::new(picture, face)).collect(), voice);
            }
        }
        self.chosen.and_then(|chosen| self.people.get(chosen)).map(|person| person.face)
    }

    fn compare(&mut self, mut people: Vec<Person>, voice: bool) {
        people.iter_mut().zip(&self.people).for_each(|(person, before)| person.follows(before, voice));
        self.people = people;
        if !voice {
            return;
        }
        let leader = self.leader();
        let looks = if leader == self.leading.0 { self.leading.1 + 1 } else { 1 };
        self.leading = (leader, looks);
        if leader.is_some() && looks >= SURE_AFTER {
            self.chosen = leader;
        }
    }

    fn leader(&self) -> Option<usize> {
        let mut order: Vec<_> = self.people.iter().map(|person| person.talks).enumerate().collect();
        order.sort_by(|a, b| b.1.total_cmp(&a.1));
        let [(first, most), (_, next), ..] = order[..] else { return None };
        (most >= MOVES && most >= next * MORE_THAN_THE_OTHERS).then_some(first)
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::sight::faces::Faces;
    use crate::sight::faces::tests::saying;
    use image::Rgb;

    const LOOK: Duration = Duration::from_millis(200);

    pub fn pair(look: usize, talks: [bool; 2]) -> RgbImage {
        let mut frame = RgbImage::from_pixel(640, 360, Rgb([110; 3]));
        for (person, talks) in talks.into_iter().enumerate() {
            let open = if talks { [0.0, 9.0, 3.0, 12.0, 6.0][look % 5] } else { 0.0 };
            let sway = ((look * 7 + person * 3) % 5) as i64;
            imageops::replace(&mut frame, &saying(open), 60 + 350 * person as i64 + sway, 100 - sway);
        }
        frame
    }

    struct Room {
        faces: Faces,
        talker: Talker,
        start: Instant,
        looks: usize,
    }

    impl Room {
        fn new() -> Self {
            Self { faces: Faces::new().unwrap(), talker: Talker::default(), start: Instant::now(), looks: 0 }
        }

        fn sees(&mut self, picture: &RgbImage, voice: bool) -> Option<usize> {
            self.looks += 1;
            let faces = self.faces.find(picture).unwrap();
            let found = self.talker.look(picture, &faces, voice, self.start + LOOK * self.looks as u32);
            found.map(|face| usize::from(face.frame.x > 320.0))
        }

        fn hears(&mut self, looks: usize, talks: [bool; 2], voice: bool) -> Vec<Option<usize>> {
            (0..looks).map(|_| self.sees(&pair(self.looks, talks), voice)).collect()
        }
    }

    #[test]
    fn he_finds_the_moving_mouth_and_changes_once_when_the_other_one_answers() {
        let mut room = Room::new();
        assert_eq!(room.hears(10, [false, true], true).last(), Some(&Some(1)));
        let mut answer = room.hears(20, [true, false], true);
        assert_eq!((answer[0], answer.last()), (Some(1), Some(&Some(0))));
        answer.dedup();
        assert_eq!(answer.len(), 2, "he flicked between them");
    }

    #[test]
    fn without_a_voice_or_a_clear_difference_he_chooses_nobody() {
        for (talks, voice) in [([false, true], false), ([true, true], true), ([false, false], true)] {
            assert!(Room::new().hears(15, talks, voice).iter().all(Option::is_none), "{talks:?} {voice}");
        }
    }

    #[test]
    fn he_stays_with_the_talker_through_silence_and_a_missed_face_but_not_once_alone() {
        let mut room = Room::new();
        room.hears(10, [false, true], true);
        assert!(room.hears(10, [false, false], false).iter().all(|found| *found == Some(1)));
        let mut alone = pair(0, [false; 2]);
        imageops::replace(&mut alone, &RgbImage::from_pixel(320, 360, Rgb([110; 3])), 320, 0);
        assert_eq!(room.sees(&alone, true), Some(1));
        let later: Vec<_> = (0..8).map(|_| room.sees(&alone, true)).collect();
        assert_eq!(later.last(), Some(&None));
    }
}
