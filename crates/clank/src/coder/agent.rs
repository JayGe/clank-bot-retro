use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Read};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::time::{Duration, Instant};

const TICK: Duration = Duration::from_millis(200);
const LOOK_EVERY: Duration = Duration::from_secs(2);
const GOODBYE: Duration = Duration::from_secs(3);
const LONGEST_LINE: u64 = 100_000;
const MOST_ROUNDS: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    Finished,
    TooLong,
    Stopped,
}

pub struct Run {
    pub why: Why,
    pub code: Option<i32>,
    pub last_line: String,
    pub took: Duration,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Agent {
    id: u32,
    born: String,
}

impl Agent {
    fn new(id: u32) -> Self {
        Self { id, born: born(id) }
    }

    pub fn end_leftover(&self) {
        if !self.born.is_empty() && born(self.id) == self.born {
            let mut family = Family::new(self.id);
            family.look();
            family.kill();
        }
    }
}

fn shown(program: &str, given: &[&str]) -> String {
    let done = Command::new(program).args(given).stdin(Stdio::null()).stderr(Stdio::null()).output();
    done.map(|done| String::from_utf8_lossy(&done.stdout).trim().to_owned()).unwrap_or_default()
}

fn born(id: u32) -> String {
    shown("/bin/ps", &["-o", "lstart=", "-p", &id.to_string()])
}

struct Family {
    first: u32,
    groups: BTreeSet<u32>,
}

impl Family {
    fn new(first: u32) -> Self {
        Self { first, groups: BTreeSet::from([first]) }
    }

    fn look(&mut self) -> BTreeSet<u32> {
        let list = shown("/bin/ps", &["-axo", "pid=,ppid=,pgid=,stat="]);
        let rows = list.lines().filter_map(|line| {
            let mut words = line.split_whitespace();
            let mut number = || words.next()?.parse::<u32>().ok();
            let row = (number()?, number()?, number()?);
            (!words.next()?.starts_with('Z')).then_some(row)
        });
        let rows: Vec<_> = rows.collect();
        let own = rows.iter().find(|(id, ..)| *id == std::process::id()).map(|row| row.2);
        let mut found = BTreeSet::new();
        loop {
            let before = found.len();
            for (id, parent, group) in &rows {
                if *parent == self.first || found.contains(parent) || self.groups.contains(group) {
                    found.insert(*id);
                    if Some(*group) != own {
                        self.groups.insert(*group);
                    }
                }
            }
            if found.len() == before {
                return found;
            }
        }
    }

    fn signal(&mut self, name: &str) -> bool {
        let family = self.look();
        let mut kill = Command::new("/bin/kill");
        kill.arg(name).args(family.iter().map(u32::to_string)).stdin(Stdio::null()).stderr(Stdio::null());
        if !family.is_empty() {
            let _ = kill.status();
        }
        !family.is_empty()
    }

    fn kill(&mut self) {
        let _ = (0..MOST_ROUNDS).find(|_| !self.signal("-KILL"));
    }
}

fn plain(line: &[u8]) -> String {
    let line = String::from_utf8_lossy(line);
    line.chars().filter(|letter| !letter.is_control() || *letter == '\t').collect::<String>().trim_end().to_owned()
}

fn read_along(from: impl Read + Send + 'static, lines: SyncSender<(bool, String)>, counts: bool) {
    std::thread::spawn(move || {
        let mut from = BufReader::new(from);
        let mut line = Vec::new();
        while let Ok(1..) = from.by_ref().take(LONGEST_LINE).read_until(b'\n', &mut line) {
            if lines.send((counts, plain(&line))).is_err() {
                return;
            }
            line.clear();
        }
    });
}

fn keep_awake(id: u32) -> Option<Child> {
    let mut caffeinate = Command::new("/usr/bin/caffeinate");
    caffeinate.args(["-i", "-w", &id.to_string()]).stdin(Stdio::null());
    cfg!(target_os = "macos").then(|| caffeinate.spawn().ok()).flatten()
}

struct Output {
    lines: Receiver<(bool, String)>,
    last: String,
}

impl Output {
    fn of(child: &mut Child) -> Result<Self> {
        let (sender, lines) = sync_channel(100);
        read_along(child.stdout.take().context("no output")?, sender.clone(), true);
        read_along(child.stderr.take().context("no messages")?, sender, false);
        Ok(Self { lines, last: String::new() })
    }

