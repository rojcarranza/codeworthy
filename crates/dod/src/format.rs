//! The format rule on Rust files: runs rustfmt under the change's settings and under main's.

use dod_core::{Pin, Status, ToolRun, stricter, tool_status};

use crate::report::Fix;
use crate::rust::{Outcome, Rule, Rust, counts};
use crate::rustfmt;
use crate::sides::Tree;

pub const RULE: Rule = Rule {
    name: "format",
    tool: "rustfmt",
    programs: &["rustfmt"],
    looser: |rust| rust.sides.change.settings.looser_formats(),
    judge,
};

fn judge(rust: &Rust, pin: Pin) -> Outcome {
    let change = &rust.sides.change.tree;
    if let Err(why) = &rust.sides.main {
        return Outcome::no_main(&rust.tracked, pin, why);
    }
    let own = rustfmt::check(&rust.toolchain, &change.root, &rust.files);
    let mains = rust
        .sides
        .under_main
        .as_ref()
        .filter(|under_main| under_main.format)
        .map(|under_main| rustfmt::check(&rust.toolchain, &under_main.tree.root, &rust.files));
    let mains_run = mains.as_ref().map_or(own.run, |mains| mains.run);
    let status = tool_status(&rust.tracked, pin, stricter(Some(own.run), Some(mains_run)));

    let is_own = own.run != ToolRun::Clean;
    let (ran, fix) = match mains {
        Some(mains) if !is_own => {
            let fix = mains_fix(fail_fix(change, &mains.would_change));
            (mains, fix)
        }
        _ => {
            let fix = fail_fix(change, &own.would_change);
            (own, fix)
        }
    };
    match status {
        Status::Pass => Outcome {
            counts: Some((rust.files.len(), 0)),
            log: ran.log,
            ..Outcome::new(
                status,
                format!("Rust files read by rustfmt: {}", rust.files.len()),
            )
        },
        Status::Fail => {
            let changed = ran.would_change.iter().flat_map(|(_, files)| files);
            // A file rustfmt cannot read is in no list, so no count would be right.
            let known = !ran.would_change.is_empty() && !ran.log.contains("error");
            Outcome {
                counts: known.then(|| counts(&rust.files, changed.map(String::as_str))),
                log: ran.log,
                fix: Some(fix),
                ..Outcome::new(
                    status,
                    "rustfmt would change or cannot read the code".into(),
                )
            }
        }
        _ => {
            let fix = Fix {
                saw: "rustfmt did not do its work".into(),
                cause: "rustfmt, or reading the edition it needs, stopped before the files were \
                        judged"
                    .into(),
                write: "mend what the log names, then run dod check again".into(),
            };
            Outcome::refused(status, fix, ran.log)
        }
    }
}

/// For code that only main's settings refuse.
fn mains_fix(fix: Fix) -> Fix {
    Fix {
        saw: format!("under main's settings, {}", fix.saw),
        cause: "the change sets rustfmt otherwise than main, and the code has to pass under both"
            .into(),
        write: format!("put main's rustfmt settings back, then {}", fix.write),
    }
}

fn fail_fix(tree: &Tree, would_change: &[(String, Vec<String>)]) -> Fix {
    let cause =
        "the code is not laid out as the pinned rustfmt writes it, or rustfmt cannot read it";
    // A project's own settings may turn formatting off, and the command would then do nothing.
    let off = ["rustfmt.toml", ".rustfmt.toml"].iter().any(|name| {
        tree.tracked.iter().any(|path| path == name)
            && std::fs::read_to_string(tree.root.join(name))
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
