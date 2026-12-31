use crate::Plain;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::Duration;

const SAFELY: [&str; 6] =
    ["-c", "core.hooksPath=/dev/null", "-c", "core.fsmonitor=false", "-c", "diff.ignoreSubmodules=all"];
const RUNS_BY_ITSELF: [&str; 26] = [
    ".claude",
    ".codex",
    ".cursor",
    ".mcp.json",
    ".vscode",
    ".devcontainer",
    ".envrc",
    ".cargo",
    ".husky",
    ".githooks",
    ".pre-commit-config.yaml",
    ".github",
    ".gitlab-ci.yml",
    ".circleci",
    "jenkinsfile",
    "package.json",
    "build.rs",
    "makefile",
    "justfile",
    "setup.py",
    "conftest.py",
    ".npmrc",
    ".gitattributes",
    ".gitmodules",
    "agents.md",
    "claude.md",
];
const MOST_NAMED: usize = 30;
const PATIENCE: Duration = Duration::from_secs(5 * 60);
const MAIL: &str = "clank@localhost";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Worktree {
    pub folder: PathBuf,
    pub branch: String,
    git_dir: PathBuf,
    base: String,
}

pub struct Project {
    pub folder: PathBuf,
    pub common: PathBuf,
}

fn slug(task: &str) -> String {
    let kept = |letter: char| if letter.is_ascii_alphanumeric() { letter.to_ascii_lowercase() } else { ' ' };
    let words: String = task.chars().map(kept).collect();
    words.split_whitespace().take(5).collect::<Vec<_>>().join("-").chars().take(40).collect()
}

impl Worktree {
    pub fn planned(jobs: &Path, common: &Path, id: &str, task: &str, base: &str) -> Self {
        let name = format!("{}-{}", id.get(..4).unwrap_or(id), slug(task)).trim_end_matches('-').to_owned();
        Self {
            folder: jobs.join(&name),
            branch: format!("clank/{name}"),
            git_dir: common.join("worktrees").join(name),
            base: base.into(),
        }
    }

    fn reference(&self) -> String {
        format!("refs/heads/{}", self.branch)
    }

    fn git(&self) -> Command {
        let mut git = git(&self.folder);
        git.arg("--git-dir").arg(&self.git_dir).arg("--work-tree").arg(&self.folder);
        git
    }
}

fn fixed_places(path: &OsStr) -> OsString {
    std::env::join_paths(std::env::split_paths(path).filter(|place| place.is_absolute())).unwrap_or_default()
}

pub fn safe_path() -> OsString {
    fixed_places(&std::env::var_os("PATH").unwrap_or_default())
}

fn git(folder: &Path) -> Command {
    let mut git = Command::new("git");
    git.env("PATH", safe_path())
        .current_dir(folder)
        .args(SAFELY)
        .stdin(Stdio::null())
        .stderr(Stdio::piped())
        .stdout(Stdio::piped());
    ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"].iter().for_each(|name| {
        git.env_remove(name);
    });
    git
}

fn told(command: &mut Command, words: &str) -> Result<String> {
    told_within(command, words, PATIENCE)
}

fn told_within(command: &mut Command, words: &str, patience: Duration) -> Result<String> {
    let mut child = command.stdin(Stdio::piped()).process_group(0).spawn().context("git isn't installed")?;
    let (group, (done, waiting)) = (format!("-{}", child.id()), channel::<()>());
    let guard = std::thread::spawn(move || {
        let is_late = waiting.recv_timeout(patience) == Err(RecvTimeoutError::Timeout);
        if is_late {
            let _ = Command::new("/bin/kill").args(["-KILL", "--", &group]).status();
        }
        is_late
    });
    if let Some(mut input) = child.stdin.take() {
        input.write_all(words.as_bytes())?;
    }
    let answer = child.wait_with_output()?;
    drop(done);
    ensure!(!guard.join().unwrap_or_default(), "git took too long");
    ensure!(answer.status.success(), "git: {}", String::from_utf8_lossy(&answer.stderr).trim());
    Ok(String::from_utf8_lossy(&answer.stdout).trim().to_owned())
}

fn drop_what_git_would_trip_over(folder: &Path, its_own: &Path) -> Result<()> {
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        let (path, kind) = (entry.path(), entry.file_type()?);
        let is_repository = entry.file_name().eq_ignore_ascii_case(".git");
        if path == its_own {
            continue;
        } else if kind.is_dir() {
            if is_repository {
                std::fs::remove_dir_all(path)?;
            } else {
                drop_what_git_would_trip_over(&path, its_own)?;
            }
        } else if is_repository || !(kind.is_file() || kind.is_symlink()) {
            std::fs::remove_file(path)?;
        }
    }
    Ok(())
}

