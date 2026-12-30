use crate::face::acts::{
    Act, BOOP, CAUGHT_PLAYING, DOUBLE_TAKE, DOUBTFUL, ELEVEN_ELEVEN, GAMES, GOT_IT, HEADS_OR_TAILS, KAOMOJI, KEEP_UP,
    Kind, LANDS, LAUGH, MORNING_STRETCH, NODDING_OFF, PHEW, STARING_CONTEST, WINK,
};
use crate::face::marks::Look;
use crate::state::{Company, Mood, Phase, Rest, Trick, View};
use crate::store::random;

const QUIET: (f32, f32) = (180.0, 300.0);
const LONG_ALONE: f64 = 2700.0;
const LONG_ALONE_SLOWS: f64 = 4.0;
const HALF_A_DAY: f64 = 12.5 * 3600.0;

type Fits = fn(&View) -> bool;

struct Playing {
    act: &'static Act,
    from: f64,
    pick: f32,
    fits: Fits,
}

#[derive(Clone, Copy, Default)]
struct Moment {
    phase: Phase,
    mood: Mood,
    rest: Rest,
    company: Company,
    trick: Option<Trick>,
}

struct Absence {
    since: f64,
    quiet_for: f64,
}

pub(super) struct Stage {
    pub lively: bool,
    roll: fn() -> f32,
    by_hand: bool,
    playing: Option<Playing>,
    before: Moment,
    waits: bool,
    absence: Option<Absence>,
    quiet_since: f64,
    last_game: Option<&'static str>,
    keeps_up_from: f64,
    eleven_from: f64,
}

fn is_open(view: &View) -> bool {
    let covered = view.card.is_some() || view.photo.is_some() || view.guilt.is_some();
    view.rest == Rest::Awake && !view.muted && !covered
}

fn is_free(view: &View) -> bool {
    let quiet = view.caption.is_empty() && view.staff.is_empty() && !view.busy;
    is_open(view) && view.phase == Phase::Idle && quiet
}

fn is_left_alone(view: &View) -> bool {
    is_free(view) && view.company == Company::Bored
}

fn performs(view: &View) -> bool {
    is_open(view) && view.trick.is_some() && matches!(view.phase, Phase::Idle | Phase::Speaking)
}

fn says(view: &View, mood: Mood) -> bool {
    view.phase == Phase::Speaking && view.mood == mood
}

fn expression(mood: Mood) -> Option<(&'static Act, Fits)> {
    Some(match mood {
        Mood::Doubtful => (&DOUBTFUL, |view| says(view, Mood::Doubtful)),
        Mood::Playful => (&WINK, |view| says(view, Mood::Playful)),
        Mood::Amused => (&LAUGH, |view| says(view, Mood::Amused)),
        Mood::Relieved => (&PHEW, |view| says(view, Mood::Relieved)),
        _ => return None,
    })
}

impl Stage {
    pub fn new(lively: bool) -> Self {
        Self {
            lively,
            roll: || random().unwrap_or_default(),
            by_hand: false,
            playing: None,
            before: Moment::default(),
            waits: false,
            absence: None,
            quiet_since: 0.0,
            last_game: None,
            keeps_up_from: 0.0,
            eleven_from: 0.0,
        }
    }

