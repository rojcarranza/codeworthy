//! Piece 13 of the build plan: what dod reads from GitHub (SET-1, MRG-3, RUN-4), judged against
//! recorded answers. Every sample names its rule and expects its result and reason (TST-1, TST-2).

mod common;
mod json;

use common::*;
use json::{check_of, with_json};
use serde_json::json;

const BLOCK: &str = include_str!("../../../standard/block.md");
/// Two releases, the newest being `v0.12.0`. They are shellcheck's, since dod has none yet.
const RELEASES: &str = include_str!("github/releases.json");
/// A ruleset that blocks deletions and force pushes, and requires no check.
const RULES_NO_CHECK: &str = include_str!("github/rules-no-check.json");
/// A branch that classic branch protection holds, and one that nothing holds.
const BRANCH_CLASSIC: &str = include_str!("github/branch-classic.json");
const BRANCH_NO_RULE: &str = include_str!("github/branch-no-rule.json");
const BAD_CREDENTIALS: &str = include_str!("github/bad-credentials.json");
/// As GitHub's documentation of its limits gives it, with the address a computer asked from.
const LIMITED: &str = r#"{"message": "API rate limit exceeded for 203.0.113.7. (But here's the good news: Authenticated requests get a higher rate limit. Check out the documentation for more details.)"}"#;

const DOD_RELEASES: &str = "rojcarranza/dod/releases";
const MAIN: &str = "sample/sample/branches/main";
const RULES_ON_MAIN: &str = "sample/sample/rules/branches/main";

const NOT_HELD: &str = "the branch lacks main's newest commit on GitHub, ";
const OFFLINE: &str = "GitHub gave no answer: curl: (6) Could not resolve host: api.github.com";

/// Has GitHub answer this to a path under `repos/`.
fn answer(sample: &Sample, path: &str, status: u16, body: &str) {
    let file = github(&sample.root).join(path.replace('/', "_"));
    std::fs::write(file, format!("{status}\n{body}")).unwrap();
}

fn go_offline(sample: &Sample) {
    std::fs::write(github(&sample.root).join("offline"), "").unwrap();
}

fn go_online(sample: &Sample) {
    std::fs::remove_file(github(&sample.root).join("offline")).unwrap();
}

/// A project of documents, whose rule file has a word of the standard's block changed.
fn with_a_changed_block() -> Sample {
    let rules = format!(
        "- Setup: `git clone`\n- Single file: `cat`\n\n{}",
        BLOCK.replace("95%", "80%")
    );
    Sample::new(&[("AGENTS.md", &rules)])
}

fn listed(run: &Run) -> Vec<&str> {
    let listed = |line: &'static str| move |l| str::strip_prefix(l, line);
    run.out.lines().filter_map(listed("  listed: ")).collect()
}

const CHANGED: &str = "the standard's block was changed at line 18 of AGENTS.md. It says:";

/// The newest commit of a branch of the sample.
fn commit(sample: &Sample, name: &str) -> String {
    sample.git(&["rev-parse", name]).trim().into()
}

/// Commits these files on the sample's main, which is GitHub's, and goes back to the change.
fn main_moves_on(sample: &Sample, files: &[(&str, &str)]) -> String {
    sample.git(&["switch", "--quiet", "main"]);
    sample.commit(files);
    sample.git(&["switch", "--quiet", "change"]);
    commit(sample, "main")
}

// SET-1. dod is at 0.0.0 until its first release, so any release is newer.
#[test]
fn r12_a_dod_older_than_its_newest_release_judges_nothing() {
    let sample = Sample::package(&[("src/lib.rs", UNFORMATTED)]);
    let format = "format: fail: rustfmt would change or cannot read the code";
    sample.check().expect(1, format);
    answer(&sample, DOD_RELEASES, 200, RELEASES);
    let (run, report) = with_json(&sample, "check");
    let saw = "dod 0.0.0 is older than its newest release, v0.12.0";
    for rule in ["rule file", "format", "lint", "types", "proven merge"] {
        run.expect(1, &format!("{rule}: not run: {saw}"));
    }
    for line in [
        &format!("  saw: {saw}"),
        "  cause: every project answers to the newest version of the standard, so an older dod judges nothing",
        "  write: install the release v0.12.0 of dod, then run dod check again",
        "score: 0 of 5 rules met",
        "newest release of dod: v0.12.0",
        "refused",
    ] {
        run.expect(1, line);
    }
    assert_eq!(listed(&run), [""; 0], "{}", run.out);
    assert_eq!(
        report["newest_release"],
        json!({"this_dod": "older", "tag": "v0.12.0"})
    );
}