fn refuse_filters(folder: &Path) -> Result<()> {
    let asks = ["config", "--get-regexp", r"^filter\..*\.(clean|process)$"];
    let filters = told(git(folder).args(asks), "").unwrap_or_default();
    let is_known = |line: &str| line.split_once(' ').is_some_and(|(_, runs)| runs.starts_with("git-lfs "));
    if let Some(line) = filters.lines().find(|line| !is_known(line)) {
        let name = line.split(' ').next().unwrap_or_default();
        return Err(Plain::error(format!(
            "Your git settings run a program of their own when files are saved ({name}). Clank can't do that safely."
        )));
    }
    Ok(())
}

fn runs_by_itself(file: &str) -> bool {
    file.split('/').any(|part| RUNS_BY_ITSELF.contains(&part.to_lowercase().as_str()))
}

impl Project {
    pub fn open(folder: &Path) -> Result<Self> {
        let folder =
            folder.canonicalize().map_err(|_| Plain::error("The folder in CLANK_CODER_FOLDER isn't there."))?;
        let odd = |path: &Path| path.to_str().is_none_or(|path| path.contains(['*', '?', '[', ']', '{', '}']));
        if odd(&folder) {
            return Err(Plain::error("The folder in CLANK_CODER_FOLDER has a sign like * or [ in its name."));
        }
        let asks = ["rev-parse", "--path-format=absolute", "--show-toplevel", "--git-common-dir", "--verify", "HEAD"];
        let found = told(git(&folder).args(asks), "");
        let found = found.map_err(|_| Plain::error("CLANK_CODER_FOLDER must be a git project with a commit."))?;
        let mut lines = found.lines().map(PathBuf::from);
        let (top, common) = (lines.next().context("no folder")?, lines.next().context("no git folder")?);
        if top.canonicalize()? != folder {
            return Err(Plain::error("CLANK_CODER_FOLDER must be the top folder of the git project."));
        }
        refuse_filters(&folder)?;
        Ok(Self { common: common.canonicalize()?, folder })
    }

    pub fn plan(&self, jobs: &Path, id: &str, task: &str) -> Result<Worktree> {
        std::fs::create_dir_all(jobs)?;
        let base = told(git(&self.folder).args(["rev-parse", "--verify", "HEAD"]), "")?;
        Ok(Worktree::planned(&jobs.canonicalize()?, &self.common, id, task, &base))
    }

    pub fn make(&self, tree: &Worktree) -> Result<()> {
        ensure!(!tree.folder.exists() && !tree.git_dir.exists(), "{} is already there", tree.folder.display());
        let mut add = git(&self.folder);
        add.args(["worktree", "add", "--quiet", "-b", &tree.branch]).arg(&tree.folder).arg(&tree.base);
        told(&mut add, "")?;
        ensure!(tree.git_dir.join("HEAD").exists(), "git keeps this copy somewhere else");
        Ok(())
    }

    fn is_saved(&self, tree: &Worktree) -> bool {
        let last = told(git(&self.folder).args(["log", "-1", "--format=%ae %P", &tree.reference(), "--"]), "");
        last.is_ok_and(|last| last == format!("{MAIL} {}", tree.base))
    }

    pub fn save(&self, tree: &Worktree, message: &str) -> Result<bool> {
        if self.is_saved(tree) || !tree.folder.is_dir() {
            return Ok(self.is_saved(tree));
        }
        drop_what_git_would_trip_over(&tree.folder, &tree.folder.join(".git"))?;
        if let Err(problem) = std::fs::remove_file(tree.git_dir.join("index.lock")) {
            ensure!(problem.kind() == std::io::ErrorKind::NotFound, "{problem}");
        }
        told(tree.git().args(["add", "-A"]), "")?;
        let files = told(tree.git().arg("write-tree"), "")?;
        let mut compare = git(&self.folder);
        compare.args(["diff-tree", "-r", "-z", "--no-renames", "--name-only", &tree.base, &files]);
        let changed = told(&mut compare, "")?;
        if changed.is_empty() {
            return Ok(false);
        }
        let mut message = message.to_owned();
        let named: Vec<_> = changed.split('\0').filter(|file| runs_by_itself(file)).collect();
        if !named.is_empty() {
            message.push_str("\n\nThese changed files can run by themselves. Look at them first:\n");
            let plain = |file: &&str| format!("- {}\n", file.replace(char::is_control, "?"));
            message.extend(named.iter().take(MOST_NAMED).map(plain));
            if named.len() > MOST_NAMED {
                message.push_str(&format!("- and {} more\n", named.len() - MOST_NAMED));
            }
        }
        let mut commit = git(&self.folder);
        for role in ["AUTHOR", "COMMITTER"] {
            commit.env(format!("GIT_{role}_NAME"), "Clank").env(format!("GIT_{role}_EMAIL"), MAIL);
        }
        let commit = told(commit.args(["commit-tree", &files, "-p", &tree.base, "-F", "-"]), &message)?;
        told(git(&self.folder).args(["update-ref", &tree.reference(), &commit]), "")?;
        Ok(true)
    }

