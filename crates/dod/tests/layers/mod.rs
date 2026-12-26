//! The rule file's table with other rows, and the report's entry for one layer.

use serde_json::Value;

/// The table with other rows for some layers. An empty row takes the layer out.
pub fn table(whole: &str, rows: &[(&str, &str)]) -> String {
    let mut table = String::new();
    for line in whole.lines() {
        let of = |(layer, _): &&(&str, &str)| line.starts_with(&format!("| {layer} |"));
        let line = rows.iter().find(of).map_or(line, |(_, row)| row);
        if line.is_empty() && table.ends_with("|\n") {
            continue;
        }
        table.push_str(&format!("{line}\n"));
    }
    table
}

/// The row of a layer in the gate.
pub fn row(layer: &str, command: &str) -> String {
    format!("| {layer} | `{command}` | gate |")
}

/// The report's entry for a layer.
pub fn layer<'a>(report: &'a Value, name: &str) -> &'a Value {
    let mut checks = report["checks"].as_array().unwrap().iter();
    checks.find(|check| check["layer"] == name).unwrap()
}
