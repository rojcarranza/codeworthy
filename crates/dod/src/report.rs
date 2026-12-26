//! One run's data, written as JSON for a machine and as text for a person.

use std::collections::BTreeMap;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use dod_core::{Age, Status, done, exit_code, rule_status, score};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::github::Answer;
use crate::proven_merge::{self, Standing};
use crate::standard;

const LEAVES_OUT: &str = "https://github.com/rojcarranza/dod/blob/main/docs/pass-leaves-out.md";

/// Why a rule refuses, and what mends it.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct Fix {
    pub saw: String,
    pub cause: String,
    pub write: String,
}

/// Named in the report, and no reason to refuse.
#[derive(Serialize)]
pub struct Listed {
    pub saw: String,
    pub write: String,
}

/// One check as it was gathered and judged.
pub struct Check {
    pub rule: &'static str,
    /// The test layer that a check of Tests run is about.
    pub layer: Option<&'static str>,
    /// `None` for a rule that is about no language.
    pub language: Option<&'static str>,
    pub status: Status,
    pub detail: String,
    pub tool: &'static str,
    pub tool_version: Option<String>,
    /// The files the check is about, whether or not the tool was started.
    pub files: Vec<String>,
    /// `None` when the tool was not started, or its output does not say.
    pub counts: Option<(usize, usize)>,
    /// When the tool was started, in Unix milliseconds, and for how long it ran.
    pub ran: Option<(u64, u64)>,
    pub log: String,
    pub fix: Option<Fix>,
    pub listed: Vec<Listed>,
    /// Findings that main has too, each with its place in the change.
    pub older_findings: Vec<String>,
}

impl Check {
    /// A check that says nothing yet, and so counts as not run.
    pub fn new(rule: &'static str, language: Option<&'static str>, tool: &'static str) -> Self {
        Self {
            rule,
            layer: None,
            language,
            status: Status::NotRun,
            detail: String::new(),
            tool,
            tool_version: (tool == "dod").then(|| env!("CARGO_PKG_VERSION").into()),
            files: Vec::new(),
            counts: None,
            ran: None,
            log: String::new(),
            fix: None,
            listed: Vec::new(),
            older_findings: Vec::new(),
        }
    }

    /// A check that was not started, because something stopped the run.
    pub fn stopped(
        rule: &'static str,
        language: Option<&'static str>,
        tool: &'static str,
        why: &Fix,
    ) -> Self {
        let fix = why.clone();
        Self {
            detail: fix.saw.clone(),
            fix: Some(fix),
            ..Self::new(rule, language, tool)
        }
    }
}

/// Does the work, and says when it began, in Unix milliseconds, and for how long it ran.
pub fn timed<T>(work: impl FnOnce() -> T) -> (T, (u64, u64)) {
    let started = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as u64);
    let timer = Instant::now();
    let done = work();
    (done, (started, timer.elapsed().as_millis() as u64))
}

/// The result of each rule that was checked, in the order of its first check.
pub fn results(checks: &[Check]) -> Vec<(&'static str, Status)> {
    let mut rules: Vec<(&str, Vec<Status>)> = Vec::new();
    for check in checks {
        match rules.iter_mut().find(|(rule, _)| *rule == check.rule) {
            Some((_, statuses)) => statuses.push(check.status),
            None => rules.push((check.rule, vec![check.status])),
        }
    }
    let rules = rules.into_iter();
    rules
        .map(|(rule, statuses)| (rule, rule_status(&statuses)))
        .collect()
}

/// What the gate counts: one result for each rule.
pub fn code(checks: &[Check]) -> u8 {
    let results: Vec<Status> = results(checks).iter().map(|(_, s)| *s).collect();
    exit_code(&results)
}

/// What a run knows beside its checks.
pub struct Run {
    pub commit: Option<String>,
    /// The commit of main that the change is judged beside.
    pub main: Option<String>,
    pub uncommitted: bool,
    pub lines: BTreeMap<String, u64>,
    pub standing: Standing,
    /// What was asked of the host, and what came back.
    pub answers: Vec<Answer>,
    /// Whether `--static` asked for no more than the first stage.
    pub only_static: bool,
    /// The exit code of a gate that holds what was asked for.
    pub code: u8,
}

