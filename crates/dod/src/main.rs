mod files;
mod rustfmt;

use std::process::ExitCode;

use dod_core::{Status, exit_code, format_status};

const USAGE: &str = "usage: dod check";
/// The run could not judge, which is neither a pass nor a refusal.
const COULD_NOT_JUDGE: u8 = 2;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args != ["check"] {
        eprintln!("{USAGE}");
        return ExitCode::from(COULD_NOT_JUDGE);
    }
    match check() {
        Ok(code) => ExitCode::from(code),
        Err(why) => {
            eprintln!("dod could not judge: {why}");
            ExitCode::from(COULD_NOT_JUDGE)
        }
    }
}

fn check() -> Result<u8, String> {
    let project = files::Project::open()?;
    let tracked = project.tracked()?;
    let rust: Vec<&String> = tracked.iter().filter(|p| dod_core::is_rust(p)).collect();
    let outcome = (!rust.is_empty()).then(|| rustfmt::check(&project.root, &rust));
    let status = format_status(&tracked, outcome.as_ref().map(|o| o.run));

    let (word, detail) = match status {
        Status::Pass => (
            "pass",
            format!("Rust files read by rustfmt: {}", rust.len()),
        ),
        Status::Fail => (
            "fail",
            "rustfmt would change or cannot read the code".into(),
        ),
        Status::DoesNotApply => ("does not apply", "no Rust file is tracked".into()),
        Status::NotRun => ("not run", "rustfmt did not do its work".into()),
    };
    println!("format: {word}: {detail}");
    if let Some(log) = outcome.map(|o| o.log).filter(|log| !log.is_empty()) {
        println!("{}", log.trim_end());
    }
    println!("Only the format of Rust files is checked. No other rule is checked yet.");
    let code = exit_code(&[status]);
    println!("{}", if code == 0 { "pass" } else { "refused" });
    Ok(code)
}
