//! The format rule on Rust files: gathers the pins, the version and the run, and words the fix.

use std::path::Path;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use dod_core::{Pin, Status, ToolRun, format_status, pin_state};

use crate::report::{Check, Fix};
use crate::{pins, rustfmt};

/// What was gathered about the Rust files.
struct Judged {
    pin: Pin,
    version: Option<String>,
    /// Why the tool is not the pinned one, naming both versions, and what mends that.
    unpinned: Option<(String, String)>,
    run: Option<ToolRun>,
    ran: Option<(u64, u64)>,
    /// The files rustfmt would change, by edition, where its output says.
    would_change: Vec<(String, Vec<String>)>,
    log: String,
}

pub fn rust(root: &Path, tracked: &[String]) -> Check {
    let files: Vec<&String> = tracked.iter().filter(|p| dod_core::is_rust(p)).collect();
    let judged = (!files.is_empty()).then(|| judge(root, tracked, &files));
    let pin = judged.as_ref().map_or(Pin::Absent, |j| j.pin);
    let status = format_status(tracked, pin, judged.as_ref().and_then(|j| j.run));
    let judged = judged.unwrap_or(Judged {
        pin,
        version: None,
        unpinned: None,
        run: None,
        ran: None,
        would_change: Vec::new(),
        log: String::new(),
    });
    let changed: Vec<&str> = judged
        .would_change
        .iter()
        .flat_map(|(_, files)| files.iter().map(String::as_str))
        .collect();

    let (detail, counts, fix) = match status {
        Status::Pass => (
            format!("Rust files read by rustfmt: {}", files.len()),
            Some((files.len(), 0)),
            None,
        ),
        Status::Fail => {
            let detail = "rustfmt would change or cannot read the code";
            let fix = fail_fix(root, tracked, &judged.would_change);
            // A file rustfmt cannot read is in no list, so no count would be right.
            let counts = (!changed.is_empty() && !judged.log.contains("error"))
                .then(|| (files.len() - changed.len(), changed.len()));
            (detail.into(), counts, Some(fix))
        }
        Status::DoesNotApply => ("no Rust file is tracked".into(), None, None),
        Status::NotRun | Status::Stated => {
            let fix = judged.unpinned.map_or_else(
                || Fix {
                    saw: "rustfmt did not do its work".into(),
                    cause: "rustfmt, or reading the edition it needs, stopped before the files \
                            were judged"
                        .into(),
                    write: "mend what the log names, then run dod check again".into(),
                },
                |(saw, write)| Fix {
                    saw,
                    cause: "the format check counts only from the rustfmt of the Rust release \
                            that the project pins"
                        .into(),
                    write,
                },
            );
            (fix.saw.clone(), None, Some(fix))
        }
    };
    Check {
        rule: "format",
        language: "Rust",
        status,
        detail,
        tool: "rustfmt",
        tool_version: judged.version,
        files: files.into_iter().cloned().collect(),
        counts,
        ran: judged.ran,
        log: judged.log,
        fix,
    }
}

fn fail_fix(root: &Path, tracked: &[String], would_change: &[(String, Vec<String>)]) -> Fix {
    let cause =
        "the code is not laid out as the pinned rustfmt writes it, or rustfmt cannot read it";
    // A project's own settings may turn formatting off, and the command would then do nothing.
    let off = ["rustfmt.toml", ".rustfmt.toml"].iter().any(|name| {
        tracked.iter().any(|path| path == name)
            && std::fs::read_to_string(root.join(name))
                .is_ok_and(|text| text.contains("disable_all_formatting"))
    });
    let config = if off {
        " --config disable_all_formatting=false"
    } else {
        ""
    };
    let commands: Vec<String> = would_change
        .iter()
        .map(|(edition, files)| {
            let files: Vec<String> = files.iter().map(|file| quoted(file)).collect();
            format!("`rustfmt --edition {edition}{config} {}`", files.join(" "))
        })
        .collect();
    let (saw, write) = if commands.is_empty() {
        (
            "rustfmt could not read the code".into(),
            "mend the error the log names, then run dod check again".into(),
        )
    } else {
        let files: Vec<&str> = would_change
            .iter()
            .flat_map(|(_, files)| files.iter().map(String::as_str))
            .collect();
        (
            format!("rustfmt would change {}", files.join(", ")),
            format!("run {}", commands.join(" and ")),
        )
    };
    Fix {
        saw,
        cause: cause.into(),
        write,
    }
}

