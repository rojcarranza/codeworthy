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

pub fn is_rust(path: &str) -> bool {
    path.ends_with(".rs")
}

/// `tracked` holds every tracked file, so that no caller decides by itself that the rule is set
/// aside. `run` is `None` when the tool was not started.
pub fn format_status<P: AsRef<str>>(tracked: &[P], run: Option<ToolRun>) -> Status {
    if !tracked.iter().any(|path| is_rust(path.as_ref())) {
        return Status::DoesNotApply;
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