    fn follow(&mut self, until: Instant) {
        loop {
            match self.lines.recv_timeout(until.saturating_duration_since(Instant::now())) {
                Ok((counts, line)) => {
                    println!("  {line}");
                    if counts && !line.trim().is_empty() {
                        self.last = line.trim().into();
                    }
                }
                Err(RecvTimeoutError::Timeout) => return,
                Err(RecvTimeoutError::Disconnected) => break,
            }
            if Instant::now() >= until {
                return;
            }
        }
        let (_never, wait) = std::sync::mpsc::channel::<()>();
        let _ = wait.recv_timeout(until.saturating_duration_since(Instant::now()));
    }
}

pub fn run(
    mut command: Command,
    longest: Duration,
    started: impl FnOnce(Agent),
    mut is_stopped: impl FnMut() -> bool,
) -> Result<Run> {
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).process_group(0);
    let mut child = command.spawn().context("the coding agent didn't start")?;
    let (began, mut family) = (Instant::now(), Family::new(child.id()));
    let mut awake = keep_awake(child.id());
    started(Agent::new(child.id()));
    let mut output = Output::of(&mut child)?;
    let mut looked = Instant::now();
    let (why, ended) = loop {
        output.follow(Instant::now() + TICK);
        if let Some(ended) = child.try_wait()? {
            break (Why::Finished, Some(ended));
        }
        if looked.elapsed() >= LOOK_EVERY {
            family.look();
            looked = Instant::now();
        }
        if began.elapsed() >= longest {
            break (Why::TooLong, None);
        }
        if is_stopped() {
            break (Why::Stopped, None);
        }
    };
    let took = began.elapsed();
    if ended.is_none() {
        family.signal("-TERM");
        let patience = Instant::now() + GOODBYE;
        while child.try_wait()?.is_none() && Instant::now() < patience {
            output.follow(Instant::now() + TICK);
        }
    }
    family.kill();
    child.wait()?;
    output.follow(Instant::now() + TICK);
    if let Some(awake) = &mut awake {
        let _ = awake.kill();
        let _ = awake.wait();
    }
    Ok(Run { why, code: ended.and_then(|ended| ended.code()), last_line: output.last, took })
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn lives(id: &str) -> bool {
        let state = shown("/bin/ps", &["-o", "stat=", "-p", id]);
        !state.is_empty() && !state.starts_with('Z')
    }

    fn script(words: &str) -> Command {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", words]);
        command
    }

    #[test]
    fn an_agent_that_never_ends_is_stopped_with_everything_it_started() {
        let folder = tempfile::tempdir().unwrap();
        let file = |name: &str| folder.path().join(name);
        let (near, far) = (file("near"), file("far"));
        let words = format!(
            "trap '' TERM\nsleep 300 & echo $! > {}\nperl -MPOSIX -e 'setsid; exec \"sleep\", \"300\"' & echo $! > {}\nwhile :; do sleep 1; done",
            near.display(),
            far.display()
        );
        for (longest, is_stopped, why) in
            [(Duration::from_secs(1), false, Why::TooLong), (Duration::from_secs(60), true, Why::Stopped)]
        {
            let ready = || std::fs::read_to_string(&far).is_ok_and(|id| !id.trim().is_empty());
            let run = run(script(&words), longest, |_| (), || is_stopped && ready()).unwrap();
            assert_eq!((run.why, run.code), (why, None));
            for file in [&near, &far] {
                let id = std::fs::read_to_string(file).unwrap();
                assert!(!lives(id.trim()), "{} is still running", file.display());
                std::fs::remove_file(file).unwrap();
            }
        }
    }

    #[test]
    fn what_an_agent_leaves_behind_ends_with_it_and_its_last_line_is_kept() {
        let folder = tempfile::tempdir().unwrap();
        let left = folder.path().join("left");
        let words = format!(
            "sleep 300 & echo $! > {}; echo one; printf '\\033[1mDONE: x\\033[0m\\n\\n'; echo noise >&2; exit 3",
            left.display()
        );
        let run = run(script(&words), Duration::from_secs(60), |_| (), || false).unwrap();
        assert_eq!((run.why, run.code, run.last_line.as_str()), (Why::Finished, Some(3), "[1mDONE: x[0m"));
        assert!(!lives(std::fs::read_to_string(left).unwrap().trim()));
    }

    #[test]
    fn only_the_very_same_process_is_ended_after_a_restart() {
        let mut child = Command::new("sleep").arg("300").process_group(0).spawn().unwrap();
        let agent = Agent::new(child.id());
        Agent { born: "Mon Jan  1 00:00:00 2001".into(), ..agent.clone() }.end_leftover();
        assert!(lives(&child.id().to_string()));
        agent.end_leftover();
        assert!(!child.wait().unwrap().success());
    }
}
