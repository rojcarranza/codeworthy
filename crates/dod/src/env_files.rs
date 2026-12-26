//! The `.env` files that Git does not ignore. One that is not tracked yet is a `git add .` away
//! from a commit.

use dod_core::File;

use crate::files::{Project, git};
use crate::report::Listed;

/// Only the project's own `.gitignore` files count, since those of this computer ignore nothing
/// on another one.
pub fn listed(project: &Project, tracked: &[File]) -> Result<Option<Listed>, String> {
    let untracked = git(
        Some(&project.root),
        &[
            "ls-files",
            "--others",
            "--exclude-per-directory=.gitignore",
            "-z",
            "--",
            ":(glob)**/.env",
            ":(glob)**/.env.*",
        ],
    )?;
    let untracked = untracked.split_terminator('\0').map(String::from);
    let all = tracked
        .iter()
        .map(|file| file.path.clone())
        .chain(untracked);
    let mut names: Vec<String> = all.filter(|name| is_env_file(name)).collect();
    names.sort_unstable();
    Ok((!names.is_empty()).then(|| Listed {
        saw: format!(".env files that Git does not ignore: {}", names.join(", ")),
        write: "name each in .gitignore, and take a tracked one out of Git by \
                `git rm --cached <file>`"
            .into(),
    }))
}

/// A file that shows which names to set is there to be shared.
fn is_env_file(name: &str) -> bool {
    const SHARED: [&str; 5] = ["example", "sample", "template", "dist", "defaults"];
    let file = name.rsplit('/').next().unwrap_or(name);
    file == ".env"
        || file
            .strip_prefix(".env.")
            .is_some_and(|rest| !rest.split('.').any(|part| SHARED.contains(&part)))
}
