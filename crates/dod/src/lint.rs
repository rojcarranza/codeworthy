//! The lint rule on Rust files: clippy on the change and on main, and on the change once more
//! under main's settings where they differ. Only a finding that main lacks refuses.

use dod_core::{Finding, Pin, Status, ToolRun, is_rust, lint_status, new_findings};

use crate::cargo::{self, Found, Ran, Tool};
use crate::levels::Levels;
use crate::report::{Fix, Listed};
use crate::rust::{Outcome, Rule, Rust, counts, only_rust};
use crate::toolchain::text;

pub const RULE: Rule = Rule {
    name: "lint",
    tool: "clippy",
    programs: &["clippy-driver", "cargo-clippy", "cargo"],
    looser: |rust| {
        let change = &rust.sides.change;
        let help = rust
            .toolchain
            .command(&change.tree.root, "clippy-driver")
            .args(["-W", "help"])
            .output();
        let levels = Levels::read(&help.map(|out| text(&out)).unwrap_or_default());
        change.settings.looser_lints(&levels)
    },
    judge,
};

fn judge(rust: &Rust, pin: Pin) -> Outcome {
    let sides = &rust.sides;
    let change = &sides.change.tree;
    let main = match &sides.main {
        Ok(main) => main,
        Err(why) => return Outcome::no_main(&rust.tracked, pin, why),
    };
    let clippy = |tree, strict| cargo::run(&rust.toolchain, tree, Tool::Clippy(strict));

    let has_rust = main.side.tree.tracked.iter().any(|name| is_rust(name));
    let on_main = has_rust.then(|| clippy(&main.side.tree, &[]));
    let is_main_built = on_main.as_ref().is_none_or(|ran| ran.run == ToolRun::Clean);
    let mut old = on_main.map(|ran| ran.found).unwrap_or_default();
    for Found { finding, .. } in &mut old {
        if let Some(moved) = main.renames.get(&finding.file) {
            finding.file.clone_from(moved);
        }
    }
    let own = clippy(change, &[]);
    let mains = sides
        .under_main
        .as_ref()
        .filter(|under_main| under_main.lint)
        .map(|under_main| clippy(&under_main.tree, &under_main.settings.strict));
    let mains = mains.as_ref().unwrap_or(&own);

    // Where a build stopped, the findings are not all known.
    let known = |ran: &'_ Ran| ran.run == ToolRun::Clean;
    let status = lint_status(
        &rust.tracked,
        pin,
        known(&own).then_some(&own.found[..]),
        known(mains).then_some(&mains.found[..]),
        // A main that does not build gives what it can. Without that no change could mend it.
        Some(&old[..]),
    );
    let new = new_findings(&own.found, &old);
    let only_mains: Vec<&Found> = new_findings(&mains.found, &old)
        .into_iter()
        .filter(|found| !new.iter().any(|own| own.is(found)))
        .collect();

    let mut outcome = match status {
        Status::Pass => {
            let files = only_rust(own.read.clone());
            Outcome {
                counts: Some((files.len(), 0)),
                ..Outcome::new(
                    status,
                    format!("Rust files read by clippy: {}", files.len()),
                )
            }
        }
        Status::Fail => fail(status, &new, &only_mains),
        _ => {
            let (side, ran) = if known(&own) {
                ("under main's settings, ", mains)
            } else {
                ("", &own)
            };
            let fix = Fix {
                saw: format!("{side}clippy could not read all of the code"),
                cause:
                    "the code does not build, or its settings or build script keep clippy from it"
                        .into(),
                write: "mend what the log names, then run dod check again".into(),
            };
            Outcome::refused(status, fix, ran.log.clone())
        }
    };
    if known(&own) {
        let files = only_rust(own.read.clone());
        if status == Status::Fail {
            let faulty = new.iter().chain(&only_mains);
            let faulty = faulty.map(|found| found.finding.file.as_str());
            outcome.counts = Some(counts(&files, faulty));
        }
        outcome.files = Some(files);
        outcome.older = own
            .found
            .iter()
            .filter(|found| !new.iter().any(|new| new.is(found)))
            .map(Found::place)
            .collect();
    }
    if !is_main_built {
        outcome.listed.push(Listed {
            saw: "main does not build, so a finding it has where no build came reads as new".into(),
            write: "mend main's build in a change of its own, if such a finding refuses this one"
                .into(),
        });
    }
    outcome
}

fn fail(status: Status, new: &[&Found], only_mains: &[&Found]) -> Outcome {
    let own = new.iter().map(|found| found.place());
    let mains = only_mains
        .iter()
        .map(|found| format!("{} (under main's settings)", found.place()));
    let places: Vec<String> = own.chain(mains).collect();
    let mut write = "mend each finding that the log names, then run dod check again".to_string();
    if !only_mains.is_empty() {
        write.push_str(". A setting that the change loosens does not count for the change itself");
    }
    let shown = new.iter().chain(only_mains);
    Outcome {
        log: shown.map(|found| found.shown.as_str()).collect(),
        fix: Some(Fix {
            saw: places.join(", "),
            cause: "main does not have these findings, so the change brings them".into(),
            write,
        }),
        ..Outcome::new(
            status,
            format!("findings that main lacks: {}", places.len()),
        )
    }
}

impl Found {
    fn is(&self, other: &Self) -> bool {
        self.at == other.at && AsRef::<Finding>::as_ref(self) == other.as_ref()
    }
}
