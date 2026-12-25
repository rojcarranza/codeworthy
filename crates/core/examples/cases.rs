//! Answers the proof cases with the shipped functions. It is no command of dod.
//! The case formats are described in `proofs/cases/R1.lean` and `R9.lean`.

use std::io::BufRead;

use dod_core::{Status, ToolRun, exit_code, format_status};

fn status(word: &str) -> Status {
    match word {
        "pass" => Status::Pass,
        "fail" => Status::Fail,
        "does-not-apply" => Status::DoesNotApply,
        "not-run" => Status::NotRun,
        _ => panic!("no status is named {word}"),
    }
}

fn name(status: Status) -> &'static str {
    match status {
        Status::Pass => "pass",
        Status::Fail => "fail",
        Status::DoesNotApply => "does-not-apply",
        Status::NotRun => "not-run",
    }
}

fn run(word: &str) -> Option<ToolRun> {
    match word {
        "not-started" => None,
        "clean" => Some(ToolRun::Clean),
        "findings" => Some(ToolRun::Findings),
        "unavailable" => Some(ToolRun::Unavailable),
        _ => panic!("no run is named {word}"),
    }
}

fn answer(rule: &str, case: &str) -> String {
    let mut words = case.split_whitespace();
    let first = words.next().expect("a case has at least one word");
    match rule {
        "R1" if first == "gate" => {
            let results: Vec<Status> = words.map(status).collect();
            exit_code(&results).to_string()
        }
        "R1" if first == "format" => {
            let started = run(words.next().expect("a format case names its run"));
            name(format_status(&words.collect::<Vec<_>>(), started)).to_string()
        }
        "R9" => name(format_status(&words.collect::<Vec<_>>(), run(first))).to_string(),
        _ => panic!("no case of rule {rule} starts with {first}"),
    }
}

fn main() {
    let rule = std::env::args().nth(1).expect("name the rule");
    for case in std::io::stdin().lock().lines() {
        println!("{}", answer(&rule, &case.expect("a readable case")));
    }
}