#[derive(Serialize)]
pub struct Report {
    dod: &'static str,
    newest_release: NewestRelease,
    system: String,
    commit: Option<String>,
    main: Option<String>,
    uncommitted: bool,
    /// `static` for a run of the first stage alone, which is no gate.
    stages: &'static str,
    checks: Vec<CheckEntry>,
    rules: Vec<Rule>,
    verdict: &'static str,
    left: Vec<&'static str>,
    score: ScoreEntry,
    does_not_apply: Vec<&'static str>,
    languages_judged: Vec<&'static str>,
    unjudged: Vec<Unjudged>,
    rules_for_agents: Vec<String>,
    leaves_out: &'static str,
    /// What the host answered, by the checksum of each answer.
    answers: Vec<Answer>,
    #[serde(skip)]
    last_line: &'static str,
}

#[derive(Serialize)]
struct NewestRelease {
    /// `newest`, `older` or `unknown`, for the dod that wrote this report.
    this_dod: &'static str,
    /// `None` when no release is known.
    tag: Option<String>,
}

#[derive(Serialize)]
struct CheckEntry {
    rule: &'static str,
    layer: Option<&'static str>,
    language: Option<&'static str>,
    result: &'static str,
    detail: String,
    tool: &'static str,
    tool_version: Option<String>,
    files: Vec<String>,
    passed: Option<usize>,
    failed: Option<usize>,
    started_ms: Option<u64>,
    duration_ms: Option<u64>,
    log: String,
    log_sha256: String,
    fix: Option<Fix>,
    listed: Vec<Listed>,
    older_findings: Vec<String>,
}

#[derive(Serialize)]
struct Rule {
    rule: String,
    /// `unchecked` for a rule this dod does not check, which the verdict and score leave out.
    result: &'static str,
    asks: &'static str,
    met_when: &'static str,
}

#[derive(Serialize)]
struct ScoreEntry {
    met: usize,
    of: usize,
}

#[derive(Serialize)]
struct Unjudged {
    language: String,
    lines: u64,
    /// Of the non-blank lines of all tracked code.
    share_percent: u64,
}

fn word(status: Status) -> &'static str {
    match status {
        Status::Pass => "pass",
        Status::Fail => "fail",
        Status::DoesNotApply => "does not apply",
        Status::NotRun => "not run",
        Status::Stated => "stated",
    }
}

impl Report {
    pub fn new(run: Run, checks: Vec<Check>) -> Self {
        let judged = results(&checks);
        let results: Vec<Status> = judged.iter().map(|(_, status)| *status).collect();
        let named = |keep: fn(Status) -> bool| {
            judged
                .iter()
                .filter(|(_, status)| keep(*status))
                .map(|(rule, _)| *rule)
                .collect::<Vec<_>>()
        };
        let score = score(&results);

        let total: u64 = run.lines.values().sum();
        let mut judged_languages: Vec<&'static str> = checks
            .iter()
            .filter(|c| !c.files.is_empty())
            .filter_map(|c| c.language)
            .collect();
        judged_languages.sort_unstable();
        judged_languages.dedup();
        let unjudged = run
            .lines
            .iter()
            .filter(|(language, _)| !checks.iter().any(|c| c.language == Some(language)))
            .map(|(language, lines)| Unjudged {
                language: language.clone(),
                lines: *lines,
                share_percent: (lines * 100 + total / 2)
                    .checked_div(total)
                    .unwrap_or_default(),
            })
            .collect();

        let rules = standard::rules()
            .into_iter()
            .map(|rule| Rule {
                result: judged
                    .iter()
                    .find(|(judged, _)| *judged == rule.name)
                    .map_or("unchecked", |(_, status)| word(*status)),
                rule: rule.name,
                asks: rule.asks,
                met_when: rule.met_when,
            })
            .collect();

        Self {
            dod: env!("CARGO_PKG_VERSION"),
            newest_release: NewestRelease {
                this_dod: match run.standing.age {
                    Age::Newest => "newest",
                    Age::Older => "older",
                    Age::Unknown => "unknown",
                },
                tag: run.standing.newest,
            },
            system: system(),
            commit: run.commit,
            main: run.main,
            uncommitted: run.uncommitted,
            stages: if run.only_static { "static" } else { "all" },
            verdict: if done(&results) { "done" } else { "not done" },
            left: named(|status| !done(&[status])),
            score: ScoreEntry {
                met: score.met,
                of: score.of,
            },
            does_not_apply: named(|status| status == Status::DoesNotApply),
            languages_judged: judged_languages,
            unjudged,
            rules,
            checks: checks.into_iter().map(entry).collect(),
            rules_for_agents: standard::rules_for_agents()
                .into_iter()
                .map(|rule| rule.name)
                .collect(),
            leaves_out: LEAVES_OUT,
            answers: run.answers,
            last_line: if run.only_static && run.code == 0 {
                "the first stage passes. The gate is `dod check`"
            } else {
                last_line(run.code == 0)
            },
        }
    }

