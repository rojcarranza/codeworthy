//! The last report of each working copy, kept for `dod show` in the user's cache folder. No one
//! else can read it, and its secrets are out of it as they are out of the JSON.

use std::fs::{DirBuilder, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::files::Project;
use crate::report::{Report, checksum};

#[derive(Serialize, Deserialize)]
struct Saved {
    report: Report,
    tag: Option<String>,
    last_line: String,
    state: State,
}

/// The working copy as it stood when a report judged it.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    commit: Option<String>,
    /// The checksum of what differs from the commit.
    edits: String,
}

impl State {
    pub fn of(project: &Project) -> Result<Self, String> {
        let commit = project.commit();
        let edits = project.edits(commit.as_deref())?;
        Ok(Self {
            commit,
            edits: checksum(edits.as_bytes()),
        })
    }
}

/// What the report is no longer true of.
fn changed(then: &State, now: &State) -> Option<String> {
    let name = |state: &State| match &state.commit {
        Some(commit) => commit.get(..7).unwrap_or(commit).to_string(),
        None => "no commit".into(),
    };
    if then.commit != now.commit {
        return Some(format!(
            "this report judged {}, and {} is checked out now: run dod check again",
            name(then),
            name(now)
        ));
    }
    (then.edits != now.edits)
        .then(|| "files changed since this report: run dod check again".to_string())
}

fn cache() -> Result<PathBuf, String> {
    let set = |name: &str| {
        let path = std::env::var_os(name).map(PathBuf::from);
        path.filter(|path| path.is_absolute())
    };
    if let Some(cache) = set("XDG_CACHE_HOME") {
        return Ok(cache);
    }
    let home = set("HOME").ok_or("neither HOME nor XDG_CACHE_HOME names a folder")?;
    Ok(home.join(if cfg!(target_os = "macos") {
        "Library/Caches"
    } else {
        ".cache"
    }))
}

fn file(root: &Path) -> Result<PathBuf, String> {
    let root = root.canonicalize().map_err(|why| why.to_string())?;
    let folder = cache()?.join("dod");
    // dod writes nothing in the project, and the cache folder may be a link into it.
    let there = folder.ancestors().find_map(|part| part.canonicalize().ok());
    if there.is_some_and(|there| there.starts_with(&root)) {
        return Err(format!("{} is inside the project", folder.display()));
    }
    let name = checksum(root.as_os_str().as_encoded_bytes());
    Ok(folder.join(format!("{name}.json")))
}

/// Takes the place of the report before it, and gives this one back.
pub fn save(project: &Project, report: Report, state: State) -> (Report, Result<(), String>) {
    let mut saved = Saved {
        tag: report.tag.clone(),
        last_line: report.last_line.clone(),
        report,
        state,
    };
    let written = file(&project.root).and_then(|file| {
        write(&file, &saved).map_err(|why| format!("{} cannot be written: {why}", file.display()))
    });
    // Neither is part of the JSON.
    saved.report.tag = saved.tag;
    saved.report.last_line = saved.last_line;
    (saved.report, written)
}

fn write(file: &Path, saved: &Saved) -> std::io::Result<()> {
    let folder = file.parent().unwrap_or(file);
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    // Whoever reads meanwhile gets the old one or the new one, and never a part.
    let new = file.with_extension(format!("{}.new", std::process::id()));
    let done = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&new)
        .and_then(|mut out| out.write_all(serde_json::to_string(saved)?.as_bytes()))
        .and_then(|()| std::fs::rename(&new, file));
    if done.is_err() {
        std::fs::remove_file(&new).ok();
    }
    done
}

/// The last report, and what changed since then.
pub fn last(project: &Project) -> Result<(Report, Option<String>), String> {
    let text = std::fs::read(file(&project.root)?)
        .map_err(|_| "there is no report of this working copy yet: run dod check first")?;
    let saved: Saved = serde_json::from_slice(&text)
        .map_err(|_| "another version of dod wrote the last report: run dod check first")?;
    let mut report = saved.report;
    report.tag = saved.tag;
    report.last_line = saved.last_line;
    Ok((report, changed(&saved.state, &State::of(project)?)))
}