    pub fn play_by_hand(&mut self, act: Option<(&'static Act, f32)>, now: f64) {
        self.by_hand = true;
        self.playing = act.map(|(act, pick)| Playing { act, from: now, pick, fits: |_| true });
    }

    pub fn touched(&mut self, eye: Option<f32>, now: f64) {
        if self.waits {
            let fits = |view: &View| is_open(view) && matches!(view.phase, Phase::Idle | Phase::Listening);
            self.playing = eye.map(|pick| Playing { act: &BOOP, from: now, pick, fits });
        }
    }

    pub fn look(&mut self, view: &View, now: f64) -> Option<Look> {
        if !self.by_hand {
            self.direct(view, now);
        }
        let playing = self.playing.as_ref()?;
        let look = (playing.act.look)((now - playing.from) as f32, playing.pick);
        if look.is_none() {
            self.playing = None;
        }
        look
    }

    fn direct(&mut self, view: &View, now: f64) {
        let View { phase, mood, rest, company, trick, .. } = *view;
        let before = std::mem::replace(&mut self.before, Moment { phase, mood, rest, company, trick });
        self.waits = is_open(view) && phase == Phase::Idle;
        self.absence.take_if(|_| company != Company::Bored);
        let was_playing = self.playing.as_ref().is_some_and(|playing| playing.act.kind == Kind::Bored);
        self.playing.take_if(|playing| !(playing.fits)(view));
        if let Some(cue) = self.cue(&before, view, was_playing, now) {
            self.playing = Some(cue);
        }
        if let Some(playing) = &mut self.playing
            && trick == Some(Trick::Toss)
            && now - playing.from >= f64::from(LANDS)
        {
            playing.from = now;
        }
        if self.playing.is_some() || !is_free(view) {
            self.quiet_since = now;
        }
    }

    fn cue(&mut self, before: &Moment, view: &View, was_playing: bool, now: f64) -> Option<Playing> {
        let play = |act, fits: Fits| Some(Playing { act, from: now, pick: 0.0, fits });
        if view.trick != before.trick && performs(view) {
            return self.trick(view.trick?, now);
        }
        let started = view.phase != before.phase;
        if view.phase == Phase::Speaking && (started || view.mood != before.mood) {
            return expression(view.mood).and_then(|(act, fits)| play(act, fits));
        }
        if started && before.phase == Phase::Listening && view.phase == Phase::Thinking && is_open(view) {
            return play(&GOT_IT, |view| is_open(view) && view.phase == Phase::Thinking);
        }
        if !is_free(view) {
            return None;
        }
        if before.rest == Rest::Night {
            return play(&MORNING_STRETCH, is_free);
        }
        if before.company == Company::Bored && view.company == Company::Here {
            return play(if was_playing { &CAUGHT_PLAYING } else { &DOUBLE_TAKE }, is_free);
        }
        if !self.lively || self.playing.is_some() {
            return None;
        }
        if view.clock.starts_with("11:11") && view.mood == Mood::Neutral && now >= self.eleven_from {
            self.eleven_from = now + HALF_A_DAY;
            return play(&ELEVEN_ELEVEN, is_free);
        }
        if is_left_alone(view) { self.pass_the_time(now) } else { None }
    }

    fn pass_the_time(&mut self, now: f64) -> Option<Playing> {
        let quiet_for = f64::from(QUIET.0 + (QUIET.1 - QUIET.0) * (self.roll)());
        let Some(absence) = &mut self.absence else {
            self.absence = Some(Absence { since: now, quiet_for });
            return Some(Playing { act: &NODDING_OFF, from: now, pick: 0.0, fits: is_left_alone });
        };
        let slower = if now - absence.since > LONG_ALONE { LONG_ALONE_SLOWS } else { 1.0 };
        if now - self.quiet_since < absence.quiet_for * slower {
            return None;
        }
        absence.quiet_for = quiet_for;
        self.game(now, is_left_alone)
    }

    fn game(&mut self, now: f64, fits: Fits) -> Option<Playing> {
        let may =
            |act: &Act| Some(act.name) != self.last_game && (act.name != KEEP_UP.name || now >= self.keeps_up_from);
        let games: Vec<&'static Act> = GAMES.into_iter().filter(|act| may(act)).collect();
        let act = *games.get(((self.roll)() * games.len() as f32) as usize)?;
        self.last_game = Some(act.name);
        if act.name == KEEP_UP.name {
            self.keeps_up_from = now + HALF_A_DAY;
        }
        Some(Playing { act, from: now, pick: (self.roll)(), fits })
    }

    fn trick(&mut self, trick: Trick, now: f64) -> Option<Playing> {
        let (act, from, pick) = match trick {
            Trick::Game => return self.game(now, performs),
            Trick::Faces => (&KAOMOJI, now, 0.0),
            Trick::Staring => (&STARING_CONTEST, now, (self.roll)()),
            Trick::Toss => (&HEADS_OR_TAILS, now, 0.0),
            Trick::Landed { heads } => (&HEADS_OR_TAILS, now - f64::from(LANDS), if heads { 0.0 } else { 1.0 }),
        };
        Some(Playing { act, from, pick, fits: performs })
    }
}

#[cfg(test)]
mod tests {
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
        starts.extend([Trick::Faces, Trick::Staring, Trick::Game].map(|one| (View::default(), trick(one))));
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
}