    pub fn json(&self) -> String {
        let mut json = serde_json::to_string_pretty(self).expect("the report has only text keys");
        json.push('\n');
        json
    }

    pub fn text(&self) -> String {
        let mut out = Vec::new();
        for (at, check) in self.checks.iter().enumerate() {
            if check.result == word(Status::DoesNotApply) {
                out.extend(self.set_aside(check));
                continue;
            }
            let before = || self.checks[..at].iter().filter(|c| c.rule == check.rule);
            // One reason, such as a broken marker, may keep every tool of a rule from running.
            let is_said = |c: &CheckEntry| c.detail == check.detail && c.layer == check.layer;
            if check.duration_ms.is_none() && before().any(is_said) {
                continue;
            }
            let words = self.rules.iter().find(|r| r.rule == check.rule);
            let is_first = !before().any(|c| c.fix.is_some());
            let words = words.filter(|_| is_first).map(|r| (r.asks, r.met_when));
            // One reason keeps every layer of the later stages from running.
            let is_new = !before().any(|c| c.fix == check.fix);
            let fix = check.fix.as_ref().filter(|_| is_new);
            let answers = self.answers.iter().filter(|a| a.status.is_some()).count();
            let answers = (check.rule == proven_merge::RULE).then_some(answers);
            out.extend(check.lines(words, fix, answers));
        }
        out.push(String::new());
        out.push(self.verdict_line());
        out.push(format!(
            "score: {} of {} rules met",
            self.score.met, self.score.of
        ));
        if !self.does_not_apply.is_empty() {
            out.push(format!(
                "does not apply, left out of the score: {}",
                self.does_not_apply.join(", ")
            ));
        }
        let unchecked: Vec<&str> = self
            .rules
            .iter()
            .filter(|r| r.result == "unchecked")
            .map(|r| r.rule.as_str())
            .collect();
        out.push(format!(
            "not checked, left out of the verdict and the score ({} rules): {}",
            unchecked.len(),
            unchecked.join(", ")
        ));
        if !self.unjudged.is_empty() {
            let names: Vec<&str> = self.unjudged.iter().map(|u| u.language.as_str()).collect();
            out.push(format!(
                "not judged: no rule but files and secrets was checked on the code in {}",
                names.join(", ")
            ));
        }
        out.push("rules for agents, not checked:".into());
        out.extend(self.rules_for_agents.iter().map(|r| format!("  - {r}")));
        out.push(format!("what a pass leaves out: {}", self.leaves_out));
        out.push(self.release_line());
        let commit = judged_commit(self.commit.as_deref(), self.uncommitted);
        let main = match &self.main {
            Some(main) => format!("main {main}"),
            None => "no main found".into(),
        };
        out.push(format!(
            "dod {} on {}, {commit}, {main}",
            self.dod, self.system
        ));
        out.push(self.last_line.into());
        out.push(String::new());
        out.join("\n")
    }

    /// One line for a rule whose every check is set aside, at the first of them. In a rule that
    /// applies, a check for a language the project does not hold says nothing.
    fn set_aside(&self, check: &CheckEntry) -> Option<String> {
        let checks = || self.checks.iter().filter(|other| other.rule == check.rule);
        if !self.does_not_apply.contains(&check.rule) || !std::ptr::eq(checks().next()?, check) {
            return None;
        }
        let mut languages: Vec<&str> = checks().filter_map(|other| other.language).collect();
        languages.dedup();
        let why = if languages.is_empty() {
            check.detail.clone()
        } else {
            format!("no {} file is tracked", languages.join(" or "))
        };
        Some(format!("{}: {}: {why}", check.rule, check.result))
    }

    fn release_line(&self) -> String {
        let newest = match (self.newest_release.this_dod, &self.newest_release.tag) {
            ("unknown", _) => {
                "not known, so no change to the standard's block in AGENTS.md is listed"
            }
            (_, Some(tag)) => tag,
            (_, None) => "none yet",
        };
        format!("newest release of dod: {newest}")
    }

    /// Done, or exactly what is left. It names no unchecked rule.
    fn verdict_line(&self) -> String {
        let unjudged: Vec<String> = self
            .unjudged
            .iter()
            .map(|u| {
                let share = match u.share_percent {
                    0 => "under 1".into(),
                    share => share.to_string(),
                };
                format!("{} ({share}% of the code)", u.language)
            })
            .collect();
        let unjudged = unjudged.join(", ");
        let mut line = format!("verdict: {}", self.verdict);
        if !self.left.is_empty() {
            line.push_str(&format!(". Left: {}", self.left.join(", ")));
        } else if !unjudged.is_empty() {
            let checked = match self.languages_judged.join(", ") {
                none if none.is_empty() => "none".into(),
                checked => checked,
            };
            line.push_str(&format!(" for the languages checked: {checked}"));
        }
        if !unjudged.is_empty() {
            line.push_str(&format!(". Not judged: {unjudged}"));
        }
        line
    }
}

