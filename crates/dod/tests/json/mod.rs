//! Reads the report that dod writes for a machine.

use serde_json::Value;

use crate::common::{Run, Sample, run};

/// The report's entry for the check of one rule.
pub fn check_of<'a>(report: &'a Value, rule: &str) -> &'a Value {
    let checks = report["checks"].as_array().unwrap();
    checks.iter().find(|check| check["rule"] == rule).unwrap()
}

/// Runs a command and reads back the JSON it wrote outside the sample.
pub fn with_json(sample: &Sample, command: &str) -> (Run, Value) {
    let folder = Sample::new(&[]);
    let file = folder.root.join("report.json");
    let run = run(
        &sample.root,
        &[command, "--json", file.to_str().unwrap()],
        &[],
    );
    let text = std::fs::read_to_string(&file).unwrap_or_else(|why| panic!("{why}: {}", run.out));
    (run, serde_json::from_str(&text).unwrap())
}
