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

/// Judges Format, Types and Lint. `tracked` holds every tracked file, so that no caller decides by
/// itself that the rule is set aside. `run` is `None` when the tool was not started.
pub fn tool_status<P: AsRef<str>>(tracked: &[P], pin: Pin, run: Option<ToolRun>) -> Status {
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

/// One tool's run on the change under the change's own settings and under main's. The findings of
/// both count, and a run that did not finish never counts as clean.
pub fn stricter(own: Option<ToolRun>, mains: Option<ToolRun>) -> Option<ToolRun> {
    match (own, mains) {
        (Some(ToolRun::Findings), _) | (_, Some(ToolRun::Findings)) => Some(ToolRun::Findings),
        (Some(ToolRun::Clean), run) => run,
        (run, _) => run,
    }
}

/// What makes two findings the same one: the check's name, the file under the name it has in the
/// change, and the text of the flagged line. A line number is left out, since a line may move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub check: String,
    pub file: String,
    pub line: String,
}

impl AsRef<Finding> for Finding {
    fn as_ref(&self) -> &Finding {
        self
    }
}

/// The change's findings that main lacks. Each finding of main pairs with one of the change at
/// most, so a second copy of an old fault is new.
pub fn new_findings<'a, F: AsRef<Finding>>(change: &'a [F], main: &[F]) -> Vec<&'a F> {
    let mut unpaired: Vec<&Finding> = main.iter().map(AsRef::as_ref).collect();
    change
        .iter()
        .filter(
            |finding| match unpaired.iter().position(|old| *old == (*finding).as_ref()) {
                Some(old) => {
                    unpaired.remove(old);
                    false
                }
                None => true,
            },
        )
        .collect()
}

/// Lint judges the change against main. A side is `None` when its findings are not known.
pub fn lint_run<F: AsRef<Finding>>(change: Option<&[F]>, main: Option<&[F]>) -> Option<ToolRun> {
    let (change, main) = (change?, main?);
    Some(if new_findings(change, main).is_empty() {
        ToolRun::Clean
    } else {
        ToolRun::Findings
    })
}

/// `own` and `mains` are the change's findings under its own settings and under main's.
pub fn lint_status<P: AsRef<str>, F: AsRef<Finding>>(
    tracked: &[P],
    pin: Pin,
    own: Option<&[F]>,
    mains: Option<&[F]>,
    main: Option<&[F]>,
) -> Status {
    let run = stricter(lint_run(own, main), lint_run(mains, main));
    tool_status(tracked, pin, run)
}

/// The two lines the standard's block stands between in a rule file.
pub const BLOCK_START: &str = "<!-- dod:standard start -->";
pub const BLOCK_END: &str = "<!-- dod:standard end -->";

/// A line of the rule file that has to do with the block's markers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Start,
    End,
    /// It names the markers and is neither of them, such as a marker with a slip in it.
    Broken,
}

/// Nothing is trimmed: a line that is almost a marker reads as a broken one, so that a slip in
/// both markers never reads as a rule file with no block.
pub fn mark(line: &str) -> Option<Mark> {
    if line == BLOCK_START {
        Some(Mark::Start)
    } else if line == BLOCK_END {
        Some(Mark::End)
    } else if line.to_ascii_lowercase().contains("dod:standard") {
        Some(Mark::Broken)
    } else {
        None
    }
}

/// How the standard's block stands in the rule file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block {
    /// One start marker and then one end marker, whatever the text between them says.
    Marked,
    Absent,
    /// The standard's text cannot be told from the project's.
    Broken,
}

pub fn block_state<L: AsRef<str>>(lines: &[L]) -> Block {
    let marks: Vec<Mark> = lines.iter().filter_map(|l| mark(l.as_ref())).collect();
    match marks[..] {
        [] => Block::Absent,
        [Mark::Start, Mark::End] => Block::Marked,
        _ => Block::Broken,
    }
}

/// `None` is a rule file that could not be read, which may hold a broken marker.
pub fn rule_file_status(block: Option<Block>) -> Status {
    match block {
        Some(Block::Marked | Block::Absent) => Status::Pass,
        Some(Block::Broken) | None => Status::NotRun,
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
