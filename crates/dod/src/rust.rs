//! What the checks of Rust code share: when they are set aside, the pins, and the two sides.

use dod_core::{Pin, Status, ToolRun, is_rust, tool_status};

use crate::pins;
use crate::report::{Check, Fix, Listed, timed};
use crate::sides::Sides;
use crate::toolchain::Toolchain;

/// What was gathered once for all of them.
pub struct Rust {
    /// Every tracked file, for the rules to judge whether they apply.
    pub tracked: Vec<String>,
    pub files: Vec<String>,
    pub sides: Sides,
    pub toolchain: Toolchain,
}

pub struct Rule {
    pub name: &'static str,
    pub tool: &'static str,
    /// The programs that have to be of the pinned release.
    pub programs: &'static [&'static str],
    pub looser: fn(&Rust) -> Vec<Listed>,
    /// Runs the tool, which happens only when it is the pinned one.
    pub judge: fn(&Rust, Pin) -> Outcome,
}

/// What a tool that ran gave.
pub struct Outcome {
    pub status: Status,
    pub detail: String,
    /// The files it read, where that is known.
    pub files: Option<Vec<String>>,
    pub counts: Option<(usize, usize)>,
    pub log: String,
    pub fix: Option<Fix>,
    pub listed: Vec<Listed>,
    pub older: Vec<String>,
}

impl Outcome {
    pub fn new(status: Status, detail: String) -> Self {
        Self {
            status,
            detail,
            files: None,
            counts: None,
            log: String::new(),
            fix: None,
            listed: Vec::new(),
            older: Vec::new(),
        }
    }

    /// One that says no more in its first line than what its fix saw.
    pub fn refused(status: Status, fix: Fix, log: String) -> Self {
        Self {
            log,
            fix: Some(fix.clone()),
            ..Self::new(status, fix.saw)
        }
    }

    /// For a rule that compares with main, when main could not be found.
    pub fn no_main(tracked: &[String], pin: Pin, why: &str) -> Self {
        let fix = Fix {
            saw: format!("main was not found: {why}"),
            cause: "the settings and the findings of the change are judged beside main's".into(),
            write: "fetch the branch main with its history, such as by `git fetch --unshallow` \
                    in a shallow clone, then run dod check again"
                .into(),
        };
        Self::refused(
            tool_status(tracked, pin, None::<ToolRun>),
            fix,
            String::new(),
        )
    }
}

impl Rule {
    /// `rust` is `None` when no Rust file is tracked.
    pub fn check(&self, tracked: &[String], rust: Option<&Rust>) -> Check {
        let mut check = Check {
            rule: self.name,
            language: Some("Rust"),
            status: tool_status(tracked, Pin::Absent, None),
            detail: "no Rust file is tracked".into(),
            tool: self.tool,
            tool_version: None,
            files: Vec::new(),
            counts: None,
            ran: None,
            log: String::new(),
            fix: None,
            listed: Vec::new(),
            older_findings: Vec::new(),
        };
        let Some(rust) = rust else {
            return check;
        };
        check.files = rust.files.clone();
        check.listed = (self.looser)(rust);

        let change = &rust.sides.change.tree;
        let release = rust.toolchain.release(&change.root, self.programs);
        let pinned = pins::judge(&change.root, tracked, release, self);
        let log = if let Some(fix) = pinned.fix {
            check.status = tool_status(tracked, pinned.pin, None);
            check.detail = fix.saw.clone();
            check.fix = Some(fix);
            pinned.log
        } else {
            let (outcome, ran) = timed(|| (self.judge)(rust, pinned.pin));
            check.status = outcome.status;
            check.detail = outcome.detail;
            check.files = outcome.files.unwrap_or(check.files);
            check.counts = outcome.counts;
            check.ran = Some(ran);
            check.fix = outcome.fix;
            check.listed.extend(outcome.listed);
            check.older_findings = outcome.older;
            outcome.log
        };
        check.tool_version = pinned.version;
        check.log = rust.sides.plain(&log);
        check
    }
}

/// How many of the files hold none of the faults, and how many hold one.
pub fn counts<'a>(files: &[String], faulty: impl Iterator<Item = &'a str>) -> (usize, usize) {
    let faulty: std::collections::HashSet<&str> = faulty
        .filter(|file| files.iter().any(|name| name == file))
        .collect();
    (files.len() - faulty.len(), faulty.len())
}

pub fn only_rust(names: impl IntoIterator<Item = String>) -> Vec<String> {
    names.into_iter().filter(|name| is_rust(name)).collect()
}
