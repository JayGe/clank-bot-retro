use super::*;
use crate::face::acts::ACTS;
use crate::face::marks::Marks;
use crate::faults::Step;
use crate::state::{Card, Sender};

struct Day {
    stage: Stage,
    now: f64,
}

impl Day {
    fn new() -> Self {
        Self { stage: Stage::new(true), now: 100.0 }
    }

    fn sees(&mut self, view: &View) -> Option<&'static str> {
        self.now += 1.0 / 30.0;
        self.stage.look(view, self.now);
        self.plays()
    }

    fn plays(&self) -> Option<&'static str> {
        self.stage.playing.as_ref().map(|playing| playing.act.name)
    }

    fn passes(&mut self, view: &View, seconds: f64) -> Vec<(f64, &'static str)> {
        let (mut last, mut seen) = (self.plays(), Vec::new());
        for _ in 0..(seconds * 4.0) as usize {
            self.now += 0.25;
            self.stage.look(view, self.now);
            let plays = self.plays();
            if let Some(name) = plays.filter(|_| plays != last) {
                seen.push((self.now, name));
            }
            last = plays;
        }
        seen
    }
}

fn bored() -> View {
    View { company: Company::Bored, watching: true, clock: "15:20".into(), ..View::default() }
}

fn here() -> View {
    View { company: Company::Here, ..bored() }
}

fn speaks(mood: Mood) -> View {
    View { phase: Phase::Speaking, mood, caption: "Well.".into(), ..View::default() }
}

fn real_events(before: &View) -> Vec<(&'static str, View)> {
    let card = Some(Card { title: "Tea".into(), text: String::new(), from: Sender::Clank });
    let phase = |phase: Phase| View { phase, trick: None, ..before.clone() };
    vec![
        ("his name or a touch", phase(Phase::Listening)),
        ("a visitor", phase(Phase::Thinking)),
        ("a message or a timer", View { card, ..before.clone() }),
        ("mute", View { muted: true, ..before.clone() }),
        ("a fault", View { guilt: Some(Step::Thinking), ..before.clone() }),
        ("sleep", View { rest: Rest::Asked, ..before.clone() }),
    ]
}

#[test]
fn four_moods_play_once_when_he_starts_to_speak_and_end_with_his_words() {
    let named =
        [(Mood::Doubtful, "Doubtful"), (Mood::Playful, "Wink"), (Mood::Amused, "Laugh"), (Mood::Relieved, "Phew")];
    for (mood, name) in named {
        let mut day = Day::new();
        assert_eq!(day.sees(&View::default()), None);
        assert_eq!(day.sees(&speaks(mood)), Some(name));
        assert!(day.passes(&speaks(mood), 30.0).is_empty(), "{name} plays twice in one answer");
        assert_eq!(day.sees(&View { mood, ..View::default() }), None, "{name} goes on after his words");
    }
    let mut day = Day::new();
    assert_eq!((day.sees(&speaks(Mood::Happy)), day.sees(&speaks(Mood::Playful))), (None, Some("Wink")));
    assert_eq!(day.sees(&speaks(Mood::Sad)), None);
}

#[test]
fn he_nods_when_he_has_heard_something_but_not_beside_a_card() {
    let phase = |phase: Phase| View { phase, ..View::default() };
    let mut day = Day::new();
    day.sees(&phase(Phase::Listening));
    assert_eq!(day.sees(&phase(Phase::Thinking)), Some("Got it"));
    assert_eq!(day.sees(&speaks(Mood::Happy)), None);
    let card = Some(Card { title: "Tea".into(), text: String::new(), from: Sender::Bot });
    day.sees(&phase(Phase::Listening));
    assert_eq!(day.sees(&View { card, ..phase(Phase::Thinking) }), None);
    day.sees(&phase(Phase::Looking));
    assert_eq!(day.sees(&phase(Phase::Thinking)), None);
}

#[test]
fn left_alone_he_nods_off_and_then_plays_now_and_then() {
    let mut day = Day::new();
    assert!(day.passes(&View { company: Company::Alone, ..bored() }, 3000.0).is_empty());
    let began = day.now;
    let seen = day.passes(&bored(), 36000.0);
    assert!(seen[0].1 == "Nodding off" && seen[0].0 - began < 1.0);
    assert_eq!(seen.iter().filter(|(_, name)| *name == "Nodding off").count(), 1);
    for two in seen.windows(2) {
        let (gap, most) = (two[1].0 - two[0].0, if two[1].0 - began < LONG_ALONE { 320.0 } else { 1220.0 });
        assert!(two[0].1 != two[1].1 && gap > 185.0 && gap < most, "{two:?}");
    }
    let after = seen.iter().filter(|(at, _)| at - began > LONG_ALONE + 1200.0).count();
    assert!((25..50).contains(&after), "{after} in nine hours");
    for game in GAMES.iter().filter(|game| game.name != KEEP_UP.name) {
        assert!(seen.iter().any(|(_, name)| *name == game.name), "{} never comes", game.name);
    }
}

