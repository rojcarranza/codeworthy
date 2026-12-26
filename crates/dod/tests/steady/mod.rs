//! What a report says apart from what differs between two runs.

/// The text with how long each tool and the whole check took cut off its line.
pub fn without_times(out: &str) -> String {
    let steady = |line: &str| match line.rsplit_once(" in ") {
        Some((line, took)) if took.ends_with(" ms") => format!("{line}\n"),
        Some((line, _)) if line.ends_with(", checked") => format!("{line} in\n"),
        _ => format!("{line}\n"),
    };
    out.lines().map(steady).collect()
}
