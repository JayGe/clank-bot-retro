pub mod connect;
pub mod link;
mod owners;

use crate::bots::owners::Owners;
use crate::config::{BotLink, Key};
use crate::speech::quoted;
use crate::{Plain, lock, store};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MOST_JOBS: usize = 20;
const REMEMBERED_IN_A_TALK: usize = 6;
const A_TALK_LASTS: u64 = 3600;
const A_QUESTION_LASTS: u64 = 120;
const GIVE_UP_AFTER_HOURS: u64 = 24;
const HOW_TO_ANSWER: &str = "Use the Clank tools with this job id. Call update_job if the work takes more than a \
minute. If you need a choice or a missing detail, call ask_about_job and end this run; the reply comes as a new \
request with the same job id. When finished, call answer_job with a spoken answer of at most three short sentences. \
Anything that needs approval still goes through your own approval card; say so in the answer.";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Working(String),
    Asking(String),
    Done(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Job {
    pub id: String,
    pub bot: String,
    pub task: String,
    pub sent: u64,
    pub status: Status,
    #[serde(default)]
    untold: bool,
    #[serde(default)]
    heard: u64,
    #[serde(default)]
    told_at: u64,
}

impl Job {
    fn is_open(&self, now: u64) -> bool {
        !matches!(self.status, Status::Done(_)) && now.saturating_sub(self.sent) < GIVE_UP_AFTER_HOURS * 3600
    }

    fn describe(&self, now: u64) -> String {
        let minutes = now.saturating_sub(self.sent) / 60;
        let status = match &self.status {
            Status::Asking(question) => format!("is waiting for the person to answer: {}", quoted(question)),
            Status::Done(answer) => format!("finished with: {}", quoted(answer)),
            Status::Working(_) if !self.is_open(now) => "never answered".into(),
            Status::Working(note) if note.is_empty() => "is still working".into(),
            Status::Working(note) => format!("is still working: {}", quoted(note)),
        };
        format!("job {} given to {} {minutes} minutes ago ({}) {status}", self.id, self.bot, quoted(&self.task))
    }
}

pub trait Post: Send + Sync {
    fn post(&self, bot: &BotLink, body: &Value) -> Result<u16>;
}

pub struct Web;

impl Post for Web {
    fn post(&self, bot: &BotLink, body: &Value) -> Result<u16> {
        let request = ureq::post(&bot.url).config().timeout_global(Some(Duration::from_secs(20)));
        let request = request.http_status_as_error(false).max_redirects(0).build();
        let sent = request.header("Authorization", bot.key.bearer()).send_json(body)?;
        Ok(sent.status().as_u16())
    }
}

pub struct NewLink(BotLink);

impl NewLink {
    pub fn check_name(name: &str) -> Result<()> {
        let simple = |letter: char| letter.is_ascii_alphanumeric() || letter == ' ';
        if name.is_empty() || name.trim() != name || !name.chars().all(simple) || name.eq_ignore_ascii_case("webhook") {
            return Err(Plain::error("Use only letters, numbers and spaces in a Bot's name."));
        }
        Ok(())
    }

    pub fn read(name: &str, url: &str, key: &str) -> Result<Self> {
        Self::check_name(name)?;
        let key = key.trim_start_matches("Authorization:").trim().trim_start_matches("Bearer ").trim();
        let one_word =
            |words: &str| !words.is_empty() && !words.contains(|c: char| c.is_whitespace() || "\"'".contains(c));
        if !is_safe(url) || !one_word(url) {
            return Err(Plain::error("That isn't the routine's web address. It starts with https://"));
        }
        if !one_word(key) || key.starts_with("https://") {
            return Err(Plain::error("That isn't the routine's key."));
        }
        Ok(Self(BotLink { name: name.into(), url: url.into(), key: Key::new(key), owner: None }))
    }

    pub fn save(&self, settings: &Path) -> Result<()> {
        let before = match std::fs::read_to_string(settings) {
            Err(problem) if problem.kind() == std::io::ErrorKind::NotFound => String::new(),
            other => other?,
        };
        let name = self.0.name.to_uppercase().replace(' ', "_");
        let (url, key) = (format!("GROK_BOT_{name}_URL="), format!("GROK_BOT_{name}_KEY="));
        let ours = |line: &&str| !line.starts_with(&url) && !line.starts_with(&key);
        let mut after: String = before.lines().filter(ours).map(|line| format!("{line}\n")).collect();
        after.push_str(&format!("{url}{}\n{key}{}\n", self.0.url, self.0.key.reveal()));
        store::write_private(settings, after.as_bytes())
    }
}

fn is_safe(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://127.0.0.1:")
}

pub type Links = Box<dyn Fn() -> Vec<BotLink> + Send + Sync>;

pub struct Bots {
    links: Links,
    web: Box<dyn Post>,
    path: PathBuf,
    jobs: Mutex<Vec<Job>>,
    pub owners: Owners,
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs())
}