#[test]
fn a_new_absence_opens_with_nodding_off_and_a_talk_from_afar_does_not() {
    let mut day = Day::new();
    assert_eq!(day.sees(&bored()), Some("Nodding off"));
    day.passes(&View { phase: Phase::Listening, ..bored() }, 60.0);
    assert!(day.passes(&bored(), 175.0).is_empty(), "no quiet after a talk");
    assert_eq!(day.passes(&bored(), 130.0).len(), 1);
    day.passes(&here(), 60.0);
    assert_eq!(day.sees(&bored()), Some("Nodding off"));
}

#[test]
fn the_ball_on_his_head_comes_at_most_twice_a_day() {
    let mut day = Day::new();
    day.stage.roll = || 0.0;
    let seen = day.passes(&bored(), 86400.0);
    assert_eq!(seen.iter().filter(|(_, name)| *name == "Keep-up").count(), 2);
}

#[test]
fn he_never_plays_when_someone_is_here_or_he_cannot_know() {
    for company in [Company::Unknown, Company::Here, Company::Alone] {
        assert!(Day::new().passes(&View { company, ..bored() }, 7200.0).is_empty(), "{company:?}");
    }
    for (what, view) in real_events(&bored()) {
        let seen = Day::new().passes(&view, 7200.0);
        assert!(seen.is_empty(), "he plays during {what}: {seen:?}");
    }
    for view in [View { caption: "Hi".into(), ..bored() }, View { staff: "Finance is working".into(), ..bored() }] {
        assert!(Day::new().passes(&view, 7200.0).is_empty());
    }
    let mut calm = Day::new();
    calm.stage.lively = false;
    let view = View { clock: "11:11".into(), ..bored() };
    assert!(calm.passes(&view, 7200.0).is_empty(), "he plays although he may not be lively");
}

#[test]
fn every_real_event_ends_every_act_in_the_same_frame() {
    let eleven = View { clock: "11:11".into(), ..View::default() };
    let trick = |trick: Trick| View { trick: Some(trick), ..View::default() };
    let mut starts = vec![(View::default(), bored()), (View::default(), eleven), (bored(), here())];
    starts.push((View { rest: Rest::Night, ..View::default() }, View::default()));
    starts.extend(
        [Trick::Faces, Trick::Staring, Trick::Game, Trick::Pong, Trick::Corner]
            .map(|one| (View::default(), trick(one))),
    );
    starts.extend([Trick::Toss, Trick::Landed { heads: true }].map(|one| (View::default(), trick(one))));
    for (before, during) in starts {
        for (what, view) in real_events(&during) {
            let mut day = Day::new();
            day.sees(&before);
            let plays = day.sees(&during);
            assert!(plays.is_some(), "nothing plays in {during:?}");
            assert_eq!(day.sees(&view), None, "{plays:?} goes on after {what}");
        }
    }
    for game in GAMES {
        let mut day = Day::new();
        day.sees(&bored());
        day.stage.playing = Some(Playing { act: game, from: day.now, pick: 0.0, fits: is_left_alone });
        assert_eq!(day.sees(&bored()), Some(game.name));
        assert_eq!(day.sees(&View { phase: Phase::Listening, ..bored() }), None);
    }
}

#[test]
fn someone_who_comes_back_catches_him_playing_or_wakes_him() {
    let mut day = Day::new();
    day.sees(&bored());
    assert_eq!(day.sees(&here()), Some("Caught playing"));
    day.passes(&bored(), 30.0);
    assert_eq!(day.plays(), None);
    assert_eq!(day.sees(&here()), Some("Double take"));
    day.passes(&bored(), 30.0);
    assert_eq!(day.sees(&View { phase: Phase::Speaking, ..here() }), None, "the greeting waits");
    assert_eq!(day.sees(&here()), None);
}