/// What `dod release` prints: the checks of the one rule it judges, with no verdict on the others.
pub fn release_text(checks: Vec<Check>, commit: Option<&str>, uncommitted: bool) -> String {
    let passed = code(&checks) == 0;
    let rules = standard::rules();
    let mut out = Vec::new();
    let mut has_fix = false;
    for check in checks {
        let words = rules
            .iter()
            .find(|rule| rule.name == check.rule && !has_fix);
        has_fix |= check.fix.is_some();
        let check = entry(check);
        let words = words.map(|rule| (rule.asks, rule.met_when));
        out.extend(check.lines(words, check.fix.as_ref(), None));
    }
    out.push(String::new());
    out.push(format!(
        "dod {} on {}, {}",
        env!("CARGO_PKG_VERSION"),
        system(),
        judged_commit(commit, uncommitted)
    ));
    out.push(last_line(passed).into());
    out.push(String::new());
    out.join("\n")
}

fn system() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}

fn judged_commit(commit: Option<&str>, uncommitted: bool) -> String {
    match commit {
        Some(commit) if uncommitted => format!("commit {commit} with uncommitted changes"),
        Some(commit) => format!("commit {commit}"),
        None => "no commit yet".into(),
    }
}

fn last_line(passed: bool) -> &'static str {
    if passed { "pass" } else { "refused" }
}

impl CheckEntry {
    /// `words` are what the check's rule asks, and when it is met. They stand above the `fix`,
    /// which is `None` where a check before this one said it already. `answers` is how many GitHub
    /// gave a check that reads those and no files.
    fn lines(
        &self,
        words: Option<(&str, &str)>,
        fix: Option<&Fix>,
        answers: Option<usize>,
    ) -> Vec<String> {
        let layer = self.layer.map(|layer| format!(", {layer}"));
        let mut out = vec![format!(
            "{}{}: {}: {}",
            self.rule,
            layer.unwrap_or_default(),
            self.result,
            self.detail
        )];
        if let Some(took) = self.duration_ms {
            let version = self
                .tool_version
                .as_deref()
                .unwrap_or("of no known version");
            let read = match answers {
                None => count(self.files.len(), "file"),
                Some(answers) => format!("{} from GitHub", count(answers, "answer")),
            };
            out.push(format!(
                "  {} {version} read {read} in {took} ms",
                self.tool
            ));
        }
        if let Some(fix) = fix {
            if let Some((asks, met_when)) = words {
                out.push(format!("  asks: {asks}"));
                out.push(format!("  met when: {met_when}"));
            }
            out.push(format!("  saw: {}", fix.saw));
            out.push(format!("  cause: {}", fix.cause));
            out.push(format!("  write: {}", fix.write.replace('\n', "\n    ")));
        }
        for listed in &self.listed {
            out.push(format!("  listed: {}", listed.saw.replace('\n', "\n    ")));
            let write = listed.write.replace('\n', "\n      ");
            out.push(format!("    write: {write}"));
        }
        if !self.older_findings.is_empty() {
            out.push(format!(
                "  older findings, which main has too: {}",
                self.older_findings.len()
            ));
        }
        if !self.log.trim().is_empty() {
            out.push("  log:".into());
            out.extend(self.log.trim_end().lines().map(|l| format!("    {l}")));
        }
        out
    }
}

fn count(count: usize, what: &str) -> String {
    match count {
        1 => format!("1 {what}"),
        count => format!("{count} {what}s"),
    }
}

/// The SHA-256 of some bytes, in hexadecimal.
pub fn checksum(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    hash.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn entry(check: Check) -> CheckEntry {
    let log_sha256 = checksum(check.log.as_bytes());
    CheckEntry {
        rule: check.rule,
        layer: check.layer,
        language: check.language,
        result: word(check.status),
        detail: check.detail,
        tool: check.tool,
        tool_version: check.tool_version,
        files: check.files,
        passed: check.counts.map(|(passed, _)| passed),
        failed: check.counts.map(|(_, failed)| failed),
        started_ms: check.ran.map(|(started, _)| started),
        duration_ms: check.ran.map(|(_, took)| took),
        log: check.log,
        log_sha256,
        fix: check.fix,
        listed: check.listed,
        older_findings: check.older_findings,
    }
}
