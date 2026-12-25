//! Runs rustfmt on the tracked Rust files. Each file is named, so that one no `mod` line
//! includes is judged too, which `cargo fmt` would pass over.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, Output};

use dod_core::ToolRun;

pub struct Outcome {
    pub run: ToolRun,
    pub log: String,
}

pub fn check(root: &Path, files: &[&String]) -> Outcome {
    let unavailable = |log: String| Outcome {
        run: ToolRun::Unavailable,
        log,
    };
    // A rustup proxy with no rustfmt behind it exits 1, as a finding does, so ask first.
    match rustfmt(root).arg("--version").output() {
        Ok(out) if out.status.success() => {}
        Ok(out) => return unavailable(text(&out)),
        Err(why) => return unavailable(format!("rustfmt did not start: {why}")),
    }

    let mut editions: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for file in files {
        match edition(root, Path::new(file)) {
            // The leading "./" keeps a name that starts with "-" from reading as an option.
            Ok(edition) => editions
                .entry(edition)
                .or_default()
                .push(format!("./{file}")),
            Err(why) => return unavailable(why),
        }
    }

    let mut outcome = Outcome {
        run: ToolRun::Clean,
        log: String::new(),
    };
    for (edition, files) in editions {
        // The project's own rustfmt.toml may turn every file off, and a check that read
        // nothing would pass.
        let out = rustfmt(root)
            .args(["--check", "--color", "never", "--edition", &edition])
            .args(["--config", "disable_all_formatting=false"])
            .args(files)
            .output();
        match out {
            Ok(out) => match out.status.code() {
                Some(0) => {}
                Some(1) => {
                    outcome.run = ToolRun::Findings;
                    outcome.log.push_str(&text(&out));
                }
                _ => return unavailable(text(&out)),
            },
            Err(why) => return unavailable(format!("rustfmt did not start: {why}")),
        }
    }
    outcome
}

fn rustfmt(root: &Path) -> Command {
    let mut command = Command::new("rustfmt");
    // dod installs nothing, and rustup would fetch a toolchain that the project pins.
    command
        .current_dir(root)
        .env("RUSTUP_AUTO_INSTALL", "0")
        .stdin(std::process::Stdio::null());
    command
}

fn text(out: &Output) -> String {
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    text
}

/// The edition of the package that holds the file. rustfmt alone assumes 2015, which refuses
/// newer syntax.
fn edition(root: &Path, file: &Path) -> Result<String, String> {
    let mut inherited = false;
    for folder in file.ancestors().skip(1) {
        let manifest = root.join(folder).join("Cargo.toml");
        if !manifest.is_file() {
            continue;
        }
        let shown = manifest.display();
        let table: toml::Table = std::fs::read_to_string(&manifest)
            .map_err(|why| format!("{shown}: {why}"))?
            .parse()
            .map_err(|why| format!("{shown}: {why}"))?;
        let field = |outer: &str| table.get(outer)?.get("package")?.get("edition");
        let package = table.get("package").and_then(|p| p.get("edition"));
        if inherited {
            if let Some(edition) = field("workspace").and_then(|e| e.as_str()) {
                return Ok(edition.into());
            }
        } else if let Some(edition) = package.and_then(|e| e.as_str()) {
            return Ok(edition.into());
        } else if package.is_some() {
            // `edition.workspace = true`: the value stands in a manifest further up, or here.
            if let Some(edition) = field("workspace").and_then(|e| e.as_str()) {
                return Ok(edition.into());
            }
            inherited = true;
        } else if table.contains_key("package") {
            break;
        }
    }
    Ok("2015".into())
}
