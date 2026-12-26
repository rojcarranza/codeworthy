mod cargo;
mod cargo_config;
mod check;
mod clippy;
mod files;
mod format;
mod function_lines;
mod github;
mod languages;
mod levels;
mod lint;
mod notes;
mod pins;
mod programs;
mod proven_merge;
mod release;
mod report;
mod rule_file;
mod rustfmt;
mod settings;
mod shell;
mod shell_settings;
mod shellcheck;
mod shfmt;
mod sides;
mod standard;
mod toolchain;
mod types;
mod versions;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use dod_core::{File, Language};

use check::Code;
use proven_merge::Standing;
use report::{Check, Fix};
use shell::Shell;
use toolchain::Toolchain;

const USAGE: &str = "usage: dod check|report [--json <file>], dod release <tag>, or dod block";
/// The run could not judge, which is neither a pass nor a refusal.
const COULD_NOT_JUDGE: u8 = 2;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args == ["block"] {
        print!("{}", standard::BLOCK);
        return ExitCode::SUCCESS;
    }
    let code = match (tag(&args), parse(&args)) {
        (Some(tag), _) => judge_tag(tag),
        // `report` prints what the gate would find, without refusing.
        (None, Some((gate, json))) => judge(json).map(|code| if gate { code } else { 0 }),
        (None, None) => {
            eprintln!("{USAGE}");
            return ExitCode::from(COULD_NOT_JUDGE);
        }
    };
    match code {
        Ok(code) => ExitCode::from(code),
        Err(why) => {
            eprintln!("dod could not judge: {why}");
            ExitCode::from(COULD_NOT_JUDGE)
        }
    }
}

/// The tag that `dod release` is to judge. Git allows none that starts as an option does.
fn tag(args: &[OsString]) -> Option<&str> {
    match args {
        [command, tag] if command == "release" => tag.to_str().filter(|tag| !tag.starts_with('-')),
        _ => None,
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
    let host = github::ask(&project);
    let standing = Standing::of(&host.releases);
    let holds = proven_merge::holds(&project, &host);
    // This computer may know an older main than GitHub does, and its settings would then judge.
    let main = match (&host.main, &holds) {
        (Ok(main), Ok(true)) => Ok(main.newest().to_string()),
        _ => project.main(host.branch.as_deref()),
    };
    let files = languages::read(&project.root, &tracked);
    let (rule_file, stop) = match standing.stop() {
        Some(why) => (
            Check::stopped(rule_file::RULE, None, "dod", &why),
            Some(why),
        ),
        None => {
            let (check, broken) = rule_file::check(&project.root, &tracked, standing.age);
            (check, broken.then(rule_file::stop))
        }
    };
    let stop = stop.as_ref();
    let mut checks = vec![rule_file];
    checks.extend(code_checks(&project, &tracked, &files, &main, stop)?);
    match stop {
        Some(why) => checks.extend(
            [proven_merge::RULE, release::RULE].map(|rule| Check::stopped(rule, None, "dod", why)),
        ),
        None => {
            checks.push(proven_merge::check(&host, &standing, &holds));
            checks.extend(release::check(&project, &tracked, &main)?);
        }
    }
    let code = report::code(&checks);
    let run = report::Run {
        commit: project.commit(),
        main: main.ok(),
        uncommitted: project.uncommitted()?,
        lines: languages::lines(&project.root, &files),
        standing,
        answers: host.answers,
    };
    let report = report::Report::new(run, checks);
    if let Some(file) = json {
        std::fs::write(&file, report.json())
            .map_err(|why| format!("{} cannot be written: {why}", file.display()))?;
    }
    print!("{}", report.text());
    Ok(code)
}

fn judge_tag(tag: &str) -> Result<u8, String> {
    let project = files::Project::open()?;
    let tracked = project.tracked()?;
    let standing = Standing::of(&github::releases(&mut Vec::new()));
    let checks = match standing.stop().or_else(|| standing.unknown()) {
        Some(why) => vec![Check::stopped(release::RULE, None, "dod", &why)],
        None => release::tag(&project, &tracked, tag)?,
    };
    let code = report::code(&checks);
    let uncommitted = project.uncommitted()?;
    print!(
        "{}",
        report::release_text(checks, project.commit().as_deref(), uncommitted)
    );
    Ok(code)
}

/// Every check of the code, those of one rule beside each other. None of them runs when something
/// has to `stop` the run.
fn code_checks(
    project: &files::Project,
    tracked: &[String],
    files: &[File],
    main: &Result<String, String>,
    stop: Option<&Fix>,
) -> Result<Vec<Check>, String> {
    let is_judged = |file: &File| languages::JUDGED.iter().any(|l| l.holds(file));
    // A project with no such file needs no copy and no tool.
    let sides = if stop.is_none() && files.iter().any(is_judged) {
        Some(sides::Sides::open(project, tracked, main)?)
    } else {
        None
    };
    let (mut rust, mut shell) = (None, None);
    if let Some(sides) = &sides {
        let root = &project.root;
        rust = Code::gather(Language::Rust, files, sides, |_| Ok(Toolchain::of(root)))?;
        shell = Code::gather(Language::Shell, files, sides, |scripts| {
            Shell::gather(root, sides, scripts)
        })?;
    }
    let (rust, shell) = (rust.as_ref(), shell.as_ref());
    Ok(vec![
        rustfmt::RULE.check(files, rust, stop),
        shfmt::RULE.check(files, shell, stop),
        clippy::RULE.check(files, rust, stop),
        shellcheck::RULE.check(files, shell, stop),
        function_lines::RULE.check(files, shell, stop),
        types::RULE.check(files, rust, stop),
    ])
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
