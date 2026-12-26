mod cargo;
mod cargo_config;
mod files;
mod format;
mod languages;
mod levels;
mod lint;
mod pins;
mod report;
mod rule_file;
mod rust;
mod rustfmt;
mod settings;
mod sides;
mod standard;
mod toolchain;
mod types;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use dod_core::exit_code;

const USAGE: &str = "usage: dod check|report [--json <file>], or dod block";
/// The run could not judge, which is neither a pass nor a refusal.
const COULD_NOT_JUDGE: u8 = 2;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args == ["block"] {
        print!("{}", standard::BLOCK);
        return ExitCode::SUCCESS;
    }
    let Some((gate, json)) = parse(&args) else {
        eprintln!("{USAGE}");
        return ExitCode::from(COULD_NOT_JUDGE);
    };
    match judge(json) {
        // `report` prints what the gate would find, without refusing.
        Ok(code) => ExitCode::from(if gate { code } else { 0 }),
        Err(why) => {
            eprintln!("dod could not judge: {why}");
            ExitCode::from(COULD_NOT_JUDGE)
        }
    }
}

/// Whether the command is the gate, and where the JSON goes.
fn parse(args: &[OsString]) -> Option<(bool, Option<&Path>)> {
    let (command, rest) = args.split_first()?;
    let gate = match command.to_str()? {
        "check" => true,
        "report" => false,
        _ => return None,
    };
    match rest {
        [] => Some((gate, None)),
        [option, file] if option == "--json" => Some((gate, Some(Path::new(file)))),
        _ => None,
    }
}

fn judge(json: Option<&Path>) -> Result<u8, String> {
    let project = files::Project::open()?;
    let json = json.map(|file| outside(&project.root, file)).transpose()?;
    let tracked = project.tracked()?;
    let main = project.main();
    let (rule_file, stops) = rule_file::check(&project.root, &tracked);
    let rust_rules = [format::RULE, lint::RULE, types::RULE];
    let mut checks = vec![rule_file];
    if stops {
        checks.extend(rust_rules.map(|rule| report::Check::stopped(rule.name, "Rust", rule.tool)));
    } else {
        let rust = gather(&project, &tracked, &main)?;
        checks.extend(rust_rules.map(|rule| rule.check(&tracked, rust.as_ref())));
    }
    let results: Vec<_> = checks.iter().map(|check| check.status).collect();
    let run = report::Run {
        commit: project.commit(),
        main: main.ok(),
        uncommitted: project.uncommitted()?,
        lines: languages::lines(&project.root, &tracked),
    };
    let report = report::Report::new(run, checks);
    if let Some(file) = json {
        std::fs::write(&file, report.json())
            .map_err(|why| format!("{} cannot be written: {why}", file.display()))?;
    }
    print!("{}", report.text());
    Ok(exit_code(&results))
}

/// The two sides of a project with Rust files. One without needs no copy and no tool.
fn gather(
    project: &files::Project,
    tracked: &[String],
    main: &Result<String, String>,
) -> Result<Option<rust::Rust>, String> {
    let files = rust::only_rust(tracked.iter().cloned());
    if files.is_empty() {
        return Ok(None);
    }
    Ok(Some(rust::Rust {
        tracked: tracked.to_vec(),
        files,
        sides: sides::Sides::open(project, tracked, main)?,
        toolchain: toolchain::Toolchain::of(&project.root),
    }))
}

/// dod writes none of the project's files, so the JSON has to go elsewhere.
fn outside(root: &Path, file: &Path) -> Result<PathBuf, String> {
    let refused = |why: &str| format!("{} {why}", file.display());
    let folder = match file.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        _ => Path::new("."),
    };
    let name = file.file_name().ok_or_else(|| refused("names no file"))?;
    let mut to = folder
        .canonicalize()
        .map_err(|why| refused(&format!("cannot be written: {why}")))?
        .join(name);
    // A link outside the project may lead into it.
    if to.is_symlink() {
        to = to
            .canonicalize()
            .map_err(|why| refused(&format!("cannot be written: {why}")))?;
    }
    let root = root.canonicalize().map_err(|why| why.to_string())?;
    if to.starts_with(root) {
        return Err(refused("is inside the project, where dod writes nothing"));
    }
    Ok(to)
}