fn no_such_bot(name: &str) -> anyhow::Error {
    Plain::error(format!("But I don't have a Bot called {name}."))
}

impl Bots {
    pub fn open(links: Links, web: Box<dyn Post>, path: PathBuf) -> Result<Self> {
        Ok(Self { links, web, jobs: Mutex::new(store::load(&path)?), path, owners: Owners::default() })
    }

    pub fn names(&self) -> Vec<String> {
        self.allowed().into_iter().map(|bot| bot.name).collect()
    }

    fn allowed(&self) -> Vec<BotLink> {
        (self.links)().into_iter().filter(|bot| self.owners.allow(bot)).collect()
    }

    pub fn others(&self) -> Vec<(String, String)> {
        let others = (self.links)().into_iter().filter(|bot| !self.owners.allow(bot));
        others.map(|bot| (bot.name, bot.owner.unwrap_or_default())).collect()
    }

    pub fn may_show(&self, job: &Job) -> bool {
        !self.owners.is_stranger() && !self.others().iter().any(|(name, _)| *name == job.bot)
    }

    pub fn meet(&self, name: Option<&str>) -> bool {
        self.owners.meet(name)
    }

    pub fn show_everything(&self) {
        self.owners.trust();
    }

    pub fn open_to_see(&self) -> Vec<Job> {
        let (stranger, others) = (self.owners.is_stranger(), self.others());
        let shown = |job: &Job| !stranger && !others.iter().any(|(name, _)| *name == job.bot);
        self.open_jobs().into_iter().filter(shown).collect()
    }

    fn refuse_others(&self, name: &str) -> Result<()> {
        if self.owners.is_stranger() {
            return Err(Plain::error("But I use my Bots only for people I know."));
        }
        match self.others().into_iter().find(|(bot, _)| bot.eq_ignore_ascii_case(name.trim())) {
            Some((bot, owner)) => Err(Plain::error(format!("But {bot} belongs to {owner}, and I don't see {owner}."))),
            None => Ok(()),
        }
    }

    pub fn known(&self, name: &str) -> Result<String> {
        self.refuse_others(name)?;
        let found = self.names().into_iter().find(|known| known.eq_ignore_ascii_case(name.trim()));
        found.ok_or_else(|| no_such_bot(name))
    }

    pub fn talk(&self, name: &str, words: &str) -> Result<String> {
        let bot = self.known(name)?;
        let asking = |job: &Job| job.bot == bot && matches!(job.status, Status::Asking(_));
        if let Some(job) = self.open_jobs().into_iter().filter(asking).max_by_key(|job| job.heard) {
            return self.reply(&job.id, words).map(|()| job.id);
        }
        let earlier = self.earlier(&bot);
        self.start(&bot, words, &earlier)
    }

    fn earlier(&self, bot: &str) -> Vec<Value> {
        let now = now();
        let jobs = lock(&self.jobs);
        let recent = jobs.iter().filter(|job| job.bot == bot && now.saturating_sub(job.sent) < A_TALK_LASTS);
        let said: Vec<Value> = recent
            .filter_map(|job| match &job.status {
                Status::Done(answer) => Some(json!({"they_said": job.task, "you_said": answer})),
                _ => None,
            })
            .collect();
        said[said.len().saturating_sub(REMEMBERED_IN_A_TALK)..].to_vec()
    }

    pub fn send(&self, name: &str, task: &str) -> Result<String> {
        self.start(name, task, &[])
    }

