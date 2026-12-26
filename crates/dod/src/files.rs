//! The project's tracked files, read through Git, in the change and on main.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Project {
    pub root: PathBuf,
}

impl Project {
    pub fn open() -> Result<Self, String> {
        let out = git(None, &["rev-parse", "--show-toplevel"])?;
        let root = out.strip_suffix('\n').unwrap_or(&out);
        Ok(Self { root: root.into() })
    }

    /// The checked-out commit, or `None` before the first.
    pub fn commit(&self) -> Option<String> {
        let out = git(
            Some(&self.root),
            &["rev-parse", "--verify", "--quiet", "HEAD"],
        );
        out.ok().map(|commit| commit.trim().to_string())
    }

    /// Whether a tracked file differs from the commit. `dod` judges the files as they are.
    pub fn uncommitted(&self) -> Result<bool, String> {
        // A plain status refreshes the index, which would write in the project.
        let status = [
            "--no-optional-locks",
            "status",
            "--porcelain",
            "--untracked-files=no",
        ];
        Ok(!git(Some(&self.root), &status)?.is_empty())
    }

    /// Every tracked file that is still there, relative to the root.
    pub fn tracked(&self) -> Result<Vec<String>, String> {
        let all = git(Some(&self.root), &["ls-files", "-z"])?;
        let deleted = git(Some(&self.root), &["ls-files", "-z", "--deleted"])?;
        let deleted: std::collections::HashSet<&str> = deleted.split('\0').collect();
        Ok(all
            .split('\0')
            .filter(|path| !path.is_empty() && !deleted.contains(path))
            .map(String::from)
            .collect())
    }

    /// Main's newest commit that the change holds. What `origin` has comes first, since a branch
    /// named main on this computer may be old.
    pub fn main(&self) -> Result<String, String> {
        const NAMES: [&str; 5] = [
            "refs/remotes/origin/main",
            "refs/remotes/origin/master",
            // The branch that was checked out there, which is the default one on a host alone.
            "refs/remotes/origin/HEAD",
            "refs/heads/main",
            "refs/heads/master",
        ];
        let known = |name: &&str| {
            let commit = format!("{name}^{{commit}}");
            git(
                Some(&self.root),
                &["rev-parse", "--verify", "--quiet", &commit],
            )
            .is_ok()
        };
        let name = NAMES
            .into_iter()
            .find(known)
            .ok_or("there is no branch main or master, here or on origin")?;
        git(Some(&self.root), &["merge-base", name, "HEAD"])
            .map(|commit| commit.trim().to_string())
            .map_err(|_| format!("the history here does not reach a commit shared with {name}"))
    }

    /// Writes a commit's files under `to`, and gives their names. `git archive` would leave out
    /// what the project marks `export-ignore`.
    pub fn export(&self, commit: &str, to: &Path) -> Result<Vec<String>, String> {
        let index = to.with_extension("index");
        let git = |args: &[&str]| {
            let mut command = Command::new("git");
            // A split index or a file system monitor would write in the project's `.git`.
            command
                .current_dir(&self.root)
                .env("GIT_INDEX_FILE", &index)
                .args(["-c", "core.splitIndex=false", "-c", "core.fsmonitor=false"])
                .args(args);
            output(command)
        };
        let to = to.to_str().ok_or("the temporary folder is not UTF-8")?;
        git(&["read-tree", commit])?;
        git(&["checkout-index", "--all", &format!("--prefix={to}/")])?;
        let names = git(&["ls-files", "-z"])?;
        Ok(names.split_terminator('\0').map(String::from).collect())
    }

    /// The files that moved since the commit: the old name, then the new one.
    pub fn renames(&self, commit: &str) -> Result<BTreeMap<String, String>, String> {
        let diff = [
            "--no-optional-locks",
            "diff",
            "--no-ext-diff",
            "--no-textconv",
            "--name-status",
            "--find-renames",
            // No limit, so that the size of a change does not turn moved files into new ones.
            "-l0",
            "--diff-filter=R",
            "-z",
            commit,
        ];
        let out = git(Some(&self.root), &diff)?;
        let mut parts = out.split_terminator('\0');
        let mut renames = BTreeMap::new();
        while let (Some(_), Some(old), Some(new)) = (parts.next(), parts.next(), parts.next()) {
            renames.insert(old.to_string(), new.to_string());
        }
        Ok(renames)
    }
}

fn git(root: Option<&PathBuf>, args: &[&str]) -> Result<String, String> {
    let mut command = Command::new("git");
    if let Some(root) = root {
        command.current_dir(root);
    }
    command.args(args);
    output(command)
}

fn output(mut command: Command) -> Result<String, String> {
    let out = command
        .output()
        .map_err(|why| format!("git did not start: {why}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    // A lossy name would point rustfmt at a file that is not there.
    String::from_utf8(out.stdout).map_err(|_| "a file name is not UTF-8".to_string())
}
