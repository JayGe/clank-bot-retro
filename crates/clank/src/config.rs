use clank_motion::Fit;
use jiff::civil::Time;
use std::path::{Path, PathBuf};

pub const HOME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

#[derive(Clone, PartialEq, Eq)]
pub struct Key(String);

impl Key {
    pub fn new(words: impl Into<String>) -> Self {
        Self(words.into())
    }

    pub fn reveal(&self) -> &str {
        &self.0
    }

    pub fn bearer(&self) -> String {
        format!("Bearer {}", self.0)
    }
}

impl std::fmt::Debug for Key {
    fn fmt(&self, out: &mut std::fmt::Formatter) -> std::fmt::Result {
        out.write_str("a hidden key")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    Grok,
    OpenAi,
    Claude,
    Demo,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BotLink {
    pub name: String,
    pub url: String,
    pub key: Key,
}

#[derive(Default)]
pub struct Settings(Vec<(String, String)>);

impl Settings {
    pub fn parse(text: &str) -> Self {
        let pairs = text.lines().filter(|line| !line.trim_start().starts_with('#'));
        Self(
            pairs
                .filter_map(|line| line.split_once('='))
                .map(|(name, value)| (name.trim().into(), value.trim().trim_matches(['"', '\'']).into()))
                .collect(),
        )
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        let found = self.0.iter().rev().find(|(key, _)| key == name);
        found.map(|(_, value)| value.as_str()).filter(|value| !value.is_empty())
    }

    fn bots(&self) -> Vec<BotLink> {
        let named = self.0.iter().filter_map(|(name, url)| {
            let middle = name.strip_prefix("GROK_BOT_")?.strip_suffix("_URL")?;
            let key = self.get(&format!("GROK_BOT_{middle}_KEY"))?;
            let name = match middle {
                "WEBHOOK" => "grok bot".into(),
                other => other.to_lowercase().replace('_', " "),
            };
            (!url.is_empty()).then(|| BotLink { name, url: url.clone(), key: Key::new(key) })
        });
        named.collect()
    }
}

#[derive(Clone, Debug)]
pub struct Config {
    pub home: PathBuf,
    pub provider: Provider,
    pub model: Option<String>,
    pub grok_key: Option<Key>,
    pub openai_key: Option<Key>,
    pub claude_key: Option<Key>,
    pub bots: Vec<BotLink>,
    pub character: String,
    pub voice: Option<String>,
    pub whisper: String,
    pub port: u16,
    pub link_port: u16,
    pub rivals: bool,
    pub wake: bool,
    pub chat: bool,
    pub follow: bool,
    pub quiet: Option<(Time, Time)>,
    pub screen_flipped: bool,
    pub camera_flipped: bool,
    pub motors_port: Option<String>,
    pub neck: Fit,
}

fn hours(words: &str) -> Option<(Time, Time)> {
    let (from, to) = words.split_once('-')?;
    Some((from.trim().parse().ok()?, to.trim().parse().ok()?))
}

impl Config {
    pub fn load(home: &Path) -> Self {
        let mut settings = Settings::parse(&std::fs::read_to_string(home.join(".env")).unwrap_or_default());
        settings.0.extend(std::env::vars().filter(|(_, value)| !value.is_empty()));
        Self::from_settings(home, &settings)
    }

    pub fn from_settings(home: &Path, settings: &Settings) -> Self {
        let owned = |name: &str| settings.get(name).map(str::to_owned);
        let key = |name: &str| settings.get(name).map(Key::new);
        let port = |name: &str, usual| settings.get(name).and_then(|value| value.parse().ok()).unwrap_or(usual);
        let (grok_key, openai_key, claude_key) = (key("XAI_API_KEY"), key("OPENAI_API_KEY"), key("ANTHROPIC_API_KEY"));
        let on = |name: &str, usual: bool| settings.get(name).map_or(usual, |value| value.eq_ignore_ascii_case("on"));
        let degrees = |name: &str| settings.get(name).and_then(|value| value.parse().ok()).unwrap_or(0.0);
        let on_the_robot = cfg!(target_os = "linux");
        let wanted = settings.get("CLANK_AI").unwrap_or("grok").to_lowercase();
        let provider = match wanted.as_str() {
            "grok" if grok_key.is_some() => Provider::Grok,
            "openai" if openai_key.is_some() => Provider::OpenAi,
            "claude" if claude_key.is_some() => Provider::Claude,
            _ => Provider::Demo,
        };
        Self {
            home: home.into(),
            provider,
            model: owned("CLANK_MODEL"),
            grok_key,
            openai_key,
            claude_key,
            bots: settings.bots(),
            character: owned("CLANK_CHARACTER").unwrap_or_else(|| "clank".into()),
            voice: owned("CLANK_VOICE"),
            whisper: owned("CLANK_WHISPER").unwrap_or_else(|| "base.en".into()),
            port: port("CLANK_PORT", 8765),
            link_port: port("CLANK_LINK_PORT", 8766),
            rivals: on("CLANK_RIVALS", true),
            wake: on("CLANK_WAKE", true),
            chat: on("CLANK_CHAT", true),
            follow: on("CLANK_FOLLOW", on_the_robot),
            quiet: settings.get("CLANK_QUIET").and_then(hours),
            screen_flipped: on("CLANK_SCREEN_FLIPPED", on_the_robot),
            camera_flipped: on("CLANK_CAMERA_FLIPPED", false),
            motors_port: owned("CLANK_MOTORS_PORT"),
            neck: Fit {
                pan_zero: degrees("CLANK_PAN_ZERO"),
                tilt_zero: degrees("CLANK_TILT_ZERO"),
                pan_backwards: on("CLANK_PAN_BACKWARDS", false),
                tilt_backwards: on("CLANK_TILT_BACKWARDS", false),
            },
        }
    }

    pub fn data(&self, name: &str) -> PathBuf {
        self.home.join("data").join(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(text: &str) -> Config {
        Config::from_settings(Path::new("."), &Settings::parse(text))
    }

    #[test]
    fn no_key_means_demo() {
        assert_eq!(config("CLANK_AI=grok\nXAI_API_KEY=\n").provider, Provider::Demo);
        assert_eq!(config("CLANK_AI=grok\nXAI_API_KEY=\"abc\"\n").provider, Provider::Grok);
        assert_eq!(config("# XAI_API_KEY=abc\n").provider, Provider::Demo);
    }

    #[test]
    fn keys_cannot_be_printed_by_accident() {
        let set = config("XAI_API_KEY=very-secret\nGROK_BOT_INBOX_URL=https://x\nGROK_BOT_INBOX_KEY=also-secret\n");
        assert!(set.grok_key.as_ref().is_some_and(|key| key.reveal() == "very-secret"));
        assert!(!format!("{set:?}").contains("secret"));
    }

    #[test]
    fn the_neck_and_switches_read_plain_words() {
        let set = config("CLANK_PAN_ZERO=-3.5\nCLANK_TILT_BACKWARDS=ON\nCLANK_FOLLOW=off\nCLANK_RIVALS=Off\n");
        assert_eq!(set.neck, Fit { pan_zero: -3.5, tilt_backwards: true, ..Fit::default() });
        assert!(!set.follow && !set.rivals && config("").rivals);
    }

    #[test]
    fn only_complete_bots_are_connected_in_order() {
        let found = config(
            "GROK_BOT_WEBHOOK_URL=\nGROK_BOT_WEBHOOK_KEY=\nGROK_BOT_MY_INBOX_URL=u\nGROK_BOT_MY_INBOX_KEY=k\nGROK_BOT_FINANCE_URL=v\nGROK_BOT_FINANCE_KEY=l\nGROK_BOT_LOST_URL=w\n",
        );
        let names: Vec<_> = found.bots.iter().map(|bot| bot.name.as_str()).collect();
        assert_eq!(names, ["my inbox", "finance"]);
    }
}