/// A file name as a shell takes it. The leading "./" keeps a "-" from reading as an option.
fn quoted(file: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "/._-".contains(c);
    if file.chars().all(plain) {
        format!("./{file}")
    } else {
        format!("'./{}'", file.replace('\'', r"'\''"))
    }
}

/// rustfmt runs only when it is the pinned one.
fn judge(root: &Path, tracked: &[String], files: &[&String]) -> Judged {
    let sources = pins::rust(root, tracked);
    let release = rustfmt::release(root);
    let found = release.as_deref().ok();
    let exact: Vec<(&str, Vec<&str>)> = sources
        .iter()
        .flatten()
        .map(|source| (source.file, source.exact()))
        .filter(|(_, versions)| !versions.is_empty())
        .collect();
    let versions: Vec<Vec<&str>> = exact.iter().map(|(_, v)| v.clone()).collect();
    let pin = match sources {
        Ok(_) => pin_state(&versions, found),
        // A file that cannot be read may pin another version, so the others do not count.
        Err(_) => Pin::Absent,
    };

    let version = found.map(String::from);
    let found = found.unwrap_or("no version");
    let unpinned = match (&sources, pin) {
        (_, Pin::Matches) => None,
        (Err(why), _) => Some((why.clone(), "mend that pin file and commit it".into())),
        (Ok(_), Pin::Differs) => {
            let pinned: Vec<String> = exact
                .iter()
                .map(|(file, versions)| format!("{} ({file})", versions.join(" or ")))
                .collect();
            let agreed = versions[0]
                .iter()
                .find(|version| versions.iter().all(|all| all.contains(version)));
            let write = match agreed {
                Some(pinned) => format!(
                    "install Rust {pinned} with its rustfmt, and have its rustc and rustfmt \
                     first on the search path"
                ),
                None => "make every pin file name the same Rust release".into(),
            };
            let saw = format!("pinned Rust {}, found {found}", pinned.join(" and "));
            Some((saw, write))
        }
        (Ok(sources), Pin::Absent) => {
            let loose: String = sources
                .iter()
                .map(|source| format!("; {} says {}", source.file, source.named()))
                .collect();
            let release = version
                .as_deref()
                .unwrap_or("<three numbers, such as 1.97.0>");
            let write = format!(
                "`channel = \"{release}\"` under `[toolchain]` in rust-toolchain.toml, \
                 and commit it"
            );
            Some((
                format!("no tracked pin file names an exact Rust version, found {found}{loose}"),
                write,
            ))
        }
    };

    let mut judged = Judged {
        pin,
        version,
        unpinned,
        run: None,
        ran: None,
        would_change: Vec::new(),
        log: String::new(),
    };
    match (pin, release) {
        (Pin::Matches, _) => {
            let started = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |since| since.as_millis() as u64);
            let timer = Instant::now();
            let outcome = rustfmt::check(root, files);
            judged.ran = Some((started, timer.elapsed().as_millis() as u64));
            judged.run = Some(outcome.run);
            judged.would_change = outcome.would_change;
            judged.log = outcome.log;
        }
        (_, Err(why)) => judged.log = why,
        (_, Ok(_)) => {}
    }
    // The log names files from the project's root, so it reads the same from any checkout.
    judged.log = judged.log.replace(&format!("{}/", root.display()), "");
    judged
}
