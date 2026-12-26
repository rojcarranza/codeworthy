//! The format rule for any formatter: the code has to be laid out as the pinned formatter writes
//! it, under the change's settings and under main's.

use dod_core::{Pin, Status, ToolRun, stricter};

use crate::check::{Code, Outcome, counts};
use crate::languages;
use crate::report::Fix;

pub const RULE: &str = "format";

/// What a formatter gave under one side's settings.
pub struct Formatted {
    pub run: ToolRun,
    /// The files it would change, by the name they have in the change.
    pub would_change: Vec<String>,
    /// Whether it could read every file. One that it could not is in no list.
    pub is_complete: bool,
    /// The commands that lay those files out.
    pub commands: Vec<String>,
    pub log: String,
}

impl Formatted {
    pub fn unavailable(log: String) -> Self {
        Self {
            run: ToolRun::Unavailable,
            would_change: Vec::new(),
            is_complete: false,
            commands: Vec::new(),
            log,
        }
    }

    fn fix(&self, tool: &str) -> Fix {
        let (saw, write) = if self.commands.is_empty() {
            (
                format!("{tool} could not read the code"),
                "mend the error the log names, then run dod check again".into(),
            )
        } else {
            (
                format!("{tool} would change {}", self.would_change.join(", ")),
                format!("run {}", self.commands.join(" and ")),
            )
        };
        Fix {
            saw,
            cause: format!(
                "the code is not laid out as the pinned {tool} writes it, or {tool} cannot read it"
            ),
            write,
        }
    }
}

/// `mains` is `None` where main's settings are the change's own. `stops` says what may keep the
/// tool from its work.
pub fn judge<T>(
    code: &Code<T>,
    pin: Pin,
    tool: &str,
    own: Formatted,
    mains: Option<Formatted>,
    stops: &str,
) -> Outcome {
    let mains_run = mains.as_ref().map_or(own.run, |mains| mains.run);
    let status = code.status(pin, stricter(Some(own.run), Some(mains_run)));

    let (ran, fix) = match mains {
        Some(mains) if own.run == ToolRun::Clean => {
            let fix = mains_fix(tool, mains.fix(tool));
            (mains, fix)
        }
        _ => {
            let fix = own.fix(tool);
            (own, fix)
        }
    };
    match status {
        Status::Pass => {
            let language = languages::name(code.language);
            Outcome {
                counts: Some((code.files.len(), 0)),
                log: ran.log,
                ..Outcome::new(
                    status,
                    format!("{language} files read by {tool}: {}", code.files.len()),
                )
            }
        }
        Status::Fail => {
            let is_known = !ran.would_change.is_empty() && ran.is_complete;
            let changed = ran.would_change.iter().map(String::as_str);
            Outcome {
                counts: is_known.then(|| counts(&code.files, changed)),
                log: ran.log,
                fix: Some(fix),
                ..Outcome::new(
                    status,
                    format!("{tool} would change or cannot read the code"),
                )
            }
        }
        _ => {
            let fix = Fix {
                saw: format!("{tool} did not do its work"),
                cause: format!("{stops} stopped before the files were judged"),
                write: "mend what the log names, then run dod check again".into(),
            };
            Outcome::refused(status, fix, ran.log)
        }
    }
}

/// For code that only main's settings refuse.
fn mains_fix(tool: &str, fix: Fix) -> Fix {
    Fix {
        saw: format!("under main's settings, {}", fix.saw),
        cause: format!(
            "the change sets {tool} otherwise than main, and the code has to pass under both"
        ),
        write: format!("put main's {tool} settings back, then {}", fix.write),
    }
}

/// File names as a shell takes them. The leading "./" keeps a "-" from reading as an option.
pub fn quoted(files: &[String]) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "/._-".contains(c);
    let quoted = files.iter().map(|file| {
        if file.chars().all(plain) {
            format!("./{file}")
        } else {
            format!("'./{}'", file.replace('\'', r"'\''"))
        }
    });
    quoted.collect::<Vec<_>>().join(" ")
}