    fn start(&self, name: &str, task: &str, earlier: &[Value]) -> Result<String> {
        self.refuse_others(name)?;
        let links = self.allowed();
        if links.is_empty() {
            return Err(Plain::error("But no Grok Bot is connected yet, so I couldn't send it."));
        }
        let is_meant = |bot: &&BotLink| bot.name.eq_ignore_ascii_case(name.trim());
        let bot = links.iter().find(is_meant).ok_or_else(|| no_such_bot(name))?;
        if self.open_jobs().len() >= MOST_JOBS {
            return Err(Plain::error("But my Bots have too many open jobs already."));
        }
        let id = store::random_hex(8)?;
        let status = Status::Working(String::new());
        let job = Job {
            id: id.clone(),
            bot: bot.name.clone(),
            task: task.into(),
            sent: now(),
            status,
            untold: false,
            heard: 0,
            told_at: 0,
        };
        self.change(|jobs| {
            jobs.push(job);
            let now = now();
            while jobs.len() > MOST_JOBS
                && let Some(old) = jobs.iter().position(|job| !job.is_open(now))
            {
                jobs.remove(old);
            }
        })?;
        let mut body = json!({"job": id, "task": task, "how_to_answer": HOW_TO_ANSWER});
        if !earlier.is_empty() {
            body["earlier_in_this_talk"] = json!(earlier);
        }
        let sent = self.deliver(bot, &body);
        if sent.is_err() {
            self.change(|jobs| jobs.retain(|job| job.id != id))?;
        }
        sent.map(|()| id)
    }

    pub fn reply(&self, id: &str, words: &str) -> Result<()> {
        let job = lock(&self.jobs).iter().find(|job| job.id == id).cloned();
        let Some((job, question)) = job.and_then(|job| match job.status.clone() {
            Status::Asking(question) => Some((job, question)),
            _ => None,
        }) else {
            return Err(Plain::error("But nobody is waiting for that answer any more."));
        };
        self.refuse_others(&job.bot)?;
        let links = self.allowed();
        let Some(bot) = links.iter().find(|bot| bot.name == job.bot) else {
            return Err(Plain::error(format!("But {} isn't connected any more.", job.bot)));
        };
        self.set(id, Status::Working("got your reply".into()))?;
        let body = json!({
            "job": id, "task": job.task, "your_question": question, "their_reply": words,
            "how_to_answer": HOW_TO_ANSWER,
        });
        let sent = self.deliver(bot, &body);
        if sent.is_err() {
            self.set(id, job.status)?;
        }
        sent
    }

    fn deliver(&self, bot: &BotLink, body: &Value) -> Result<()> {
        if !is_safe(&bot.url) {
            return Err(Plain::error(format!("But the web address for {} isn't a safe one.", bot.name)));
        }
        match self.web.post(bot, body) {
            Ok(200) => Ok(()),
            Ok(401 | 403) => Err(Plain::error(format!("But {} didn't accept the key.", bot.name))),
            Ok(_) => Err(Plain::error(format!("But {} didn't accept it. The routine may be paused.", bot.name))),
            Err(_) => Err(Plain::error(format!("But I couldn't reach {}.", bot.name))),
        }
    }

    pub fn set(&self, id: &str, status: Status) -> Result<Option<Job>> {
        let now = now();
        self.change(|jobs| {
            let job = jobs.iter_mut().find(|job| job.id == id && job.is_open(now))?;
            job.untold = !matches!(status, Status::Working(_));
            job.status = status;
            Some(job.clone())
        })
    }

    pub fn untold(&self) -> Vec<Job> {
        lock(&self.jobs).iter().filter(|job| job.untold).cloned().collect()
    }

    pub fn told(&self, id: &str) -> Result<()> {
        self.change(|jobs| {
            let latest = jobs.iter().map(|job| job.heard).max().unwrap_or(0) + 1;
            let told = jobs.iter_mut().filter(|job| job.id == id);
            told.for_each(|job| (job.untold, job.heard, job.told_at) = (false, latest, now()));
        })
    }

    pub fn answer(&self, id: &str) -> Result<Option<String>> {
        let jobs: Vec<Job> = store::load(&self.path)?;
        Ok(jobs.into_iter().find(|job| job.id == id).and_then(|job| match job.status {
            Status::Done(answer) => Some(answer),
            _ => None,
        }))
    }

