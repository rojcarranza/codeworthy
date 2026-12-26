//! Which proptest the property layer runs with, read from the `Cargo.lock` that pins it.

use dod_core::Pin;
use toml::{Table, Value};

use crate::nextest::Selection;
use crate::report::Fix;
use crate::sides::Tree;

/// The first release that reads the seed from a variable. An older one draws other inputs in each
/// run, so two runs of one commit could give two verdicts.
const SEEDED: (u64, u64) = (1, 7);

/// Whether the lock names a proptest that dod can give a seed. One that names none is no fault
/// here: with no property test, no input is counted, and the layer fails for that.
pub fn pinned(tree: &Tree, selection: &Selection) -> Result<(), (Pin, Fix)> {
    let cause = "each run has to try the same generated inputs, or one commit could get two \
                 verdicts";
    let Some(lock) = selection.lock(&tree.tracked) else {
        let fix = Fix {
            saw: "no tracked Cargo.lock pins the packages of the property tests".into(),
            cause: cause.into(),
            write: "run `cargo generate-lockfile`, and commit Cargo.lock".into(),
        };
        return Err((Pin::Absent, fix));
    };
    let versions = std::fs::read_to_string(tree.root.join(&lock))
        .map_err(|why| why.to_string())
        .and_then(|text| versions(&text));
    match versions {
        Err(why) => {
            let fix = Fix {
                saw: format!("{lock} cannot be read: {why}"),
                cause: cause.into(),
                write: "mend it and commit it".into(),
            };
            Err((Pin::Absent, fix))
        }
        Ok(versions) => match versions.iter().find(|version| !is_seeded(version)) {
            None => Ok(()),
            Some(old) => {
                let fix = Fix {
                    saw: format!("{lock} pins proptest {old}, which takes no seed"),
                    cause: cause.into(),
                    write: format!(
                        "run `cargo update proptest`, so that it is {}.{} or newer",
                        SEEDED.0, SEEDED.1
                    ),
                };
                Err((Pin::Differs, fix))
            }
        },
    }
}

fn versions(lock: &str) -> Result<Vec<String>, String> {
    let table: Table = lock
        .parse()
        .map_err(|why: toml::de::Error| why.to_string())?;
    let packages = table.get("package").and_then(Value::as_array);
    let versions = packages.into_iter().flatten().filter_map(|package| {
        let is_it = package.get("name")?.as_str()? == "proptest";
        is_it.then(|| package.get("version")?.as_str().map(String::from))?
    });
    Ok(versions.collect())
}

fn is_seeded(version: &str) -> bool {
    let mut parts = version.split('.').map(str::parse);
    match (parts.next(), parts.next()) {
        (Some(Ok(major)), Some(Ok(minor))) => (major, minor) >= SEEDED,
        _ => false,
    }
}
