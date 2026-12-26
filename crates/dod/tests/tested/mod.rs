//! A sample whose tests dod can run.

use std::process::Command;

use crate::common::{LAYERS, MANIFEST, Run, Sample, installed, run};

/// Rust with a unit test, 10 lines of code. The two files after it hold 4 and 7.
pub const DOUBLE: &str = "\
pub fn double(n: u32) -> u64 {
    u64::from(n) * 2
}

#[cfg(test)]
mod tests {
    #[test]
    fn doubles_two() {
        assert_eq!(super::double(2), 4);
    }
}
";
const INTEGRATION: &str = "\
#[test]
fn doubles_three() {
    assert_eq!(sample::double(3), 6);
}
";
pub const PROPERTY: &str = "\
use proptest::prelude::*;

proptest! {
    #[test]
    fn doubles_any(n in any::<u32>()) {
        prop_assert_eq!(sample::double(n), u64::from(n) + u64::from(n));
    }
}
";
const PROPTEST: &str = "
[dev-dependencies]
proptest = { version = \"1\", default-features = false, features = [\"std\"] }
";
/// What `cargo generate-lockfile` writes for a package that asks for it.
const PROPTEST_LOCK: &str = include_str!("proptest.lock");

/// main holds a package with one test in each layer that dod runs, all of which pass, and the
/// branch adds `change`. The property test needs proptest itself, whose build takes seconds.
pub fn tested(change: &[(&str, &str)]) -> Sample {
    tested_beside(&[], change)
}

/// The same, where `on_main` adds to main's files or stands in for some.
pub fn tested_beside(on_main: &[(&str, &str)], change: &[(&str, &str)]) -> Sample {
    let pins = format!("rust {}\ncargo-nextest {}\n", installed(), nextest());
    let manifest = format!("{MANIFEST}{PROPTEST}");
    let mut main = vec![
        (".tool-versions", pins.as_str()),
        ("AGENTS.md", LAYERS),
        ("Cargo.toml", &manifest),
        ("Cargo.lock", PROPTEST_LOCK),
        ("src/lib.rs", DOUBLE),
        ("tests/int_double.rs", INTEGRATION),
        ("tests/prop_double.rs", PROPERTY),
    ];
    main.extend_from_slice(on_main);
    Sample::beside(&main, change)
}

/// The whole gate, where `Sample::check` asks for its first stage alone.
pub fn gate(sample: &Sample) -> Run {
    run(&sample.root, &["check"], &[])
}

/// The release of the cargo-nextest that runs these samples.
pub fn nextest() -> String {
    let out = Command::new("cargo-nextest")
        .args(["nextest", "--version"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let printed = String::from_utf8(out.stdout).unwrap();
    printed.split_whitespace().nth(1).unwrap().to_string()
}
