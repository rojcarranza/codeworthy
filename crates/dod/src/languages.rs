//! Which tracked files are code, and in what language: by extension, or by a `#!` first line.
//! Nothing a project writes about itself takes a file out.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

use dod_core::{File, Language};

/// The languages dod judges.
pub const JUDGED: [Language; 2] = [Language::Rust, Language::Shell];

/// The other ones.
const EXTENSIONS: &[(&str, &[&str])] = &[
    ("Batch", &["bat", "cmd"]),
    ("C", &["c", "h"]),
    ("C#", &["cs"]),
    ("C++", &["cc", "cpp", "cxx", "hh", "hpp", "hxx"]),
    ("Clojure", &["clj", "cljc", "cljs"]),
    ("Dart", &["dart"]),
    ("Elixir", &["ex", "exs"]),
    ("Erlang", &["erl"]),
    ("Fish", &["fish"]),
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
    ("R", &["r"]),
    ("Ruby", &["rb"]),
    ("SQL", &["sql"]),
    ("Scala", &["scala"]),
    ("Svelte", &["svelte"]),
    ("Swift", &["swift"]),
    ("TLA+", &["tla"]),
    ("TypeScript", &["cts", "mts", "ts", "tsx"]),
    ("Vue", &["vue"]),
    ("Zig", &["zig"]),
    ("Zsh", &["zsh"]),
];

pub fn name(language: Language) -> &'static str {
    match language {
        Language::Rust => "Rust",
        Language::Shell => "Shell",
    }
}

/// The language of a file by its ending alone. Rust's and Shell's tools take only small letters.
pub fn of_extension(extension: &str) -> Option<&'static str> {
    let file = File {
        path: format!(".{extension}"),
        program: None,
    };
    let judged = JUDGED.into_iter().find(|language| language.holds(&file));
    let small = extension.to_lowercase();
    let other = || EXTENSIONS.iter().find(|(_, all)| all.contains(&&*small));
    judged
        .map(name)
        .or_else(|| other().map(|(language, _)| *language))
}

/// The tracked files under a root, with what says which language each is in. A submodule is a
/// folder, whose files Git does not track here.
pub fn read(root: &Path, names: &[String]) -> Vec<File> {
    names
        .iter()
        .filter(|name| !root.join(name).is_dir())
        .map(|name| File {
            path: name.clone(),
            program: program(&root.join(name)).map(|program| unnumbered(&program).into()),
        })
        .collect()
}

pub fn only(language: Language, files: &[File]) -> Vec<String> {
    let files = files.iter().filter(|file| language.holds(file));
    files.map(|file| file.path.clone()).collect()
}

/// The non-blank lines of the tracked code, for each language.
pub fn lines(root: &Path, tracked: &[File]) -> BTreeMap<String, u64> {
    let mut lines = BTreeMap::new();
    for file in tracked {
        let path = root.join(&file.path);
        // A link may lead out of the project.
        if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
            continue;
        }
        let Some(language) = language(file, || program(&path)) else {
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

/// Whether each tracked file is code, in whatever language. A link whose name says that it is code
/// counts, since the code may stand outside the project.
pub fn code(root: &Path, tracked: &[File]) -> Vec<bool> {
    tracked
        .iter()
        .map(|file| language(file, || program(&root.join(&file.path))).is_some())
        .collect()
}

/// Whether a file is code, by its name and the bytes Git holds for it. One that only its capitals
/// keep from a tool is code too.
pub fn is_code(name: &str, content: &[u8]) -> bool {
    let program = named_program(&content[..content.len().min(FIRST_LINE)]);
    let file = File {
        path: name.to_lowercase(),
        program: program.as_deref().map(|program| unnumbered(program).into()),
    };
    language(&file, || program).is_some()
}

/// `program` gives the whole name of the one that the file's first line names.
fn language(file: &File, program: impl FnOnce() -> Option<String>) -> Option<String> {
    let judged = JUDGED.into_iter().find(|language| language.holds(file));
    let extension = Path::new(&file.path).extension().and_then(|e| e.to_str());
    if let Some(language) = judged.map(name).or_else(|| of_extension(extension?)) {
        return Some(language.into());
    }
    let language = match file.program.as_deref()? {
        "fish" => "Fish",
        "node" => "JavaScript",
        "perl" => "Perl",
        "pwsh" => "PowerShell",
        "python" => "Python",
        "ruby" => "Ruby",
        "zsh" => "Zsh",
        // An interpreter dod does not know keeps its whole name.
        _ => return Some(format!("{} script", program()?)),
    };
    Some(language.into())
}

fn unnumbered(program: &str) -> &str {
    program.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.')
}

/// How much of a file is read for its first line.
const FIRST_LINE: usize = 256;

/// The program that a script's first line names.
fn program(path: &Path) -> Option<String> {
    // A link's own file is read under its own name, or lies out of the project.
    if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
        return None;
    }
    let mut start = Vec::new();
    let file = std::fs::File::open(path).ok()?;
    file.take(FIRST_LINE as u64).read_to_end(&mut start).ok()?;
    named_program(&start)
}

fn named_program(start: &[u8]) -> Option<String> {
    let line = start.split(|byte| *byte == b'\n').next()?;
    let line = String::from_utf8_lossy(line);
    let mut words = line.strip_prefix("#!")?.split_whitespace();
    let program = words.next().filter(|word| word.starts_with('/'))?;
    let name = program.rsplit('/').next()?;
    let name = match name {
        // `env -S` may hold the program in the same word.
        "env" => words
            .map(|word| word.strip_prefix("-S").unwrap_or(word))
            .find(|word| !word.is_empty() && !word.starts_with('-') && !word.contains('='))?,
        // One program that is many, by the word after it.
        "busybox" => words.next().unwrap_or(name),
        _ => name,
    };
    Some(name.rsplit('/').next()?.into())
}
