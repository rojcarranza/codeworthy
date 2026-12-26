//! Proven merge: whether the branch holds main's newest commit on GitHub, and what is missing
//! from the merge rule there, which is only listed.

use dod_core::{Age, Status, proven_merge_status, version};

use crate::files::Project;
use crate::github::{Host, Rule};
use crate::report::{Check, Fix, Listed};

pub const RULE: &str = "proven merge";

/// How this dod stands against its releases on GitHub, and the newest of them.
pub struct Standing {
    pub age: Age,
    pub newest: Option<String>,
}

impl Standing {
    pub fn of(host: &Host) -> Self {
        let released = host.releases.as_deref().ok();
        let newest = released.and_then(|tags| {
            let known = tags.iter().filter(|tag| version(tag).is_some());
            known.max_by_key(|tag| version(tag)).cloned()
        });
        Self {
            age: dod_core::age(env!("CARGO_PKG_VERSION"), released),
            newest,
        }
    }

    /// Why a dod that is not the newest one judges nothing.
    pub fn stop(&self) -> Option<Fix> {
        let newest = self.newest.as_deref().unwrap_or_default();
        (self.age == Age::Older).then(|| Fix {
            saw: format!(
                "dod {} is older than its newest release, {newest}",
                env!("CARGO_PKG_VERSION")
            ),
            cause: "every project answers to the newest version of the standard, so an older \
                    dod judges nothing"
                .into(),
            write: format!("install the release {newest} of dod, then run dod check again"),
        })
    }
}

/// Whether the branch holds main's newest commit on GitHub, or why that is not known.
pub fn holds(project: &Project, host: &Host) -> Result<bool, Fix> {
    let main = host.main.as_ref().map_err(|why| Fix {
        saw: format!("dod could not read main's newest commit: {why}"),
        cause: "only GitHub can say whether main moved on".into(),
        write: match &host.repository {
            Ok(_) if host.branch.is_some() => AGAIN.into(),
            Ok(_) => "run `git fetch origin`, then run dod check again".into(),
            Err(_) => "have the remote origin name the project on github.com, as in \
                       `git remote add origin https://github.com/<owner>/<name>`"
                .into(),
        },
    })?;
    project.holds(main.newest()).ok_or_else(|| Fix {
        saw: "the history here is cut short, so main's newest commit may be missing from it alone"
            .into(),
        cause: "only a whole history shows whether the branch holds all of main".into(),
        write: "run `git fetch --unshallow origin`, then run dod check again".into(),
    })
}

/// `holds` is whether the branch holds main's newest commit there, or why that is not known.
pub fn check(host: &Host, standing: &Standing, holds: &Result<bool, Fix>) -> Check {
    let status = proven_merge_status(standing.age, holds.as_ref().ok().copied());
    let main = host.main.as_ref().map_or("", |main| main.newest());
    let branch = host.branch.as_deref().unwrap_or("main");
    let rule = MergeRule::of(host);
    let (detail, fix) = match (status, holds) {
        (Status::Pass, _) => {
            let mut detail = format!("the branch holds main's newest commit on GitHub, {main}");
            if let Some(rule) = rule.as_ref().ok().filter(|rule| !rule.checks.is_empty()) {
                let checks = if rule.checks.len() == 1 {
                    "check"
                } else {
                    "checks"
                };
                let names = rule.checks.join(", ");
                detail.push_str(&format!(", and a merge there needs the {checks} {names}"));
            }
            (detail, None)
        }
        (_, Ok(false)) => {
            let fix = Fix {
                saw: format!("the branch lacks main's newest commit on GitHub, {main}"),
                cause: "main moved on after the branch began, and two changes that pass alone \
                        can fail together"
                    .into(),
                write: format!(
                    "run `git fetch origin {branch}`, bring the branch up to date with \
                     origin/{branch}, then run dod check again"
                ),
            };
            (fix.saw.clone(), Some(fix))
        }
        (_, Err(fix)) => (fix.saw.clone(), Some(fix.clone())),
        (_, Ok(true)) => {
            let why = host.releases.as_ref().err();
            let fix = Fix {
                saw: format!(
                    "dod could not learn its newest release: {}",
                    why.map_or("a release there names no version", String::as_str)
                ),
                cause: "a newer dod may ask for more, so this one's answer does not count".into(),
                write: AGAIN.into(),
            };
            (fix.saw.clone(), Some(fix))
        }
    };
    Check {
        rule: RULE,
        language: None,
        status,
        detail,
        tool: "dod",
        tool_version: Some(env!("CARGO_PKG_VERSION").into()),
        files: Vec::new(),
        counts: None,
        ran: Some(host.ran),
        log: String::new(),
        fix,
        listed: listed(host, branch, rule),
        older_findings: Vec::new(),
    }
}

