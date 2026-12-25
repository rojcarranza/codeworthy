//! The project's tracked files, read through Git.

use std::path::PathBuf;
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
}

fn git(root: Option<&PathBuf>, args: &[&str]) -> Result<String, String> {
    let mut command = Command::new("git");
    if let Some(root) = root {
        command.current_dir(root);
    }
    let out = command
        .args(args)
        .output()
        .map_err(|why| format!("git did not start: {why}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    // A lossy name would point rustfmt at a file that is not there.
    String::from_utf8(out.stdout).map_err(|_| "a file name is not UTF-8".to_string())
}
