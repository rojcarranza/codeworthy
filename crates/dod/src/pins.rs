//! Reads the Rust version a project pins, from its tracked pin files alone. A file Git does not
//! track would give each computer its own pins.

use std::path::Path;

use toml::{Table, Value};

/// What one pin file says about Rust.
pub struct Source {
    pub file: &'static str,
    /// Every version it names, exact or not.
    named: Vec<String>,
}

impl Source {
    /// The names that are one release, such as `1.97.0`. `stable` or `1.97` would let two
    /// computers run two versions, so they pin nothing.
    pub fn exact(&self) -> Vec<&str> {
        let number = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
        let release = |v: &&str| v.split('.').count() == 3 && v.split('.').all(number);
        self.named
            .iter()
            .map(String::as_str)
            .filter(release)
            .collect()
    }

    pub fn named(&self) -> String {
        self.named.join(" ")
    }
}

type Reader = fn(&str) -> Result<Vec<String>, String>;

/// rustup's own files, then mise's.
const FILES: [(&str, Reader); 6] = [
    ("rust-toolchain", legacy_toolchain),
    ("rust-toolchain.toml", toolchain),
    ("mise.toml", mise),
    (".mise.toml", mise),
    ("mise.lock", mise),
    (".tool-versions", tool_versions),
];

pub fn rust(root: &Path, tracked: &[String]) -> Result<Vec<Source>, String> {
    let mut sources = Vec::new();
    for (file, read) in FILES {
        if !tracked.iter().any(|path| path == file) {
            continue;
        }
        let named = std::fs::read_to_string(root.join(file))
            .map_err(|why| why.to_string())
            .and_then(|text| read(&text))
            .map_err(|why| format!("{file} cannot be read: {why}"))?;
        if !named.is_empty() {
            sources.push(Source { file, named });
        }
    }
    Ok(sources)
}

fn table(text: &str) -> Result<Table, String> {
    text.parse().map_err(|why: toml::de::Error| why.to_string())
}

fn toolchain(text: &str) -> Result<Vec<String>, String> {
    let table = table(text)?;
    let channel = table.get("toolchain").and_then(|t| t.get("channel"));
    Ok(channel
        .and_then(Value::as_str)
        .map(String::from)
        .into_iter()
        .collect())
}

/// The older name holds either a channel alone on one line, or TOML.
fn legacy_toolchain(text: &str) -> Result<Vec<String>, String> {
    match text.trim() {
        line if !line.contains(['\n', '[']) => Ok(vec![line.to_string()]),
        _ => toolchain(text),
    }
}

/// The versions of a tool's entry: a string, a table with `version`, or a list of either.
fn versions(entry: &Value) -> Vec<String> {
    match entry {
        Value::String(version) => vec![version.clone()],
        Value::Table(table) => table.get("version").map(versions).unwrap_or_default(),
        Value::Array(entries) => entries.iter().flat_map(versions).collect(),
        _ => Vec::new(),
    }
}

/// mise knows its own Rust by two names. A lock's `[[tools.rust]]` entries have the shape of a
/// list here, so this reads `mise.lock` too.
fn mise(text: &str) -> Result<Vec<String>, String> {
    let table = table(text)?;
    let Some(tools) = table.get("tools") else {
        return Ok(Vec::new());
    };
    Ok(["rust", "core:rust"]
        .iter()
        .filter_map(|name| tools.get(name))
        .flat_map(versions)
        .collect())
}

fn tool_versions(text: &str) -> Result<Vec<String>, String> {
    Ok(text
        .lines()
        .filter_map(|line| {
            let mut words = line.split('#').next()?.split_whitespace();
            matches!(words.next(), Some("rust" | "core:rust")).then_some(words)
        })
        .flatten()
        .map(String::from)
        .collect())
}
