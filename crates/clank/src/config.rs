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
    Own,
    Demo,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnAi {
    pub name: String,
    pub url: String,
    pub model: String,
    pub key: Option<Key>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BotLink {
    pub name: String,
    pub url: String,
    pub key: Key,
    pub owner: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HouseLink {
    pub url: String,
    pub key: Key,
    pub devices: Vec<String>,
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

    fn house(&self) -> Option<HouseLink> {
        let devices = self.get("CLANK_HOUSE_DEVICES")?.split(',').map(|device| device.trim().to_owned()).collect();
        Some(HouseLink {
            url: self.get("CLANK_HOUSE_URL")?.into(),
            key: Key::new(self.get("CLANK_HOUSE_KEY")?),
            devices,
        })
    }

    fn bots(&self) -> Vec<BotLink> {
        let named = self.0.iter().filter_map(|(name, url)| {
            let middle = name.strip_prefix("GROK_BOT_")?.strip_suffix("_URL")?;
            let key = self.get(&format!("GROK_BOT_{middle}_KEY"))?;
            let owner = self.get(&format!("GROK_BOT_{middle}_OWNER")).map(str::to_owned);
            let name = match middle {
                "WEBHOOK" => "grok bot".into(),
                other => other.to_lowercase().replace('_', " "),
            };
            (!url.is_empty()).then(|| BotLink { name, url: url.clone(), key: Key::new(key), owner })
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
    pub own: Option<OwnAi>,
    pub bots: Vec<BotLink>,
    pub house: Option<HouseLink>,
    pub phone_screen: bool,
    pub phone_port: u16,
    pub character: String,
    pub voice: Option<String>,
    pub whisper: String,
    pub port: u16,
    pub link_port: u16,
    pub rivals: bool,
    pub wake: bool,
    pub chat: bool,
    pub follow: bool,
    pub notice: bool,
    pub lively: bool,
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
        let own = settings.get("CLANK_OWN_URL").zip(settings.get("CLANK_OWN_MODEL")).map(|(url, model)| OwnAi {
            name: settings.get("CLANK_OWN_NAME").unwrap_or("my own AI").into(),
            url: url.into(),
            model: model.into(),
            key: key("CLANK_OWN_KEY"),
        });
        let ready = [
            ("grok", Provider::Grok, grok_key.is_some()),
            ("openai", Provider::OpenAi, openai_key.is_some()),
            ("claude", Provider::Claude, claude_key.is_some()),
            ("own", Provider::Own, own.is_some()),
            ("demo", Provider::Demo, true),
        ];
        let wanted = if wanted == "chatgpt" { "openai".into() } else { wanted };
        let chosen = ready.iter().find(|(name, _, ready)| *ready && *name == wanted);
        let provider = chosen.or_else(|| ready.iter().find(|(_, _, ready)| *ready)).map_or(Provider::Demo, |one| one.1);
        Self {
            home: home.into(),
            provider,
            model: owned("CLANK_MODEL"),
            grok_key,
            openai_key,
            claude_key,
            own,
            bots: settings.bots(),
            house: settings.house(),
            phone_screen: on("CLANK_PHONE_SCREEN", false),
            phone_port: port("CLANK_PHONE_PORT", 8767),
            character: owned("CLANK_CHARACTER").unwrap_or_else(|| "clank".into()),
            voice: owned("CLANK_VOICE"),
            whisper: owned("CLANK_WHISPER").unwrap_or_else(|| "base.en-q8_0".into()),
            port: port("CLANK_PORT", 8765),
            link_port: port("CLANK_LINK_PORT", 8766),
            rivals: on("CLANK_RIVALS", true),
            wake: on("CLANK_WAKE", true),
            chat: on("CLANK_CHAT", true),
            follow: on("CLANK_FOLLOW", on_the_robot),
            notice: on("CLANK_NOTICE", on_the_robot),
            lively: on("CLANK_LIVELY", true),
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

    pub fn ai_name(&self, provider: Provider) -> String {
        match provider {
            Provider::Grok => "Grok".into(),
            Provider::OpenAi => "ChatGPT".into(),
            Provider::Claude => "Claude".into(),
            Provider::Own => self.own.as_ref().map(|own| own.name.clone()).unwrap_or_default(),
            Provider::Demo => "Demo".into(),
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
        assert_eq!(config("CLANK_AI=demo\nXAI_API_KEY=abc\n").provider, Provider::Demo);
    }

    #[test]
    fn any_one_key_is_enough() {
        for (key, provider) in [
            ("OPENAI_API_KEY=k", Provider::OpenAi),
            ("ANTHROPIC_API_KEY=k", Provider::Claude),
            ("CLANK_OWN_URL=http://localhost:11434/v1\nCLANK_OWN_MODEL=llama", Provider::Own),
        ] {
            assert_eq!(config(key).provider, provider);
            assert_eq!(config(&format!("CLANK_AI=grok\n{key}")).provider, provider);
        }
        assert_eq!(config("CLANK_AI=ChatGPT\nXAI_API_KEY=k\nOPENAI_API_KEY=k").provider, Provider::OpenAi);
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
    fn a_home_needs_an_address_a_key_and_devices() {
        let whole = "CLANK_HOUSE_URL=u\nCLANK_HOUSE_KEY=hidden-one\nCLANK_HOUSE_DEVICES=light.desk, fan.big\n";
        assert_eq!(config(whole).house.unwrap().devices, ["light.desk", "fan.big"]);
        assert!(!format!("{:?}", config(whole)).contains("hidden-one"));
        assert_eq!(config(&whole.replace("CLANK_HOUSE_KEY", "X")).house, None);
    }

    #[test]
    fn only_complete_bots_are_connected_in_order() {
        let found = config(
            "GROK_BOT_WEBHOOK_URL=\nGROK_BOT_WEBHOOK_KEY=\nGROK_BOT_MY_INBOX_URL=u\nGROK_BOT_MY_INBOX_KEY=k\nGROK_BOT_FINANCE_URL=v\nGROK_BOT_FINANCE_KEY=l\nGROK_BOT_LOST_URL=w\nGROK_BOT_FINANCE_OWNER=Sam\n",
        );
        let names: Vec<_> = found.bots.iter().map(|bot| bot.name.as_str()).collect();
        assert_eq!(names, ["my inbox", "finance"]);
        assert_eq!((&found.bots[0].owner, found.bots[1].owner.as_deref()), (&None, Some("Sam")));
    }
}
