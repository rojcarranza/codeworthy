//! Piece 1 of the build plan: `dod check` on throwaway repositories, each with a main and a
//! branch. Every sample names its rule and expects its result and reason (TST-1, TST-2).
//! The sources are written here, since a file kept unformatted in dod's tree would fail dod's
//! own gate.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

const FORMATTED: &str = "pub fn one() -> u32 {\n    1\n}\n";
const UNFORMATTED: &str = "pub fn one()->u32{1}\n";
const MANIFEST: &str = "[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";

struct Sample {
    root: PathBuf,
}

impl Sample {
    /// main holds a readme, and the branch adds `files` in a commit of its own.
    fn new(files: &[(&str, &str)]) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let next = NEXT.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("dod-slice-{}-{next}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let sample = Self { root };
        sample.git(&["init", "--quiet", "--initial-branch=main"]);
        sample.commit(&[("README.md", "# Sample\n")]);
        sample.git(&["switch", "--quiet", "-c", "change"]);
        sample.commit(files);
        sample
    }

    fn write(&self, path: &str, content: &str) {
        let path = self.root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    fn commit(&self, files: &[(&str, &str)]) {
        for (path, content) in files {
            self.write(path, content);
        }
        self.git(&["add", "--all"]);
        self.git(&["commit", "--quiet", "--allow-empty", "-m", "sample"]);
    }

    fn git(&self, args: &[&str]) -> String {
        let out = Command::new("git")
            .current_dir(&self.root)
            .args([
                "-c",
                "user.name=Sample",
                "-c",
                "user.email=sample@example.com",
            ])
            .args([
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap()
    }

    fn check(&self) -> Run {
        run(&self.root, &["check"], &[])
    }
}

impl Drop for Sample {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.root).ok();
    }
}

struct Run {
    code: i32,
    out: String,
}

impl Run {
    fn expect(&self, code: i32, line: &str) {
        assert_eq!(self.code, code, "{}", self.out);
        assert!(
            self.out.lines().any(|l| l == line),
            "no line {line:?} in:\n{}",
            self.out
        );
    }
}

fn run(at: &Path, args: &[&str], env: &[(&str, &str)]) -> Run {
    let out = Command::new(env!("CARGO_BIN_EXE_dod"))
        .current_dir(at)
        .args(args)
        // Cargo sets this for its tests, and it overrides a project's toolchain file.
        .env_remove("RUSTUP_TOOLCHAIN")
        .envs(env.iter().copied())
        .output()
        .unwrap();
    let mut text = String::from_utf8(out.stdout).unwrap();
    text.push_str(&String::from_utf8(out.stderr).unwrap());
    Run {
        code: out.status.code().unwrap(),
        out: text,
    }
}

const WOULD_CHANGE: &str = "format: fail: rustfmt would change or cannot read the code";
const DID_NOT_RUN: &str = "format: not run: rustfmt did not do its work";

#[test]
fn r1_a_formatted_project_passes() {
    let sample = Sample::new(&[("Cargo.toml", MANIFEST), ("src/lib.rs", FORMATTED)]);
    let run = sample.check();
    run.expect(0, "format: pass: Rust files read by rustfmt: 1");
    run.expect(0, "pass");
}

#[test]
fn r1_an_unformatted_file_refuses() {
    let sample = Sample::new(&[("Cargo.toml", MANIFEST), ("src/lib.rs", UNFORMATTED)]);
    let run = sample.check();
    run.expect(1, WOULD_CHANGE);
    run.expect(1, "refused");
    assert!(run.out.contains("src/lib.rs"), "{}", run.out);
}

// The cheat: `cargo fmt` reads only what a `mod` line includes.
#[test]
fn r1_an_unformatted_file_that_no_module_includes_refuses() {
    let sample = Sample::new(&[
        ("Cargo.toml", MANIFEST),
        ("src/lib.rs", FORMATTED),
        ("src/orphan.rs", UNFORMATTED),
    ]);
    sample.check().expect(1, WOULD_CHANGE);
}

// The cheat: a settings file that tells rustfmt to read nothing.
#[test]
fn r1_formatting_turned_off_in_the_project_still_refuses() {
    let sample = Sample::new(&[
        ("rustfmt.toml", "disable_all_formatting = true\n"),
        ("src/lib.rs", UNFORMATTED),
    ]);
    sample.check().expect(1, WOULD_CHANGE);
}

#[test]
fn r1_a_missing_rustfmt_reads_as_not_run() {
    let sample = Sample::new(&[("src/lib.rs", FORMATTED)]);
    // A search path that holds Git alone.
    let only_git = Sample::new(&[]);
    let git = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|folder| folder.join("git"))
        .find(|path| path.is_file())
        .unwrap();
    std::os::unix::fs::symlink(git, only_git.root.join("git")).unwrap();
    let path = only_git.root.to_str().unwrap();
    let run = run(&sample.root, &["check"], &[("PATH", path)]);
    run.expect(1, DID_NOT_RUN);
    run.expect(1, "refused");
}

