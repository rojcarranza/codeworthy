//! The format rule on Shell files. Each script is named to shfmt, so that no `ignore` in an
//! `.editorconfig` takes one out.

use dod_core::{Language, Pin, ToolRun};

use crate::check::{Code, Outcome, Rule};
use crate::format::{self, Formatted, quoted};
use crate::pins;
use crate::shell::{Batch, Shell, named};
use crate::shell_settings::Tool;
use crate::toolchain::text;

pub const RULE: Rule<Shell> = Rule {
    name: format::RULE,
    language: Language::Shell,
    tool: "shfmt",
    pinned: &pins::SHFMT,
    version,
    looser: |shell| shell.tools.settings.looser_formats(),
    judge,
};

pub fn version(shell: &Code<Shell>) -> Result<String, String> {
    let root = &shell.sides.change.tree.root;
    shell.tools.version(Tool::Shfmt, root)
}

fn judge(shell: &Code<Shell>, pin: Pin) -> Outcome {
    if let Err(why) = &shell.sides.main {
        return shell.no_main(pin, why);
    }
    let own = check(&shell.tools, &[shell.own()]);
    let mains = shell.under_main(Tool::Shfmt);
    let mains = (!mains.is_empty()).then(|| check(&shell.tools, &mains));
    format::judge(shell, pin, "shfmt", own, mains, "shfmt")
}

fn check(shell: &Shell, batches: &[Batch]) -> Formatted {
    let mut formatted = Formatted {
        run: ToolRun::Clean,
        would_change: Vec::new(),
        is_complete: true,
        commands: Vec::new(),
        log: String::new(),
    };
    for batch in batches {
        let run = |option: &str| {
            shell
                .command(Tool::Shfmt, batch.root)?
                .arg(option)
                .args(batch.files.keys().map(|place| named(place)))
                .output()
                .map_err(|why| format!("shfmt did not start: {why}"))
        };
        let out = match run("-l") {
            Ok(out) => out,
            Err(why) => return Formatted::unavailable(why),
        };
        // Older releases exit 0 with a file in the list, so the list says more than the code.
        let listed = String::from_utf8_lossy(&out.stdout);
        if out.status.success() && listed.is_empty() {
            continue;
        }
        let errors = String::from_utf8_lossy(&out.stderr);
        if listed.is_empty() && errors.is_empty() || !matches!(out.status.code(), Some(0 | 1)) {
            return Formatted::unavailable(text(&out));
        }
        formatted.run = ToolRun::Findings;
        formatted.is_complete &= errors.is_empty();
        let in_change = |line: &str| {
            let place = line.strip_prefix("./").unwrap_or(line);
            let name = batch.files.get(place);
            name.map_or(place, String::as_str).to_string()
        };
        formatted.would_change.extend(listed.lines().map(in_change));
        // The names alone are in the list. This prints what would change, and the errors again.
        match run("-d") {
            Ok(out) => formatted.log.push_str(&text(&out)),
            Err(why) => return Formatted::unavailable(why),
        }
    }
    if !formatted.would_change.is_empty() {
        let files = quoted(&formatted.would_change);
        formatted.commands.push(format!("`shfmt -w {files}`"));
    }
    formatted
}
