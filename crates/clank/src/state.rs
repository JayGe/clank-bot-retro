use std::sync::Arc;
use tiny_skia::Pixmap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    Listening,
    Thinking,
    Looking,
    Speaking,
}

impl Phase {
    pub fn word(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Listening => "listening",
            Self::Thinking => "thinking",
            Self::Looking => "looking",
            Self::Speaking => "speaking",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mood {
    #[default]
    Neutral,
    Happy,
    Curious,
    Surprised,
    Sleepy,
    Sad,
    Love,
    Smug,
    Offended,
}

impl Mood {
    pub const ALL: [(&'static str, Mood); 9] = [
        ("neutral", Mood::Neutral),
        ("happy", Mood::Happy),
        ("curious", Mood::Curious),
        ("surprised", Mood::Surprised),
        ("sleepy", Mood::Sleepy),
        ("sad", Mood::Sad),
        ("love", Mood::Love),
        ("smug", Mood::Smug),
        ("offended", Mood::Offended),
    ];

    pub fn named(word: &str) -> Option<Self> {
        Self::ALL.iter().find(|(name, _)| *name == word).map(|(_, mood)| *mood)
    }

    pub fn word(self) -> &'static str {
        Self::ALL.iter().find(|(_, mood)| *mood == self).map_or("neutral", |(name, _)| name)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Rest {
    #[default]
    Awake,
    Asked,
    Night,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Company {
    #[default]
    Unknown,
    Here,
    Alone,
    Bored,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sender {
    Bot,
    App,
    Clank,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub title: String,
    pub text: String,
    pub from: Sender,
}

#[derive(Clone, Debug, Default)]
pub struct View {
    pub phase: Phase,
    pub mood: Mood,
    pub caption: String,
    pub loudness: f32,
    pub photo: Option<Arc<Pixmap>>,
    pub card: Option<Card>,
    pub muted: bool,
    pub watching: bool,
    pub company: Company,
    pub still: bool,
    pub staff: String,
    pub line: Option<String>,
    pub wake: Option<String>,
    pub rest: Rest,
    pub clock: String,
    pub weather: String,
    /// What the retro tube should be doing: showing the face, hiding, snow.
    pub effect: crate::face::retro::Effect,
}