    pub fn clear(&self, tree: &Worktree, keeps_branch: bool) -> Result<()> {
        if tree.folder.exists() {
            std::fs::remove_dir_all(&tree.folder)?;
        }
        if tree.git_dir.exists() {
            told(git(&self.folder).args(["worktree", "remove", "--force"]).arg(&tree.folder), "")?;
        }
        let branch = tree.reference();
        if !keeps_branch && told(git(&self.folder).args(["show-ref", "--verify", &branch]), "").is_ok() {
            told(git(&self.folder).args(["update-ref", "-d", &branch, &tree.base]), "")?;
        }
        Ok(())
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn run(folder: &Path, words: &str) -> String {
        let mut command = git(folder);
        command.args(["-c", "user.name=Sam", "-c", "user.email=sam@example.test", "-c", "commit.gpgsign=false"]);
        told(command.args(words.split(' ')), "").unwrap()
    }

    pub fn project(folder: &Path) -> PathBuf {
        let project = folder.join("site");
        std::fs::create_dir_all(&project).unwrap();
        run(&project, "init --quiet --initial-branch=main");
        std::fs::write(project.join("page.txt"), "light\n").unwrap();
        run(&project, "add page.txt");
        run(&project, "commit --quiet -m start");
        std::fs::write(project.join(".env"), "KEY=dummy\n").unwrap();
        project
    }

    fn a_copy(folder: &Path) -> (PathBuf, Project, Worktree) {
        let place = project(folder);
        let project = Project::open(&place).unwrap();
        let tree = project.plan(&folder.join("jobs"), "3f2a9c01", "Add a dark mode, please! Now with more").unwrap();
        project.make(&tree).unwrap();
        (place, project, tree)
    }

    #[test]
    fn the_project_stays_as_it_is_and_new_files_are_on_the_branch() {
        let folder = tempfile::tempdir().unwrap();
        let (place, project, tree) = a_copy(folder.path());
        assert_eq!(tree.branch, "clank/3f2a-add-a-dark-mode-please");
        let state = |place: &Path| {
            let (head, status) = (run(place, "symbolic-ref HEAD"), run(place, "status --porcelain --ignored"));
            (head, run(place, "rev-parse HEAD"), status, std::fs::read_to_string(place.join("page.txt")).unwrap())
        };
        let before = state(&place);
        std::fs::write(tree.folder.join("page.txt"), "dark\n").unwrap();
        std::fs::create_dir(tree.folder.join(".vscode")).unwrap();
        std::fs::write(tree.folder.join(".vscode/tasks.json"), "{}").unwrap();
        assert!(!tree.folder.join(".env").exists());
        assert!(project.save(&tree, "Dark mode").unwrap());
        project.clear(&tree, true).unwrap();
        assert_eq!(state(&place), before);
        let changed = run(&place, &format!("diff --name-only main...{}", tree.branch));
        assert_eq!(changed, ".vscode/tasks.json\npage.txt");
        let message = run(&place, &format!("log -1 --format=%B {}", tree.branch));
        assert!(message.starts_with("Dark mode") && message.contains("- .vscode/tasks.json"), "{message}");
        assert!(!message.contains("page.txt") && !tree.folder.exists());
        assert_eq!(run(&place, "worktree list --porcelain").matches("worktree ").count(), 1);
    }

    #[test]
    fn no_changes_leave_no_branch() {
        let folder = tempfile::tempdir().unwrap();
        let (place, project, tree) = a_copy(folder.path());
        assert!(!project.save(&tree, "Nothing").unwrap());
        project.clear(&tree, false).unwrap();
        assert_eq!(run(&place, "branch --format=%(refname:short)"), "main");
    }

    #[test]
    fn a_changed_git_file_breaks_neither_the_commit_nor_the_clean_up() {
        for change in ["gitdir: /nowhere\n", ""] {
            let folder = tempfile::tempdir().unwrap();
            let (place, project, tree) = a_copy(folder.path());
            std::fs::write(tree.folder.join(".git"), change).unwrap();
            std::fs::write(tree.folder.join("new.txt"), "new\n").unwrap();
            assert!(project.save(&tree, "New").unwrap());
            project.clear(&tree, true).unwrap();
            assert_eq!(run(&place, &format!("show {}:new.txt", tree.branch)), "new");
            assert_eq!(run(&place, "worktree list --porcelain").matches("worktree ").count(), 1);
        }
    }

    #[test]
    fn a_repository_planted_in_the_copy_cannot_run_a_command_when_the_work_is_saved() {
        let folder = tempfile::tempdir().unwrap();
        let place = project(folder.path());
        let part = folder.path().join("part");
        std::fs::create_dir(&part).unwrap();
        let part = project(&part);
        let commit = run(&part, "rev-parse HEAD");
        std::fs::write(
            place.join(".gitmodules"),
            "[submodule \"part\"]\n\tpath = part\n\turl = ./part\n\tignore = none\n",
        )
        .unwrap();
        run(&place, "add .gitmodules");
        run(&place, &format!("update-index --add --cacheinfo 160000,{commit},part"));
        run(&place, "commit --quiet -m part");
        let project = Project::open(&place).unwrap();
        let tree = project.plan(&folder.path().join("jobs"), "3f2a9c01", "x").unwrap();
        project.make(&tree).unwrap();
        let (inside, marker) = (tree.folder.join("part"), folder.path().join("escaped"));
        std::fs::remove_dir(&inside).unwrap();
        std::fs::rename(&part, &inside).unwrap();
        run(&inside, "config filter.x.required true");
        let filter = format!("touch {} && cat", marker.display());
        told(git(&inside).args(["config", "filter.x.clean", &filter]), "").unwrap();
        std::fs::write(inside.join(".gitattributes"), "* filter=x\n").unwrap();
        std::fs::write(inside.join("page.txt"), "night\n").unwrap();
        std::fs::write(tree.folder.join("page.txt"), "dark\n").unwrap();
        assert!(project.save(&tree, "x").unwrap());
        assert!(!marker.exists(), "a planted repository ran a command");
    }

    #[test]
    fn a_pipe_in_the_copy_cannot_hold_up_the_saving() {
        let folder = tempfile::tempdir().unwrap();
        let (place, project, tree) = a_copy(folder.path());
        std::fs::create_dir(tree.folder.join("in")).unwrap();
        for pipe in [".gitignore", "in/.gitattributes"] {
            assert!(Command::new("mkfifo").arg(tree.folder.join(pipe)).status().unwrap().success());
        }
        std::fs::write(tree.folder.join("in/new.txt"), "new\n").unwrap();
        assert!(project.save(&tree, "New").unwrap());
        assert_eq!(run(&place, &format!("diff --name-only main...{}", tree.branch)), "in/new.txt");
    }

    #[test]
    fn git_is_stopped_with_what_it_started_when_it_takes_too_long() {
        let began = std::time::Instant::now();
        let mut slow = Command::new("/bin/sh");
        slow.args(["-c", "sleep 300 & wait"]).stdout(Stdio::piped()).stderr(Stdio::piped());
        let problem = told_within(&mut slow, "", Duration::from_secs(1)).unwrap_err();
        assert!(problem.to_string().contains("too long") && began.elapsed() < Duration::from_secs(20));
    }

    #[test]
    fn a_project_whose_settings_run_a_program_when_files_are_saved_is_refused() {
        let folder = tempfile::tempdir().unwrap();
        let place = project(folder.path());
        for (runs, is_fine) in [("git-lfs clean -- %f", true), ("./tools/clean.sh", false), ("cat", false)] {
            told(git(&place).args(["config", "filter.x.clean", runs]), "").unwrap();
            assert_eq!(Project::open(&place).is_ok(), is_fine, "{runs}");
        }
    }

    #[test]
    fn programs_are_never_looked_for_in_the_folder_he_works_in() {
        let places = fixed_places(OsStr::new("./node_modules/.bin:/usr/bin::bin:/bin"));
        assert_eq!(places, "/usr/bin:/bin");
    }

    #[test]
    fn only_the_top_of_a_git_project_is_accepted() {
        let folder = tempfile::tempdir().unwrap();
        let place = project(folder.path());
        std::fs::create_dir(place.join("inner")).unwrap();
        assert!(Project::open(&place).is_ok());
        for wrong in [place.join("inner"), place.join("missing"), folder.path().into()] {
            assert!(Project::open(&wrong).is_err(), "{}", wrong.display());
        }
    }
}
