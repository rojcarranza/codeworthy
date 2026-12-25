//! Judges gathered facts. Nothing here reads a file, the clock, the environment or the network,
//! and `proofs/Rules/Judge.lean` holds a copy of every function: change both together.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Pass,
    Fail,
    DoesNotApply,
    NotRun,
    /// Only a line someone wrote says so.
    Stated,
}

/// What running a tool on the files gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolRun {
    Clean,
    Findings,
    /// The tool was missing, or did not finish its work.
    Unavailable,
}

/// How the version of a tool stands against the project's pins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pin {
    Matches,
    Differs,
    /// No pin file names an exact version, so there is nothing to match.
    Absent,
}

/// `sources` holds, for each pin file that names exact versions of the tool, those versions.
/// Every file must allow the version found, so no file overrules another.
pub fn pin_state<V: AsRef<str>>(sources: &[Vec<V>], found: Option<&str>) -> Pin {
    if sources.is_empty() {
        return Pin::Absent;
    }
    let allows = |source: &Vec<V>| found.is_some_and(|f| source.iter().any(|v| v.as_ref() == f));
    if sources.iter().all(allows) {
        Pin::Matches
    } else {
        Pin::Differs
    }
}

pub fn is_rust(path: &str) -> bool {
    path.ends_with(".rs")
}

/// `tracked` holds every tracked file, so that no caller decides by itself that the rule is set
/// aside. `run` is `None` when the tool was not started.
pub fn format_status<P: AsRef<str>>(tracked: &[P], pin: Pin, run: Option<ToolRun>) -> Status {
    if !tracked.iter().any(|path| is_rust(path.as_ref())) {
        return Status::DoesNotApply;
    }
    if pin != Pin::Matches {
        return Status::NotRun;
    }
    match run {
        Some(ToolRun::Clean) => Status::Pass,
        Some(ToolRun::Findings) => Status::Fail,
        Some(ToolRun::Unavailable) | None => Status::NotRun,
    }
}

/// Whether every rule that applies was met by a check that ran.
pub fn done(results: &[Status]) -> bool {
    results
        .iter()
        .all(|status| matches!(status, Status::Pass | Status::DoesNotApply))
}

/// The rules met, out of the rules that apply. The caller leaves out the rules it did not check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Score {
    pub met: usize,
    pub of: usize,
}

pub fn score(results: &[Status]) -> Score {
    let count = |counts: fn(&Status) -> bool| results.iter().filter(|s| counts(s)).count();
    Score {
        met: count(|status| *status == Status::Pass),
        of: count(|status| *status != Status::DoesNotApply),
    }
}

/// The gate and the verdict read one answer, so they never differ.
pub fn exit_code(results: &[Status]) -> u8 {
    if done(results) { 0 } else { 1 }
}