#[test]
fn he_stretches_when_the_night_is_over_and_not_when_someone_wakes_him() {
    let asleep = |rest: Rest| View { rest, ..View::default() };
    let wakes = |from: Rest, view: &View| {
        let mut day = Day::new();
        day.sees(&asleep(from));
        day.sees(view)
    };
    assert_eq!(wakes(Rest::Night, &View::default()), Some("Morning stretch"));
    assert_eq!(wakes(Rest::Asked, &View::default()), None);
    for (what, view) in real_events(&View::default()) {
        assert_eq!(wakes(Rest::Night, &view), None, "he stretches during {what}");
    }
}

#[test]
fn at_eleven_eleven_he_is_the_time_once_a_day_on_both_clocks() {
    let at = |clock: &str| View { clock: clock.into(), company: Company::Here, ..View::default() };
    for clock in ["11:10", "11:12 AM", "23:11", "1:11 PM", "11:01"] {
        assert_eq!(Day::new().sees(&at(clock)), None, "{clock}");
    }
    let mut day = Day::new();
    assert!(day.passes(&View { mood: Mood::Happy, ..at("11:11") }, 60.0).is_empty());
    for morning in 0..3 {
        assert_eq!(day.passes(&at("11:11 AM"), 60.0).len(), 1, "morning {morning}");
        day.passes(&at("5:00 PM"), 43140.0);
        assert!(day.passes(&at("11:11 PM"), 60.0).is_empty(), "twice on day {morning}");
        day.passes(&at("5:00 AM"), 43140.0);
    }
}

#[test]
fn the_coin_turns_until_the_result_is_known_and_shows_that_one() {
    let shown = |heads: bool| -> Marks {
        let mut day = Day::new();
        let toss = View { trick: Some(Trick::Toss), ..speaks(Mood::Neutral) };
        day.sees(&View::default());
        assert_eq!(day.sees(&toss), Some("Heads or tails"));
        assert!(day.passes(&toss, 12.0).is_empty() && day.plays() == Some("Heads or tails"));
        let landed = View { trick: Some(Trick::Landed { heads }), ..toss };
        day.sees(&landed);
        day.now += 0.5;
        let look = day.stage.look(&View { phase: Phase::Idle, ..landed.clone() }, day.now).unwrap();
        assert!(day.passes(&landed, 5.0).is_empty() && day.plays().is_none(), "it never ends");
        look.marks
    };
    let (heads, tails) = (shown(true)[1], shown(false)[1]);
    assert!(heads.across < 1.0 && heads.thick > 100.0 && tails.across > 100.0 && tails.thick < 40.0);
}

#[test]
fn a_poke_is_answered_only_while_he_waits_and_a_touch_ends_any_act() {
    let mut day = Day::new();
    day.sees(&bored());
    day.stage.touched(None, day.now);
    assert_eq!(day.sees(&bored()), None);
    day.stage.touched(Some(1.0), day.now);
    assert_eq!(day.sees(&bored()), Some("Boop"));
    assert_eq!(day.sees(&View { phase: Phase::Listening, ..View::default() }), Some("Boop"));
    for (what, view) in real_events(&View::default()) {
        let mut day = Day::new();
        day.sees(&view);
        day.stage.touched(Some(0.0), day.now);
        assert_eq!(day.sees(&view), None, "a poke during {what}");
    }
}

#[test]
fn every_act_has_its_own_name() {
    let mut names: Vec<_> = ACTS.iter().map(|act| act.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), ACTS.len());
}

#[test]
fn a_face_nobody_looked_at_for_a_while_starts_afresh() {
    let asleep = View { rest: Rest::Night, ..View::default() };
    let listens = View { phase: Phase::Listening, ..View::default() };
    let thinks = View { phase: Phase::Thinking, ..View::default() };
    for (before, after) in [(asleep, View::default()), (bored(), here()), (listens, thinks)] {
        let mut day = Day::new();
        day.sees(&before);
        day.now += 8.0 * 3600.0;
        assert_eq!(day.sees(&after), None, "{before:?}");
    }
}

#[test]
fn a_trick_goes_on_when_someone_comes_into_view() {
    let stares = |view: View| View { trick: Some(Trick::Staring), ..view };
    let mut day = Day::new();
    day.sees(&bored());
    assert_eq!(day.sees(&stares(bored())), Some("Staring contest"));
    assert_eq!(day.sees(&stares(here())), Some("Staring contest"));
}

#[test]
fn the_two_games_people_ask_for_by_name_are_the_ones_he_plays() {
    for (trick, name) in [(Trick::Pong, "Pong"), (Trick::Corner, "Corner")] {
        let mut day = Day::new();
        day.sees(&here());
        assert_eq!(day.sees(&View { trick: Some(trick), ..here() }), Some(name));
    }
}