// Both sides of the limit: its own version is no newer one, and neither a draft nor a trial
// release is out for everyone.
#[test]
fn set_1_a_release_that_is_not_newer_or_not_out_refuses_nothing() {
    let sample = Sample::new(&[("notes.md", "Words only.\n")]);
    let own = RELEASES.replace("v0.12.0", "v0.0.0");
    answer(&sample, DOD_RELEASES, 200, &own.replace("0.11.0", "0.0.0"));
    sample.check().expect(0, "newest release of dod: v0.0.0");
    for waits in ["draft", "prerelease"] {
        let releases = RELEASES.replace(
            &format!("\"{waits}\": false"),
            &format!("\"{waits}\": true"),
        );
        answer(&sample, DOD_RELEASES, 200, &releases);
        sample.check().expect(0, "newest release of dod: none yet");
    }
}

#[test]
fn r1_a_release_that_cannot_be_read_is_not_taken_for_none() {
    let sample = Sample::new(&[("notes.md", "Words only.\n")]);
    let nightly = RELEASES
        .replace("v0.12.0", "nightly")
        .replace("v0.11.0", "v0.0.0");
    for (status, body, why) in [
        (404, NOT_FOUND, "GitHub answered 404: Not Found"),
        (200, "{}", "GitHub's answer cannot be read"),
        (200, &nightly, "a release there names no version"),
    ] {
        answer(&sample, DOD_RELEASES, status, body);
        let run = sample.check();
        run.expect(
            1,
            &format!("proven merge: not run: dod could not learn its newest release: {why}"),
        );
        run.expect(1, "verdict: not done. Left: proven merge");
    }
}

// RUN-4: with the network off, only the check that reads the host reads as not run.
#[test]
fn r12_an_offline_dod_says_so_and_lists_no_change_to_the_block() {
    let sample = with_a_changed_block();
    let online = sample.check();
    online.expect(0, "pass");
    assert_eq!(listed(&online), [CHANGED], "{}", online.out);

    go_offline(&sample);
    let run = sample.check();
    for line in [
        "rule file: pass: both markers of the standard's block stand in order in AGENTS.md",
        "format: does not apply: no Rust or Shell file is tracked",
        &format!("proven merge: not run: dod could not read main's newest commit: {OFFLINE}"),
        "newest release of dod: not known, so no change to the standard's block in AGENTS.md is listed",
        "verdict: not done. Left: proven merge",
        "refused",
    ] {
        run.expect(1, line);
    }
    assert_eq!(listed(&run), [""; 0], "{}", run.out);

    // What needs no host is judged as ever.
    let code = Sample::package(&[("src/lib.rs", UNFORMATTED)]);
    go_offline(&code);
    code.check()
        .expect(1, "verdict: not done. Left: format, proven merge");

    // The same for a rule file that has no block at all.
    let sample = Sample::new(&[("AGENTS.md", "- Setup: `git clone`\n")]);
    let block = "AGENTS.md does not hold the standard's block";
    assert!(listed(&sample.check()).contains(&block));
    go_offline(&sample);
    assert!(!listed(&sample.check()).contains(&block));
}

#[test]
fn r10_a_branch_behind_main_refuses_until_it_holds_main() {
    let sample = Sample::package(&[("src/lib.rs", FORMATTED)]);
    let newest = main_moves_on(&sample, &[("notes.md", "Words only.\n")]);
    let run = sample.check();
    for line in [
        &format!("proven merge: fail: {NOT_HELD}{newest}"),
        "  cause: main moved on after the branch began, and two changes that pass alone can fail together",
        "  write: run `git fetch origin main`, bring the branch up to date with origin/main, then run dod check again",
        "verdict: not done. Left: proven merge",
        "score: 4 of 5 rules met",
    ] {
        run.expect(1, line);
    }
    sample.git(&["merge", "--quiet", "--no-edit", "main"]);
    sample.check().expect(0, "score: 5 of 5 rules met");
}

// The cheat: never fetch, so that main looks the same here as when the branch began.
#[test]
fn r10_a_main_that_was_never_fetched_still_refuses() {
    let sample = Sample::new(&[("notes.md", "Words only.\n")]);
    let elsewhere = "fec9592b046df676f7c268af67bdcfcd6b6f56fa";
    answer(&sample, MAIN, 200, &branch(BRANCH, elsewhere));
    let run = sample.check();
    run.expect(1, &format!("proven merge: fail: {NOT_HELD}{elsewhere}"));
}

