//! The throwaway repositories the end-to-end samples run dod on, each with a main and a branch.
//! The sources are written here, since a file kept unformatted in dod's tree would fail dod's
//! own gate.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

pub const FORMATTED: &str = "pub fn one() -> u32 {\n    1\n}\n";
pub const UNFORMATTED: &str = "pub fn one()->u32{1}\n";
pub const MANIFEST: &str =
    "[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";

pub struct Sample {
    pub root: PathBuf,
}

impl Sample {
    /// main holds a readme, and the branch adds `files` in a commit of its own.
    pub fn new(files: &[(&str, &str)]) -> Self {
        Self::beside(&[("README.md", "# Sample\n")], files)
    }

    /// A package that pins the Rust on this computer, in a file only mise reads, so that the pin
    /// matches wherever the samples run. `files` may hold another manifest or pin.
    pub fn package(files: &[(&str, &str)]) -> Self {
        let pin = format!("rust {}\n", installed());
        let mut all = vec![("Cargo.toml", MANIFEST), (".tool-versions", pin.as_str())];
        all.extend_from_slice(files);
        Self::new(&all)
    }

    /// main holds `main`, and the branch adds `change` in a commit of its own.
    pub fn beside(main: &[(&str, &str)], change: &[(&str, &str)]) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let next = NEXT.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("dod-sample-{}-{next}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let sample = Self { root };
        sample.git(&["init", "--quiet", "--initial-branch=main"]);
        sample.commit(main);
        sample.git(&["switch", "--quiet", "-c", "change"]);
        sample.commit(change);
        sample
    }

    pub fn write(&self, path: &str, content: &str) {
        let path = self.root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    pub fn commit(&self, files: &[(&str, &str)]) {
        for (path, content) in files {
            self.write(path, content);
        }
        self.git(&["add", "--all"]);
        self.git(&["commit", "--quiet", "--allow-empty", "-m", "sample"]);
    }

    pub fn git(&self, args: &[&str]) -> String {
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

    pub fn check(&self) -> Run {
        run(&self.root, &["check"], &[])
    }
}

impl Drop for Sample {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.root).ok();
    }
}

pub struct Run {
    pub code: i32,
    pub out: String,
}

impl Run {
    pub fn expect(&self, code: i32, line: &str) {
        assert_eq!(self.code, code, "{}", self.out);
        assert!(
            self.out.lines().any(|l| l == line),
            "no line {line:?} in:\n{}",
            self.out
        );
    }
}

pub fn run(at: &Path, args: &[&str], env: &[(&str, &str)]) -> Run {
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

/// The release of the rustc that a project with no toolchain file gets here.
pub fn installed() -> String {
    let out = Command::new("rustc")
        .current_dir(std::env::temp_dir())
        .arg("--version")
        .env_remove("RUSTUP_TOOLCHAIN")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let printed = String::from_utf8(out.stdout).unwrap();
    printed.split_whitespace().nth(1).unwrap().to_string()
}