const AGAIN: &str = "run dod check again with a network. For a private project, or past \
                         GitHub's limit of requests, set GH_TOKEN to a token that can read it";

/// What the active rulesets ask of a merge.
struct MergeRule<'a> {
    checks: Vec<&'a str>,
    /// What they leave open, each as GitHub names its setting.
    missing: Vec<&'static str>,
}

impl<'a> MergeRule<'a> {
    fn of(host: &'a Host) -> Result<Self, &'a String> {
        let rules = host.rules.as_ref()?;
        let has = |kind: &str| rules.iter().any(|rule| rule.kind == kind);
        let required = |rule: &&Rule| {
            rule.kind == "required_status_checks" && !rule.parameters.checks.is_empty()
        };
        let mut checks: Vec<&str> = rules
            .iter()
            .filter(required)
            .flat_map(|rule| rule.parameters.checks.iter().map(|c| c.context.as_str()))
            .collect();
        checks.sort_unstable();
        checks.dedup();
        let up_to_date = rules
            .iter()
            .filter(required)
            .any(|rule| rule.parameters.up_to_date);
        let settings = [
            (
                !checks.is_empty(),
                "Require status checks to pass, with the check that runs dod",
            ),
            (
                up_to_date,
                "Require branches to be up to date before merging",
            ),
            (has("deletion"), "Restrict deletions"),
            (has("non_fast_forward"), "Block force pushes"),
        ];
        let missing = settings.into_iter().filter(|(there, _)| !there);
        Ok(Self {
            missing: missing.map(|(_, setting)| setting).collect(),
            checks,
        })
    }
}

/// The merge rule's faults, which refuse nothing: only the project's owner can set it.
fn listed(host: &Host, branch: &str, rule: Result<MergeRule, &String>) -> Vec<Listed> {
    // Where the branch itself could not be read, the check already says why.
    let (Ok(repository), Ok(main)) = (&host.repository, &host.main) else {
        return Vec::new();
    };
    let rule = match rule {
        Ok(rule) => rule,
        Err(why) => {
            return vec![Listed {
                saw: format!("the merge rule on {branch} could not be read: {why}"),
                write: AGAIN.into(),
            }];
        }
    };
    if rule.missing.is_empty() {
        return Vec::new();
    }
    let settings = format!("https://github.com/{repository}/settings/rules");
    let missing = rule.missing.join("; ");
    vec![if main.classic() {
        Listed {
            saw: format!(
                "{branch} has classic branch protection, which dod cannot read, and its rulesets \
                 do not ask for: {missing}"
            ),
            write: format!(
                "add those to an active ruleset for {branch} at {settings}, which anyone can \
                 read, and then remove the classic protection"
            ),
        }
    } else {
        Listed {
            saw: match host.rules.as_ref().map(Vec::len) {
                Ok(0) => format!("no merge rule holds {branch} on GitHub"),
                _ => format!("the merge rule on {branch} does not ask for: {missing}"),
            },
            write: format!("set in an active ruleset for {branch} at {settings}: {missing}"),
        }
    }]
}