    fn change<T>(&self, change: impl FnOnce(&mut Vec<Job>) -> T) -> Result<T> {
        store::update(&self.path, &mut *lock(&self.jobs), change)
    }

    pub fn open_jobs(&self) -> Vec<Job> {
        let now = now();
        lock(&self.jobs).iter().filter(|job| job.is_open(now)).cloned().collect()
    }

    pub fn report(&self) -> String {
        self.describe(|_, _| true)
    }

    pub fn just_asked(&self) -> String {
        let fresh = |job: &Job, now: u64| now.saturating_sub(job.told_at) < A_QUESTION_LASTS;
        self.describe(|job, now| matches!(job.status, Status::Asking(_)) && job.is_open(now) && fresh(job, now))
    }

    fn describe(&self, wanted: impl Fn(&Job, u64) -> bool) -> String {
        let (now, others, jobs) = (now(), self.others(), lock(&self.jobs));
        let stranger = self.owners.is_stranger();
        let allowed = |job: &&Job| !stranger && !others.iter().any(|(name, _)| *name == job.bot);
        jobs.iter()
            .filter(allowed)
            .filter(|job| wanted(job, now))
            .map(|job| format!("\n- {}", job.describe(now)))
            .collect()
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::sync::Arc;

    #[derive(Clone)]
    pub struct Fake(pub Arc<Mutex<u16>>, pub Arc<Mutex<Vec<(String, Value)>>>);

    impl Post for Fake {
        fn post(&self, bot: &BotLink, body: &Value) -> Result<u16> {
            lock(&self.1).push((bot.name.clone(), body.clone()));
            Ok(*lock(&self.0))
        }
    }

    pub fn bots(folder: &tempfile::TempDir, url: &str) -> (Bots, Fake) {
        let link = |name: &str| BotLink { name: name.into(), url: url.into(), key: Key::new("k"), owner: None };
        let web = Fake(Arc::new(Mutex::new(200)), Arc::default());
        let path = folder.path().join("jobs.json");
        let links = vec![link("finance"), link("inbox")];
        (Bots::open(Box::new(move || links.clone()), Box::new(web.clone()), path).unwrap(), web)
    }

    #[test]
    fn answers_are_matched_to_their_job_even_after_a_restart() {
        let folder = tempfile::tempdir().unwrap();
        let (first, web) = bots(&folder, "https://example.test");
        first.send("Inbox", "mail?").unwrap();
        assert!(first.send("Accounts", "spending?").unwrap_err().to_string().contains("a Bot called Accounts"));
        first.send("finance", "spending?").unwrap();
        let sent = lock(&web.1).clone();
        assert_eq!((sent[0].0.as_str(), sent[1].0.as_str()), ("inbox", "finance"));
        let id = sent[0].1["job"].as_str().unwrap();
        let (restarted, _) = bots(&folder, "https://example.test");
        let done = Status::Done("Two urgent.".into());
        assert_eq!(restarted.set(id, done.clone()).unwrap().unwrap().bot, "inbox");
        assert_eq!(restarted.set(id, done).unwrap(), None);
        assert_eq!(restarted.open_jobs().len(), 1);
        assert!(restarted.report().contains("(\"mail?\") finished with: \"Two urgent.\""));
    }

    #[test]
    fn a_job_sent_from_another_window_can_be_answered_here() {
        let folder = tempfile::tempdir().unwrap();
        let (running, _) = bots(&folder, "https://example.test");
        let (other, _) = bots(&folder, "https://example.test");
        other.send("finance", "test").unwrap();
        let id = other.open_jobs()[0].id.clone();
        assert!(running.set(&id, Status::Done("Hi.".into())).unwrap().is_some());
        running.send("inbox", "mail?").unwrap();
        other.send("inbox", "more?").unwrap();
        assert_eq!(bots(&folder, "https://example.test").0.report().lines().count(), 4);
    }

    #[test]
    fn a_new_bot_is_saved_privately_and_keeps_the_other_settings() {
        use std::os::unix::fs::PermissionsExt;
        let folder = tempfile::tempdir().unwrap();
        let settings = folder.path().join(".env");
        std::fs::write(&settings, "# mine\nXAI_API_KEY=abc\nGROK_BOT_MY_INBOX_KEY=old").unwrap();
        for key in ["first", "Authorization: Bearer second"] {
            NewLink::read("my inbox", "https://example.test/hook?a=b", key).unwrap().save(&settings).unwrap();
        }
        let text = std::fs::read_to_string(&settings).unwrap();
        assert_eq!(
            text,
            "# mine\nXAI_API_KEY=abc\nGROK_BOT_MY_INBOX_URL=https://example.test/hook?a=b\nGROK_BOT_MY_INBOX_KEY=second\n"
        );
        let found = crate::config::Config::from_settings(folder.path(), &crate::config::Settings::parse(&text)).bots;
        assert_eq!((found[0].name.as_str(), found[0].key.reveal()), ("my inbox", "second"));
        assert_eq!(std::fs::metadata(&settings).unwrap().permissions().mode() & 0o077, 0);
        for (name, url, key) in
            [("a=b", "https://x", "k"), ("a", "http://x", "k"), ("a", "https://x", ""), ("a", "https://x", "a\nB=1")]
        {
            assert!(NewLink::read(name, url, key).is_err());
        }
    }

    #[test]
    fn a_question_gets_one_reply_with_the_same_job() {
        let folder = tempfile::tempdir().unwrap();
        let (bots, web) = bots(&folder, "https://example.test");
        bots.send("finance", "book lunch").unwrap();
        let id = bots.open_jobs()[0].id.clone();
        assert!(bots.reply(&id, "noon").is_err());
        bots.set(&id, Status::Asking("What time?".into())).unwrap();
        *lock(&web.0) = 500;
        assert!(bots.reply(&id, "noon").is_err());
        assert_eq!(bots.open_jobs()[0].status, Status::Asking("What time?".into()));
        *lock(&web.0) = 200;
        bots.reply(&id, "noon").unwrap();
        let body = lock(&web.1).last().unwrap().1.clone();
        assert_eq!((&body["job"], &body["their_reply"]), (&json!(id), &json!("noon")));
        assert!(bots.reply(&id, "one").is_err());
    }

    #[test]
    fn a_talk_carries_on_where_it_was_with_that_bot_only() {
        let folder = tempfile::tempdir().unwrap();
        let (bots, web) = bots(&folder, "https://example.test");
        let last = || lock(&web.1).last().unwrap().1.clone();
        let done = |words: &str| bots.set(&bots.open_jobs()[0].id, Status::Done(words.into())).unwrap();
        bots.send("inbox", "mail?").unwrap();
        done("None.");
        bots.talk("Finance", "How much did I spend?").unwrap();
        assert_eq!(last()["earlier_in_this_talk"], Value::Null);
        done("Forty dollars.");
        bots.talk("finance", "On what?").unwrap();
        let earlier = json!([{"they_said": "How much did I spend?", "you_said": "Forty dollars."}]);
        assert_eq!(last()["earlier_in_this_talk"], earlier);
        bots.set(&bots.open_jobs()[0].id, Status::Asking("This week?".into())).unwrap();
        bots.talk("finance", "Yes.").unwrap();
        assert_eq!((&last()["your_question"], &last()["their_reply"]), (&json!("This week?"), &json!("Yes.")));
        assert!(bots.talk("nobody", "Hi.").is_err());
    }

    #[test]
    fn refused_unsafe_or_forgotten_jobs_are_not_waited_for() {
        let folder = tempfile::tempdir().unwrap();
        let (refusing, web) = bots(&folder, "https://example.test");
        *lock(&web.0) = 401;
        assert!(refusing.send("finance", "x").is_err_and(|problem| problem.to_string().contains("key")));
        let (unsafe_link, web) = bots(&folder, "http://example.test");
        assert!(unsafe_link.send("finance", "x").is_err());
        assert!(lock(&web.1).is_empty() && unsafe_link.open_jobs().is_empty());
        let job = |sent| Job {
            id: "a".into(),
            bot: "b".into(),
            task: "t".into(),
            sent,
            status: Status::Working(String::new()),
            untold: false,
            heard: 0,
            told_at: 0,
        };
        assert!(job(1000).is_open(1000 + 23 * 3600) && !job(1000).is_open(1000 + 25 * 3600));
    }
}
