//! Runs rustfmt on the tracked Rust files. Each file is named, so that one no `mod` line
//! includes is judged too, which `cargo fmt` would pass over.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, Output};

use dod_core::ToolRun;

pub struct Outcome {
    pub run: ToolRun,
    /// The files rustfmt would change, by the edition they were read in.
    pub would_change: Vec<(String, Vec<String>)>,
    pub log: String,
}

/// The Rust release the rustfmt on the search path belongs to, such as `1.97.0`.
///
/// rustfmt numbers itself apart from Rust, so the release is that of the rustc beside it, and
/// only when both name one commit. A rustup proxy with no rustfmt behind it exits 1, as a
/// finding does, so this also has to succeed before rustfmt judges a file.
pub fn release(root: &Path) -> Result<String, String> {
    let (_, built) = version(root, "rustfmt")?;
    let (release, beside) = version(root, "rustc")?;
    // The two shorten the hash to different lengths.
    if built.starts_with(&beside) || beside.starts_with(&built) {
        Ok(release)
    } else {
        Err(format!(
            "rustfmt was built from commit {built} and rustc from {beside}"
        ))
    }
}

/// The number and the commit that `<tool> --version` prints, as in `rustc 1.97.0 (8bab26f4f ...)`.
fn version(root: &Path, tool: &str) -> Result<(String, String), String> {
    let out = command(root, tool)
        .arg("--version")
        .output()
        .map_err(|why| format!("{tool} did not start: {why}"))?;
    if !out.status.success() {
        return Err(text(&out).trim().to_string());
    }
    let printed = String::from_utf8_lossy(&out.stdout);
    let mut words = printed.split_whitespace().skip(1);
    let number = words.next();
    let commit = words.next().and_then(|word| word.strip_prefix('('));
    match (number, commit) {
        (Some(number), Some(commit)) if !commit.is_empty() => Ok((number.into(), commit.into())),
        _ => Err(format!("{tool} names no commit: {}", printed.trim())),
    }
}

pub fn check(root: &Path, files: &[&String]) -> Outcome {
    let unavailable = |log: String| Outcome {
        run: ToolRun::Unavailable,
        would_change: Vec::new(),
        log,
    };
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
        would_change: Vec::new(),
        log: String::new(),
    };
    for (edition, files) in editions {
        let out = run(root, &edition, &files, &[]);
        match out {
            Ok(out) => match out.status.code() {
                Some(0) => {}
                Some(1) => {
                    outcome.run = ToolRun::Findings;
                    outcome.log.push_str(&text(&out));
                    let listed = listed(root, &edition, &files);
                    if !listed.is_empty() {
                        outcome.would_change.push((edition, listed));
                    }
                }
                _ => return unavailable(text(&out)),
            },
            Err(why) => return unavailable(format!("rustfmt did not start: {why}")),
        }
    }
    outcome
}

fn run(root: &Path, edition: &str, files: &[String], more: &[&str]) -> std::io::Result<Output> {
    // The project's own rustfmt.toml may turn every file off, and a check that read nothing
    // would pass.
    command(root, "rustfmt")
        .args(["--check", "--color", "never", "--edition", edition])
        .args(["--config", "disable_all_formatting=false"])
        .args(more)
        .args(files)
        .output()
}

/// The files rustfmt would change, from the root. One it cannot read is in no list.
fn listed(root: &Path, edition: &str, files: &[String]) -> Vec<String> {
    let prefix = format!("{}/", root.display());
    run(root, edition, files, &["--files-with-diff"])
        .map(|out| {
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter_map(|line| line.strip_prefix(&prefix))
                .map(String::from)
                .collect()
        })
        .unwrap_or_default()
}

fn command(root: &Path, tool: &str) -> Command {
    let mut command = Command::new(tool);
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
