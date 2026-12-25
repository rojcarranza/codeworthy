mod files;
mod pins;
mod rustfmt;

use std::path::Path;
use std::process::ExitCode;

use dod_core::{Pin, Status, ToolRun, exit_code, format_status, pin_state};

const USAGE: &str = "usage: dod check";
/// The run could not judge, which is neither a pass nor a refusal.
const COULD_NOT_JUDGE: u8 = 2;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args != ["check"] {
        eprintln!("{USAGE}");
        return ExitCode::from(COULD_NOT_JUDGE);
    }
    match check() {
        Ok(code) => ExitCode::from(code),
        Err(why) => {
            eprintln!("dod could not judge: {why}");
            ExitCode::from(COULD_NOT_JUDGE)
        }
    }
}

fn check() -> Result<u8, String> {
    let project = files::Project::open()?;
    let tracked = project.tracked()?;
    let rust: Vec<&String> = tracked.iter().filter(|p| dod_core::is_rust(p)).collect();
    let judged = (!rust.is_empty()).then(|| judge_rust(&project.root, &tracked, &rust));
    let pin = judged.as_ref().map_or(Pin::Absent, |j| j.pin);
    let status = format_status(&tracked, pin, judged.as_ref().and_then(|j| j.run));
    let (unpinned, log) = judged.map(|j| (j.unpinned, j.log)).unwrap_or_default();

    let (word, detail) = match status {
        Status::Pass => (
            "pass",
            format!("Rust files read by rustfmt: {}", rust.len()),
        ),
        Status::Fail => (
            "fail",
            "rustfmt would change or cannot read the code".into(),
        ),
        Status::DoesNotApply => ("does not apply", "no Rust file is tracked".into()),
        Status::NotRun => (
            "not run",
            unpinned.unwrap_or_else(|| "rustfmt did not do its work".into()),
        ),
    };
    println!("format: {word}: {detail}");
    if !log.is_empty() {
        println!("{}", log.trim_end());
    }
    println!("Only the format of Rust files is checked. No other rule is checked yet.");
    let code = exit_code(&[status]);
    println!("{}", if code == 0 { "pass" } else { "refused" });
    Ok(code)
}

/// What was gathered about the Rust files: the pins, the version found and the run.
struct Judged {
    pin: Pin,
    /// Why the tool is not the pinned one, naming both versions.
    unpinned: Option<String>,
    run: Option<ToolRun>,
    log: String,
}

/// rustfmt runs only when it is the pinned one.
fn judge_rust(root: &Path, tracked: &[String], files: &[&String]) -> Judged {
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

    let found = found.unwrap_or("no version");
    let unpinned = match (&sources, pin) {
        (_, Pin::Matches) => None,
        (Err(why), _) => Some(why.clone()),
        (Ok(_), Pin::Differs) => {
            let pinned: Vec<String> = exact
                .iter()
                .map(|(file, versions)| format!("{} ({file})", versions.join(" or ")))
                .collect();
            Some(format!(
                "pinned Rust {}, found {found}",
                pinned.join(" and ")
            ))
        }
        (Ok(sources), Pin::Absent) => {
            let loose: String = sources
                .iter()
                .map(|source| format!("; {} says {}", source.file, source.named()))
                .collect();
            Some(format!(
                "no tracked pin file names an exact Rust version, found {found}{loose}"
            ))
        }
    };

    let (run, log) = match (pin, release) {
        (Pin::Matches, _) => {
            let outcome = rustfmt::check(root, files);
            (Some(outcome.run), outcome.log)
        }
        (_, Err(why)) => (None, why),
        (_, Ok(_)) => (None, String::new()),
    };
    Judged {
        pin,
        unpinned,
        run,
        log,
    }
}