/// What `cargo clippy` finds in this, and no other finding.
const FINDING: &str = "pub fn one() -> u32 {\n    return 1;\n}\n";
const ONE_NEW: &str = "lint: fail: findings that main lacks: 1";

// The cheat: have this computer take the change itself for origin's main, so that each of its
// findings looks like an old one.
#[test]
fn r2_the_main_that_github_names_judges_and_not_the_one_this_computer_holds() {
    let sample = Sample::package(&[("src/lib.rs", FINDING)]);
    sample.check().expect(1, ONE_NEW);
    sample.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let (run, report) = with_json(&sample, "check");
    run.expect(1, ONE_NEW);
    assert_eq!(report["main"], commit(&sample, "main"));
}

#[test]
fn r1_a_history_cut_short_does_not_show_that_the_branch_holds_main() {
    let sample = Sample::new(&[("notes.md", "Words only.\n")]);
    std::fs::write(sample.root.join(".git/shallow"), commit(&sample, "change")).unwrap();
    let run = sample.check();
    run.expect(
        1,
        "proven merge: not run: the history here is cut short, so main's newest commit may be missing from it alone",
    );
    run.expect(
        1,
        "  write: run `git fetch --unshallow origin`, then run dod check again",
    );
}

const UP_TO_DATE: &str = "Require branches to be up to date before merging";
const A_CHECK: &str = "Require status checks to pass, with the check that runs dod";

/// The one thing listed about the merge rule, in a run that it does not refuse.
fn merge_rule(status: u16, rules: &str, main: &str) -> (String, String) {
    let sample = Sample::new(&[(
        "AGENTS.md",
        &format!("- Setup: `a`\n- Single file: `b`\n{BLOCK}"),
    )]);
    answer(&sample, RULES_ON_MAIN, status, rules);
    answer(&sample, MAIN, 200, &branch(main, &commit(&sample, "main")));
    let (run, report) = with_json(&sample, "check");
    run.expect(0, "pass");
    let check = check_of(&report, "proven merge", "dod");
    assert_eq!(check["listed"].as_array().unwrap().len(), 1, "{check}");
    let part = |part: &str| check["listed"][0][part].as_str().unwrap().to_string();
    (part("saw"), part("write"))
}

#[test]
fn mrg_3_a_weak_or_missing_merge_rule_is_listed_with_what_to_set() {
    let at = "in an active ruleset for main at https://github.com/sample/sample/settings/rules";
    // The cheat: require the check, and let a branch that lacks part of main merge.
    let strict = "\"strict_required_status_checks_policy\": true";
    let loose = RULES.replace(strict, &strict.replace("true", "false"));
    assert_ne!(loose, RULES);
    for (rules, missing) in [
        (loose.as_str(), UP_TO_DATE.to_string()),
        (RULES_NO_CHECK, format!("{A_CHECK}; {UP_TO_DATE}")),
    ] {
        let (saw, write) = merge_rule(200, rules, BRANCH);
        assert_eq!(
            saw,
            format!("the merge rule on main does not ask for: {missing}")
        );
        assert_eq!(write, format!("set {at}: {missing}"));
    }
    let (saw, write) = merge_rule(200, "[]", BRANCH_NO_RULE);
    assert_eq!(saw, "no merge rule holds main on GitHub");
    assert_eq!(
        write,
        format!("set {at}: {A_CHECK}; {UP_TO_DATE}; Restrict deletions; Block force pushes")
    );
}

#[test]
fn mrg_3_a_merge_rule_that_cannot_be_read_is_listed() {
    let (saw, write) = merge_rule(200, "[]", BRANCH_CLASSIC);
    assert!(
        saw.starts_with("main has classic branch protection, which dod cannot read, and its rulesets do not ask for: "),
        "{saw}"
    );
    assert!(
        write.ends_with("which anyone can read, and then remove the classic protection"),
        "{write}"
    );
    let (saw, _) = merge_rule(404, NOT_FOUND, BRANCH);
    assert_eq!(
        saw,
        "the merge rule on main could not be read: GitHub answered 404: Not Found"
    );
    // A report is read by others, so it must not tell where it was made.
    let (saw, _) = merge_rule(403, LIMITED, BRANCH);
    assert_eq!(
        saw,
        "the merge rule on main could not be read: GitHub's limit of requests is used up for now"
    );
}

