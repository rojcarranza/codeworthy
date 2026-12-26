//! Takes out of a copy's own nextest configuration what would change which tests run, or would
//! count one that did not finish. The configuration of the project wins over the one dod passes.

use toml::{Table, Value};

use crate::sides::{Tree, put};

const FILE: &str = ".config/nextest.toml";

/// Returns what was taken out, for the report.
pub fn seal(tree: &Tree) -> Result<Vec<String>, String> {
    let mut dropped = Vec::new();
    for name in &tree.tracked {
        if !format!("/{name}").ends_with(&format!("/{FILE}")) {
            continue;
        }
        // A file that is no TOML stays as it is, and nextest refuses it.
        let text = std::fs::read_to_string(tree.root.join(name)).unwrap_or_default();
        let Ok(mut table) = text.parse::<Table>() else {
            continue;
        };
        let mut out = Vec::new();
        take_out(&mut table, &mut out);
        put(&tree.root, name, table.to_string())?;
        out.sort_unstable();
        out.dedup();
        dropped.extend(
            out.iter()
                .map(|key| format!("{name} sets {key}, which dod does not follow")),
        );
    }
    Ok(dropped)
}

fn take_out(table: &mut Table, out: &mut Vec<&'static str>) {
    // Both say where the report goes, which dod has to know.
    table.remove("store");
    let Some(Value::Table(profiles)) = table.get_mut("profile") else {
        return;
    };
    for profile in profiles.iter_mut().filter_map(|(_, it)| it.as_table_mut()) {
        settings(profile, out);
        for list in ["overrides", "scripts"] {
            let Some(Value::Array(entries)) = profile.get_mut(list) else {
                continue;
            };
            let entries = entries.iter_mut().filter_map(Value::as_table_mut);
            entries.for_each(|entry| settings(entry, out));
        }
    }
}

/// A profile and each of its overrides hold the same settings.
fn settings(table: &mut Table, out: &mut Vec<&'static str>) {
    table.remove("junit");
    // A wrapper is started in place of the test, and may pass without it.
    for key in ["default-filter", "run-wrapper", "list-wrapper"] {
        if table.remove(key).is_some() {
            out.push(key);
        }
    }
    // It may say that a test which ran out of time passed.
    if let Some(Value::Table(slow)) = table.get_mut("slow-timeout")
        && slow.remove("on-timeout").is_some()
    {
        out.push("slow-timeout.on-timeout");
    }
}