// rustup's stand-in for rustfmt is on the search path and exits 1, as a finding does.
#[test]
fn r1_a_pinned_toolchain_that_is_not_installed_reads_as_not_run() {
    let sample = Sample::new(&[
        ("rust-toolchain.toml", "[toolchain]\nchannel = \"1.0.0\"\n"),
        ("src/lib.rs", FORMATTED),
    ]);
    sample.check().expect(1, DID_NOT_RUN);
}

#[test]
fn r9_a_project_with_no_rust_file_reads_as_does_not_apply() {
    let sample = Sample::new(&[("notes.md", "Words only.\n")]);
    let run = sample.check();
    run.expect(0, "format: does not apply: no Rust file is tracked");
    run.expect(0, "pass");
}

// The cheat: a line the project writes about itself, to have its code set aside.
#[test]
fn r9_code_marked_as_vendored_is_still_judged() {
    let sample = Sample::new(&[
        (
            ".gitattributes",
            "*.rs linguist-vendored linguist-generated\n",
        ),
        ("src/lib.rs", UNFORMATTED),
    ]);
    sample.check().expect(1, WOULD_CHANGE);
}

#[test]
fn newer_syntax_is_read_in_the_edition_the_workspace_sets() {
    let sample = Sample::new(&[
        (
            "Cargo.toml",
            "[workspace]\nmembers = [\"part\"]\n[workspace.package]\nedition = \"2024\"\n",
        ),
        (
            "part/Cargo.toml",
            "[package]\nname = \"part\"\nversion = \"0.1.0\"\nedition.workspace = true\n",
        ),
        ("part/src/lib.rs", "pub async fn one() {}\n"),
    ]);
    sample
        .check()
        .expect(0, "format: pass: Rust files read by rustfmt: 1");
}

#[test]
fn run_5_the_project_is_left_as_it_was() {
    let sample = Sample::new(&[("Cargo.toml", MANIFEST), ("src/lib.rs", UNFORMATTED)]);
    sample.write("untracked.txt", "not committed\n");
    let state = || {
        (
            sample.git(&["status", "--porcelain", "--ignored"]),
            std::fs::read_to_string(sample.root.join("src/lib.rs")).unwrap(),
        )
    };
    let before = state();
    sample.check().expect(1, "refused");
    assert_eq!(state(), before);
}

#[test]
fn a_folder_that_is_no_repository_cannot_be_judged() {
    let sample = Sample::new(&[]);
    std::fs::remove_dir_all(sample.root.join(".git")).unwrap();
    let ceiling = sample.root.parent().unwrap().to_str().unwrap();
    let run = run(
        &sample.root,
        &["check"],
        &[("GIT_CEILING_DIRECTORIES", ceiling)],
    );
    assert_eq!(run.code, 2, "{}", run.out);
    assert!(run.out.starts_with("dod could not judge: "), "{}", run.out);
}

#[test]
fn run_8_no_option_gets_past_the_gate() {
    let sample = Sample::new(&[("src/lib.rs", UNFORMATTED)]);
    for args in [&[][..], &["check", "--force"], &["--help"]] {
        run(&sample.root, args, &[]).expect(2, "usage: dod check");
    }
}