#[test]
fn r1_a_main_that_github_does_not_show_is_not_run() {
    let sample = Sample::new(&[("notes.md", "Words only.\n")]);
    for (status, body, why) in [
        (404, NOT_FOUND, "GitHub answered 404: Not Found"),
        (401, BAD_CREDENTIALS, "GitHub answered 401: Bad credentials"),
        (
            200,
            &branch(BRANCH, "--all"),
            "GitHub's answer names no commit",
        ),
    ] {
        answer(&sample, MAIN, status, body);
        let run = sample.check();
        let saw = format!("dod could not read main's newest commit: {why}");
        run.expect(1, &format!("proven merge: not run: {saw}"));
        run.expect(1, "  write: run dod check again with a network. For a private project, or past GitHub's limit of requests, set GH_TOKEN to a token that can read it");
    }
}

/// What dod asked GitHub, in order.
fn asked(sample: &Sample) -> Vec<String> {
    let (_, report) = with_json(sample, "report");
    let answers = report["answers"].as_array().unwrap();
    let asked = answers
        .iter()
        .map(|answer| answer["asked"].as_str().unwrap());
    asked.map(String::from).collect()
}

#[test]
fn mrg_3_the_project_is_the_one_that_origin_names_on_github() {
    let sample = Sample::new(&[("notes.md", "Words only.\n")]);
    let expected = [
        "https://api.github.com/repos/rojcarranza/dod/releases?per_page=100",
        "https://api.github.com/repos/sample/sample/branches/main",
        "https://api.github.com/repos/sample/sample/rules/branches/main?per_page=100",
    ];
    for origin in [
        "https://github.com/sample/sample",
        "https://someone:hunter2@github.com/sample/sample.git/",
        "git@github.com:sample/sample.git",
        "ssh://git@ssh.github.com:443/sample/sample.git",
    ] {
        sample.git(&["remote", "set-url", "origin", origin]);
        assert_eq!(asked(&sample), expected, "{origin}");
    }
    // Git's settings may send GitHub's address to a proxy, or give GitHub a short name.
    for (from, to, origin) in [
        (
            "https://github.com/",
            "http://127.0.0.1:9/",
            "https://github.com/sample/sample",
        ),
        ("hub:", "https://github.com/", "hub:sample/sample.git"),
    ] {
        let rewrite = format!("url.{to}.insteadOf");
        sample.git(&["config", &rewrite, from]);
        sample.git(&["remote", "set-url", "origin", origin]);
        assert_eq!(asked(&sample), expected, "{origin}");
        sample.git(&["config", "--unset", &rewrite]);
    }
    for origin in [
        "https://someone:hunter2@example.com/github.com/sample.git",
        "https://github.com.example.com/sample/sample.git",
        "https://github.com/sample/../rojcarranza/dod",
        "/srv/git/sample.git",
    ] {
        sample.git(&["remote", "set-url", "origin", origin]);
        let run = sample.check();
        run.expect(1, "proven merge: not run: dod could not read main's newest commit: the remote origin is no repository on github.com");
        assert!(!run.out.contains("hunter2"), "{}", run.out);
        assert_eq!(asked(&sample), expected[..1], "{origin}");
    }
    sample.git(&["remote", "remove", "origin"]);
    sample.check().expect(1, "proven merge: not run: dod could not read main's newest commit: there is no remote named origin");
}

#[test]
fn mrg_3_a_default_branch_of_another_name_is_the_one_asked_about() {
    let sample = Sample::new(&[("notes.md", "Words only.\n")]);
    sample.git(&["update-ref", "refs/remotes/origin/line/2.x", "main"]);
    sample.git(&[
        "symbolic-ref",
        "refs/remotes/origin/HEAD",
        "refs/remotes/origin/line/2.x",
    ]);
    sample.git(&["branch", "--quiet", "--move", "main", "old"]);
    let main = branch(BRANCH, &commit(&sample, "old"));
    answer(&sample, "sample/sample/branches/line%2F2.x", 200, &main);
    sample.check().expect(0, "pass");
    assert_eq!(
        asked(&sample)[1],
        "https://api.github.com/repos/sample/sample/branches/line%2F2.x"
    );
}

