//! Which tracked files are code, and in what language: by extension, or by a `#!` first line.
//! Nothing a project writes about itself takes a file out.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::path::Path;

const EXTENSIONS: &[(&str, &[&str])] = &[
    ("Batch", &["bat", "cmd"]),
    ("C", &["c", "h"]),
    ("C#", &["cs"]),
    ("C++", &["cc", "cpp", "cxx", "hh", "hpp", "hxx"]),
    ("Clojure", &["clj", "cljc", "cljs"]),
    ("Dart", &["dart"]),
    ("Elixir", &["ex", "exs"]),
    ("Erlang", &["erl"]),
    ("Go", &["go"]),
    ("Haskell", &["hs"]),
    ("Java", &["java"]),
    ("JavaScript", &["cjs", "js", "jsx", "mjs"]),
    ("Julia", &["jl"]),
    ("Kotlin", &["kt", "kts"]),
    ("Lean", &["lean"]),
    ("Lua", &["lua"]),
    ("Nix", &["nix"]),
    ("OCaml", &["ml", "mli"]),
    ("Objective-C", &["m", "mm"]),
    ("PHP", &["php"]),
    ("Perl", &["pl", "pm"]),
    ("PowerShell", &["ps1", "psm1"]),
    ("Python", &["py", "pyi"]),
    ("R", &["r", "R"]),
    ("Ruby", &["rb"]),
    ("Rust", &["rs"]),
    ("SQL", &["sql"]),
    ("Scala", &["scala"]),
    ("Shell", &["bash", "bats", "fish", "ksh", "sh", "zsh"]),
    ("Svelte", &["svelte"]),
    ("Swift", &["swift"]),
    ("TLA+", &["tla"]),
    ("TypeScript", &["cts", "mts", "ts", "tsx"]),
    ("Vue", &["vue"]),
    ("Zig", &["zig"]),
];

pub fn of_extension(extension: &str) -> Option<&'static str> {
    EXTENSIONS
        .iter()
        .find(|(_, all)| all.contains(&extension))
        .map(|(language, _)| *language)
}

/// The non-blank lines of the tracked code, for each language.
pub fn lines(root: &Path, tracked: &[String]) -> BTreeMap<String, u64> {
    let mut lines = BTreeMap::new();
    for file in tracked {
        let path = root.join(file);
        // A link may lead out of the project, and a submodule is a folder.
        if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
            continue;
        }
        let extension = Path::new(file).extension().and_then(|e| e.to_str());
        let by_extension = extension.and_then(of_extension).map(String::from);
        let Some(language) = by_extension.or_else(|| shebang(&path)) else {
            continue;
        };
        let text = std::fs::read(&path).unwrap_or_default();
        let count = text
            .split(|byte| *byte == b'\n')
            .filter(|line| !line.trim_ascii().is_empty())
            .count();
        *lines.entry(language).or_insert(0) += count as u64;
    }
    lines
}

/// The language a script's first line names. An interpreter dod does not know keeps its name.
fn shebang(path: &Path) -> Option<String> {
    let mut start = Vec::new();
    let file = std::fs::File::open(path).ok()?;
    let mut reader = BufReader::new(std::io::Read::take(file, 256));
    reader.read_until(b'\n', &mut start).ok()?;
    let line = String::from_utf8_lossy(&start);
    let mut words = line.strip_prefix("#!")?.split_whitespace();
    let program = words.next().filter(|word| word.starts_with('/'))?;
    let mut name = program.rsplit('/').next()?;
    if name == "env" {
        name = words.find(|word| !word.starts_with('-') && !word.contains('='))?;
    }
    let language = match name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.') {
        "sh" | "ash" | "bash" | "bats" | "dash" | "fish" | "ksh" | "zsh" => "Shell",
        "python" => "Python",
        "node" => "JavaScript",
        "ruby" => "Ruby",
        "perl" => "Perl",
        "pwsh" => "PowerShell",
        _ => return Some(format!("{name} script")),
    };
    Some(language.into())
}
