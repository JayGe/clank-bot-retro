use crate::config::BotLink;
use crate::memory::trim;
use crate::{Plain, lock, store};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MOST_JOBS: usize = 20;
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
}

impl Job {
    fn is_open(&self, now: u64) -> bool {
        !matches!(self.status, Status::Done(_)) && now.saturating_sub(self.sent) < GIVE_UP_AFTER_HOURS * 3600
    }

    fn describe(&self, now: u64) -> String {
        let minutes = now.saturating_sub(self.sent) / 60;
        let status = match &self.status {
            Status::Asking(question) => format!("is waiting for the person to answer: {question}"),
            Status::Done(answer) => format!("finished with: {answer}"),
            Status::Working(_) if !self.is_open(now) => "never answered".into(),
            Status::Working(note) if note.is_empty() => "is still working".into(),
            Status::Working(note) => format!("is still working: {note}"),
        };
        format!("job {} given to {} {minutes} minutes ago ({}) {status}", self.id, self.bot, self.task)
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
        let sent = request.header("Authorization", format!("Bearer {}", bot.key)).send_json(body)?;
        Ok(sent.status().as_u16())
    }
}

pub struct Bots {
    links: Vec<BotLink>,
    web: Box<dyn Post>,
    path: PathBuf,
    jobs: Mutex<Vec<Job>>,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs())
}

impl Bots {
    pub fn open(links: Vec<BotLink>, web: Box<dyn Post>, path: PathBuf) -> Result<Self> {
        Ok(Self { links, web, jobs: Mutex::new(store::load(&path)?), path })
    }

    pub fn names(&self) -> Vec<&str> {
        self.links.iter().map(|bot| bot.name.as_str()).collect()
    }

    pub fn send(&self, name: &str, task: &str) -> Result<()> {
        let named = self.links.iter().find(|bot| bot.name.eq_ignore_ascii_case(name));
        let Some(bot) = named.or(self.links.first()) else {
            return Err(Plain::error("But no Grok Bot is connected yet, so I couldn't send it."));
        };
        let id = store::random_hex(4)?;
        let status = Status::Working(String::new());
        let job = Job { id: id.clone(), bot: bot.name.clone(), task: task.into(), sent: now(), status };
        self.change(|jobs| {
            jobs.push(job);
            trim(jobs, MOST_JOBS);
        })?;
        let sent = self.deliver(bot, &json!({"job": id, "task": task, "how_to_answer": HOW_TO_ANSWER}));
        if sent.is_err() {
            self.change(|jobs| jobs.retain(|job| job.id != id))?;
        }
        sent
    }

    pub fn reply(&self, id: &str, words: &str) -> Result<()> {
        let job = lock(&self.jobs).iter().find(|job| job.id == id).cloned();
        let Some((job, question)) = job.and_then(|job| match job.status.clone() {
            Status::Asking(question) => Some((job, question)),
            _ => None,
        }) else {
            return Err(Plain::error("But nobody is waiting for that answer any more."));
        };
        let Some(bot) = self.links.iter().find(|bot| bot.name == job.bot) else {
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
        if !bot.url.starts_with("https://") {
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
            job.status = status;
            Some(job.clone())
        })
    }

    fn change<T>(&self, change: impl FnOnce(&mut Vec<Job>) -> T) -> Result<T> {
        store::update(&self.path, &mut *lock(&self.jobs), change)
    }

    pub fn open_jobs(&self) -> Vec<Job> {
        let now = now();
        lock(&self.jobs).iter().filter(|job| job.is_open(now)).cloned().collect()
    }

    pub fn report(&self) -> String {
        let now = now();
        lock(&self.jobs).iter().map(|job| format!("\n- {}", job.describe(now))).collect()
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
        let link = |name: &str| BotLink { name: name.into(), url: url.into(), key: "k".into() };
        let web = Fake(Arc::new(Mutex::new(200)), Arc::default());
        let path = folder.path().join("jobs.json");
        (Bots::open(vec![link("finance"), link("inbox")], Box::new(web.clone()), path).unwrap(), web)
    }

    #[test]
    fn answers_are_matched_to_their_job_even_after_a_restart() {
        let folder = tempfile::tempdir().unwrap();
        let (first, web) = bots(&folder, "https://example.test");
        first.send("Inbox", "mail?").unwrap();
        first.send("unknown", "spending?").unwrap();
        let sent = lock(&web.1).clone();
        assert_eq!((sent[0].0.as_str(), sent[1].0.as_str()), ("inbox", "finance"));
        let id = sent[0].1["job"].as_str().unwrap();
        let (restarted, _) = bots(&folder, "https://example.test");
        let done = Status::Done("Two urgent.".into());
        assert_eq!(restarted.set(id, done.clone()).unwrap().unwrap().bot, "inbox");
        assert_eq!(restarted.set(id, done).unwrap(), None);
        assert_eq!(restarted.open_jobs().len(), 1);
        assert!(restarted.report().contains("(mail?) finished with: Two urgent."));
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
        };
        assert!(job(1000).is_open(1000 + 23 * 3600) && !job(1000).is_open(1000 + 25 * 3600));
    }
}
