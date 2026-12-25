//! Answers the proof cases with the shipped functions. It is no command of dod.
//! The case formats are described in `proofs/cases/R1.lean`, `R6.lean` and `R9.lean`.

use std::io::BufRead;

use dod_core::{Pin, Status, ToolRun, done, exit_code, format_status, pin_state, score};

fn status(word: &str) -> Status {
    match word {
        "pass" => Status::Pass,
        "fail" => Status::Fail,
        "does-not-apply" => Status::DoesNotApply,
        "not-run" => Status::NotRun,
        "stated" => Status::Stated,
        _ => panic!("no status is named {word}"),
    }
}

fn name(status: Status) -> &'static str {
    match status {
        Status::Pass => "pass",
        Status::Fail => "fail",
        Status::DoesNotApply => "does-not-apply",
        Status::NotRun => "not-run",
        Status::Stated => "stated",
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

fn pin(word: &str) -> Pin {
    match word {
        "matches" => Pin::Matches,
        "differs" => Pin::Differs,
        "absent" => Pin::Absent,
        _ => panic!("no pin state is named {word}"),
    }
}

fn pin_name(pin: Pin) -> &'static str {
    match pin {
        Pin::Matches => "matches",
        Pin::Differs => "differs",
        Pin::Absent => "absent",
    }
}

/// `-` is no pin file. Files are split by `,` and the versions of one file by `|`.
fn sources(word: &str) -> Vec<Vec<&str>> {
    if word == "-" {
        return Vec::new();
    }
    word.split(',')
        .map(|file| file.split('|').collect())
        .collect()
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
            let state = pin(words.next().expect("a format case names its pin state"));
            let started = run(words.next().expect("a format case names its run"));
            name(format_status(&words.collect::<Vec<_>>(), state, started)).to_string()
        }
        "R1" if first == "pin" => {
            let found = words.next().expect("a pin case names the version found");
            let pins = sources(words.next().expect("a pin case names its pin files"));
            let found = (found != "-").then_some(found);
            pin_name(pin_state(&pins, found)).to_string()
        }
        "R6" if first == "verdict" => {
            let results: Vec<Status> = words.map(status).collect();
            let verdict = if done(&results) { "done" } else { "not-done" };
            let score = score(&results);
            format!("{verdict} {} {}", score.met, score.of)
        }
        "R9" => {
            let started = run(words.next().expect("a case names its run"));
            name(format_status(
                &words.collect::<Vec<_>>(),
                pin(first),
                started,
            ))
            .to_string()
        }
        _ => panic!("no case of rule {rule} starts with {first}"),
    }
}

fn main() {
    let rule = std::env::args().nth(1).expect("name the rule");
    for case in std::io::stdin().lock().lines() {
        println!("{}", answer(&rule, &case.expect("a readable case")));
    }
}
