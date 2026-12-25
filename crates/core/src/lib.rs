//! Judges gathered facts. Nothing here reads a file, the clock, the environment or the network,
//! and `proofs/Rules/Judge.lean` holds a copy of every function: change both together.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Pass,
    Fail,
    DoesNotApply,
    NotRun,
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

pub fn exit_code(results: &[Status]) -> u8 {
    let passes = results
        .iter()
        .all(|status| matches!(status, Status::Pass | Status::DoesNotApply));
    if passes { 0 } else { 1 }
}