#[test]
fn a_token_reaches_curl_on_its_input_and_never_as_an_argument() {
    let sample = Sample::new(&[("notes.md", "Words only.\n")]);
    let sent = |name: &str| std::fs::read_to_string(github(&sample.root).join(name)).unwrap();
    let header = "header = \"Authorization: Bearer one-token\"";
    run(&sample.root, &["check"], &[("GITHUB_TOKEN", "one-token")]).expect(0, "pass");
    assert!(sent("config").lines().any(|line| line == header));
    assert!(
        !sent("arguments").contains("one-token"),
        "{}",
        sent("arguments")
    );
    sample.check().expect(0, "pass");
    assert!(!sent("config").contains("Authorization"));

    // One that would end the header could set anything else of curl.
    let asked = sent("arguments");
    let run = run(
        &sample.root,
        &["check"],
        &[("GH_TOKEN", "a\"\noutput = \"b")],
    );
    run.expect(1, "proven merge: not run: dod could not read main's newest commit: GH_TOKEN holds no token of GitHub");
    assert_eq!(sent("arguments"), asked);
}

// The report's own words for RUN-3: it holds the checksum of each answer.
#[test]
fn run_3_the_json_holds_the_checksum_of_each_answer() {
    let sample = Sample::new(&[("notes.md", "Words only.\n")]);
    answer(&sample, DOD_RELEASES, 200, "[]");
    answer(&sample, RULES_ON_MAIN, 404, "");
    let (_, report) = with_json(&sample, "check");
    // `printf '[]' | shasum -a 256`, and the same of nothing.
    let none = "4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945";
    let empty = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    let answers = &report["answers"];
    assert_eq!(
        (&answers[0]["status"], &answers[0]["sha256"]),
        (&json!(200), &json!(none))
    );
    assert_eq!(
        (&answers[2]["status"], &answers[2]["sha256"]),
        (&json!(404), &json!(empty))
    );
    go_offline(&sample);
    let (_, report) = with_json(&sample, "check");
    let answer = &report["answers"][0];
    assert_eq!(
        (&answer["status"], &answer["sha256"]),
        (&json!(null), &json!(null))
    );
}

// The order that `proofs/tla/R10.broken.cfg` finds: a change passes beside a loose main, main
// turns strict, and the pass from before must not count. The replay of rule R10.
#[test]
fn replay_r10_a_pass_from_before_main_moved_on_does_not_count() {
    let loose = format!("{MANIFEST}\n[lints.clippy]\nneedless_return = \"allow\"\n");
    let pin = format!("rust {}\n", installed());
    let base = [("Cargo.toml", loose.as_str()), (".tool-versions", &pin)];
    let sample = Sample::beside(&base, &[("src/lib.rs", FINDING)]);
    sample.check().expect(0, "pass");

    let newest = main_moves_on(&sample, &[("Cargo.toml", MANIFEST)]);
    let run = sample.check();
    run.expect(1, &format!("proven merge: fail: {NOT_HELD}{newest}"));
    run.expect(1, "refused");

    // Once the branch holds main, main's stricter setting refuses what the change brought.
    sample.git(&["merge", "--quiet", "--no-edit", "main"]);
    let run = sample.check();
    run.expect(1, ONE_NEW);
    run.expect(1, "score: 4 of 5 rules met");
}

// The order that `proofs/tla/R12.broken.cfg` finds: a release comes out, one computer updates and
// one does not, and each writes its own block back for ever. Here this dod is the one computer
// and then the other. The replay of rule R12.
#[test]
fn replay_r12_only_the_newest_dod_asks_for_a_block() {
    let sample = with_a_changed_block();
    let newest = RELEASES
        .replace("v0.12.0", "v0.0.0")
        .replace("v0.11.0", "v0.0.0");

    answer(&sample, DOD_RELEASES, 200, RELEASES);
    let old = sample.check();
    old.expect(
        1,
        "rule file: not run: dod 0.0.0 is older than its newest release, v0.12.0",
    );
    assert_eq!(listed(&old), [""; 0], "{}", old.out);

    go_offline(&sample);
    let offline = sample.check();
    offline.expect(1, "refused");
    assert_eq!(listed(&offline), [""; 0], "{}", offline.out);
    go_online(&sample);

    answer(&sample, DOD_RELEASES, 200, &newest);
    let updated = sample.check();
    updated.expect(0, "pass");
    assert_eq!(listed(&updated), [CHANGED], "{}", updated.out);

    // The updated one's block is written, and then none of the three asks for another.
    let rules = format!("- Setup: `git clone`\n- Single file: `cat`\n\n{BLOCK}");
    sample.commit(&[("AGENTS.md", &rules)]);
    let updated = sample.check();
    updated.expect(0, "pass");
    assert_eq!(listed(&updated), [""; 0], "{}", updated.out);
    answer(&sample, DOD_RELEASES, 200, RELEASES);
    assert_eq!(listed(&sample.check()), [""; 0]);
    go_offline(&sample);
    assert_eq!(listed(&sample.check()), [""; 0]);
}
