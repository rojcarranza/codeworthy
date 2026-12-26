//! Reads the Rust version a project pins, from its tracked pin files alone. A file Git does not
//! track would give each computer its own pins.

use std::path::Path;

use dod_core::{Pin, pin_state};
use toml::{Table, Value};

use crate::report::Fix;
use crate::rust::Rule;

/// What one pin file says about Rust.
struct Source {
    file: &'static str,
    /// Every version it names, exact or not.
    named: Vec<String>,
}

impl Source {
    /// The names that are one release, such as `1.97.0`. `stable` or `1.97` would let two
    /// computers run two versions, so they pin nothing.
    fn exact(&self) -> Vec<&str> {
        let number = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
        let release = |v: &&str| v.split('.').count() == 3 && v.split('.').all(number);
        self.named
            .iter()
            .map(String::as_str)
            .filter(release)
            .collect()
    }

    fn named(&self) -> String {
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

fn rust(root: &Path, tracked: &[String]) -> Result<Vec<Source>, String> {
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

/// How a rule's tool stands against the pins.
pub struct Pinned {
    pub pin: Pin,
    pub version: Option<String>,
    /// Why the tool is not the pinned one, naming both versions, and what mends that.
    pub fix: Option<Fix>,
    /// What the tool said in place of its version.
    pub log: String,
}

pub fn judge(
    root: &Path,
    tracked: &[String],
    release: Result<String, String>,
    rule: &Rule,
) -> Pinned {
    let sources = rust(root, tracked);
    let found = release.as_deref().ok();
    let exact: Vec<(&str, Vec<&str>)> = sources
        .iter()
        .flatten()
        .map(|source| (source.file, source.exact()))
        .filter(|(_, versions)| !versions.is_empty())
        .collect();
    let versions: Vec<Vec<&str>> = exact.iter().map(|(_, v)| v.clone()).collect();
    let pin = match sources {
        Ok(_) => pin_state(&versions, found),
        // A file that cannot be read may pin another version, so the others do not count.
        Err(_) => Pin::Absent,
    };

    let version = found.map(String::from);
    let found = found.unwrap_or("no version");
    let tool = rule.tool;
    let unpinned = match (&sources, pin) {
        (_, Pin::Matches) => None,
        (Err(why), _) => Some((why.clone(), "mend that pin file and commit it".into())),
        (Ok(_), Pin::Differs) => {
            let pinned: Vec<String> = exact
                .iter()
                .map(|(file, versions)| format!("{} ({file})", versions.join(" or ")))
                .collect();
            let agreed = versions[0]
                .iter()
                .find(|version| versions.iter().all(|all| all.contains(version)));
            let write = match agreed {
                Some(pinned) => format!(
                    "install Rust {pinned} with its {tool}, and have its rustc and {tool} \
                     first on the search path"
                ),
                None => "make every pin file name the same Rust release".into(),
            };
            let saw = format!("pinned Rust {}, found {found}", pinned.join(" and "));
            Some((saw, write))
        }
        (Ok(sources), Pin::Absent) => {
            let loose: String = sources
                .iter()
                .map(|source| format!("; {} says {}", source.file, source.named()))
                .collect();
            let release = version
                .as_deref()
                .unwrap_or("<three numbers, such as 1.97.0>");
            let write = format!(
                "`channel = \"{release}\"` under `[toolchain]` in rust-toolchain.toml, \
                 and commit it"
            );
            Some((
                format!("no tracked pin file names an exact Rust version, found {found}{loose}"),
                write,
            ))
        }
    };
    Pinned {
        pin,
        version,
        fix: unpinned.map(|(saw, write)| Fix {
            saw,
            cause: format!(
                "the {} check counts only from the {tool} of the Rust release that the project \
                 pins",
                rule.name
            ),
            write,
        }),
        log: release.err().unwrap_or_default(),
    }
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
