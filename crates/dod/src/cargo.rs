//! Runs `cargo check` and clippy on a copy of the project, and reads what they print as JSON.

use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::process::Output;

use dod_core::{Finding, ToolRun};
use serde::Deserialize;

use crate::sides::Tree;
use crate::toolchain::{Toolchain, text};

/// One finding and where it stands in its own side's files.
pub struct Found {
    pub finding: Finding,
    pub at: usize,
    pub shown: String,
}

impl AsRef<Finding> for Found {
    fn as_ref(&self) -> &Finding {
        &self.finding
    }
}

impl Found {
    pub fn place(&self) -> String {
        let Finding { check, file, .. } = &self.finding;
        if file.is_empty() {
            return check.clone();
        }
        format!("{check} at {file}:{}", self.at)
    }
}

pub struct Ran {
    /// `Findings` for a failed build. Lints are in `found`, and fail no build.
    pub run: ToolRun,
    pub found: Vec<Found>,
    /// The compiler's own errors.
    pub errors: Vec<Found>,
    /// The tracked Rust files that a build read.
    pub read: BTreeSet<String>,
    pub log: String,
}

#[derive(Clone, Copy)]
pub enum Tool<'a> {
    Check,
    /// With the flags that turn on more lints.
    Clippy(&'a [String]),
}

#[derive(Deserialize)]
struct Metadata {
    workspace_root: PathBuf,
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    manifest_path: PathBuf,
}

/// One line of cargo's output, which is of one of several kinds.
#[derive(Deserialize)]
struct Line {
    message: Option<Message>,
    target: Option<Target>,
    #[serde(default)]
    filenames: Vec<PathBuf>,
    /// What a build script sets for the compiler.
    #[serde(default)]
    env: Vec<(String, String)>,
    /// On the last line alone.
    success: Option<bool>,
}

#[derive(Deserialize)]
struct Target {
    src_path: PathBuf,
}

#[derive(Deserialize)]
struct Message {
    message: String,
    level: String,
    code: Option<Code>,
    spans: Vec<Span>,
    rendered: Option<String>,
}

#[derive(Deserialize)]
struct Code {
    code: String,
}

#[derive(Clone, Deserialize)]
struct Span {
    file_name: String,
    byte_start: usize,
    byte_end: usize,
    line_start: usize,
    is_primary: bool,
    text: Vec<Text>,
    expansion: Option<Box<Expansion>>,
}

#[derive(Clone, Deserialize)]
struct Text {
    text: String,
}

#[derive(Clone, Deserialize)]
struct Expansion {
    span: Span,
}

/// Runs the tool on every workspace of a copy, and never stops at the first that fails.
pub fn run(toolchain: &Toolchain, tree: &Tree, tool: Tool) -> Ran {
    let mut ran = Ran {
        run: ToolRun::Clean,
        found: Vec::new(),
        errors: Vec::new(),
        read: BTreeSet::new(),
        log: String::new(),
    };
    let (workspaces, failed) = workspaces(toolchain, tree);
    if !failed.is_empty() || workspaces.is_empty() {
        ran.run = ToolRun::Unavailable;
        ran.log = failed;
        if workspaces.is_empty() && ran.log.is_empty() {
            ran.log = "no tracked Cargo.toml builds the Rust files".into();
        }
    }
    let mut seen = HashSet::new();
    for (number, workspace) in workspaces.into_iter().enumerate() {
        // Two workspaces may each hold a package of one name, which cargo would take for one.
        let target = tree.target().join(number.to_string());
        match start(toolchain, &workspace, &target, tool) {
            Ok(out) => {
                read(&out, tree, &workspace, &mut ran, &mut seen);
                if let Tool::Clippy(_) = tool {
                    misled(&out, &mut ran);
                }
            }
            Err(why) => {
                ran.run = ToolRun::Unavailable;
                ran.log.push_str(&format!("cargo did not start: {why}\n"));
            }
        }
    }
    // Cargo builds packages beside each other, and reports them as they finish.
    let place = |found: &Found| {
        let Finding { check, file, .. } = &found.finding;
        (file.clone(), found.at, check.clone())
    };
    ran.found.sort_by_cached_key(place);
    ran.errors.sort_by_cached_key(place);
    ran
}

/// The folder of each workspace, so that a manifest outside the first one is built too. What could
/// not be read is in the text beside them.
fn workspaces(toolchain: &Toolchain, tree: &Tree) -> (BTreeSet<PathBuf>, String) {
    let mut manifests: Vec<PathBuf> = tree
        .tracked
        .iter()
        .filter(|name| {
            Path::new(name)
                .file_name()
                .is_some_and(|f| f == "Cargo.toml")
        })
        .map(|name| tree.root.join(name))
        .collect();
    manifests.sort_by_key(|path| path.components().count());
    let mut covered = BTreeSet::new();
    let mut roots = BTreeSet::new();
    let mut failed = String::new();
    for manifest in manifests {
        if covered.contains(&manifest) {
            continue;
        }
        let folder = manifest.parent().unwrap_or(&tree.root);
        let out = toolchain
            .cargo(folder, "cargo")
            .args(["metadata", "--no-deps", "--format-version", "1"])
            .output();
        let read = match &out {
            Ok(out) if out.status.success() => {
                serde_json::from_slice::<Metadata>(&out.stdout).map_err(|why| why.to_string())
            }
            Ok(out) => Err(text(out)),
            Err(why) => Err(format!("cargo did not start: {why}\n")),
        };
        match read {
            Ok(read) => {
                covered.insert(read.workspace_root.join("Cargo.toml"));
                covered.extend(read.packages.into_iter().map(|p| p.manifest_path));
                roots.insert(read.workspace_root);
            }
            Err(why) => failed.push_str(&why),
        }
    }
    (roots, failed)
}

fn start(
    toolchain: &Toolchain,
    workspace: &Path,
    target: &Path,
    tool: Tool,
) -> std::io::Result<Output> {
    let mut command = match tool {
        Tool::Check => {
            let mut command = toolchain.cargo(workspace, "cargo");
            command.arg("check");
            command
        }
        // `cargo clippy` would run an alias of that name from the project's configuration.
        Tool::Clippy(_) => {
            let mut command = toolchain.cargo(workspace, "cargo-clippy");
            command.arg("clippy");
            command
        }
    };
    command
        .env("CARGO_TARGET_DIR", target)
        // The project may name a folder of its own for what is not the end result.
        .env("CARGO_BUILD_BUILD_DIR", target)
        .args(["--workspace", "--all-targets", "--message-format=json"]);
    if workspace.join("Cargo.lock").is_file() {
        command.arg("--locked");
    }
    if let Tool::Clippy(strict) = tool {
        // A lint that is denied would stop the packages that need the one it stands in. The last
        // flag wins, so a `[lints]` table that allows `warnings` does not turn everything off,
        // and none turns off the count of a function's lines.
        command
            .args(["--", "--cap-lints", "warn", "-W", "warnings"])
            .args(strict)
            .args(["-W", "clippy::too_many_lines"]);
    }
    command.output()
}

/// Reads one workspace's output. `seen` holds the findings so far, since a file is built once for
/// the library and once for its tests.
fn read(
    out: &Output,
    tree: &Tree,
    workspace: &Path,
    ran: &mut Ran,
    seen: &mut HashSet<(String, String, (usize, usize))>,
) {
    let mut built = None;
    let mut failed = String::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let Ok(line) = serde_json::from_str::<Line>(line) else {
            continue;
        };
        built = line.success.or(built);
        if let (Some(source), false) = (&line.target, line.filenames.is_empty()) {
            let mut files = sources(&line.filenames);
            files.push(source.src_path.clone());
            for file in files {
                if let Ok(name) = workspace.join(file).strip_prefix(&tree.root) {
                    ran.read.insert(name.to_string_lossy().into_owned());
                }
            }
        }
        let Some(message) = line.message else {
            continue;
        };
        let is_error = message.level.starts_with("error");
        let span = message.spans.iter().find(|span| span.is_primary);
        // A line that only counts the ones before it has neither.
        if !is_error && message.level != "warning" || message.code.is_none() && span.is_none() {
            continue;
        }
        let span = span.map(|span| outermost(span, workspace, tree));
        let check = message.code.map_or(message.message, |code| code.code);
        let file = span.as_ref().map_or(String::new(), |span| {
            named(&span.file_name, workspace, tree)
        });
        let bytes = span.as_ref().map_or((0, 0), |s| (s.byte_start, s.byte_end));
        if !seen.insert((check.clone(), file.clone(), bytes)) {
            continue;
        }
        let text = span.as_ref().and_then(|span| span.text.first());
        let found = Found {
            finding: Finding {
                check,
                file,
                line: text.map_or("", |text| text.text.trim()).into(),
            },
            at: span.as_ref().map_or(0, |span| span.line_start),
            shown: message.rendered.unwrap_or_default(),
        };
        if is_error {
            failed.push_str(&found.shown);
            ran.errors.push(found);
        } else {
            ran.found.push(found);
        }
    }
    if out.status.success() {
        return;
    }
    if built.is_some() && ran.run == ToolRun::Clean {
        ran.run = ToolRun::Findings;
    } else if built.is_none() {
        // Cargo stopped before it built anything, so nothing says that the code is at fault.
        ran.run = ToolRun::Unavailable;
    }
    ran.log.push_str(&if failed.is_empty() {
        String::from_utf8_lossy(&out.stderr).into_owned()
    } else {
        failed
    });
}

/// Clippy takes its flags from variables of its own, which a build script can set for its package
/// after dod did.
fn misled(out: &Output, ran: &mut Ran) {
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let env = serde_json::from_str::<Line>(line).map_or(Vec::new(), |line| line.env);
        for (name, _) in env.iter().filter(|(name, _)| name.starts_with("CLIPPY_")) {
            ran.run = ToolRun::Unavailable;
            ran.log
                .push_str(&format!("a build script sets {name}, which clippy reads\n"));
        }
    }
}

/// The files a build read, from the dependency file beside what it wrote. Cargo keeps them in one
/// folder for each package and build, or in one `deps` folder for all, by a hash in the name.
fn sources(written: &[PathBuf]) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for path in written {
        let (Some(folder), Some(stem)) = (path.parent(), path.file_stem()) else {
            continue;
        };
        let stem = stem.to_string_lossy();
        let hash = stem.rsplit('-').next().unwrap_or(&stem);
        let shared = folder.file_name().is_some_and(|name| name == "deps");
        for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            let path = entry.path();
            let name = path.file_stem().unwrap_or_default().to_string_lossy();
            let ours = path.extension().is_some_and(|e| e == "d")
                && (!shared || name.ends_with(&format!("-{hash}")));
            if !ours {
                continue;
            }
            // Each file read has a line of its own that ends with a colon.
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            files.extend(
                text.lines()
                    .filter_map(|line| line.strip_suffix(':'))
                    .map(|file| PathBuf::from(file.replace("\\ ", " "))),
            );
        }
    }
    files
}

/// Where a finding inside a macro's own text was written in the project.
fn outermost(span: &Span, workspace: &Path, tree: &Tree) -> Span {
    let mut span = span.clone();
    while !workspace.join(&span.file_name).starts_with(&tree.root)
        || !workspace.join(&span.file_name).is_file()
    {
        match span.expansion {
            Some(outer) => span = outer.span,
            None => break,
        }
    }
    span
}

/// A file's name from the root. One that a build script wrote stands in a folder whose name holds
/// a hash, which differs between the two sides.
fn named(file: &str, workspace: &Path, tree: &Tree) -> String {
    let path = workspace.join(file);
    if let Ok(written) = path.strip_prefix(tree.target()) {
        let written = written.to_string_lossy();
        let name = written.split_once("/out/").map_or(&*written, |(_, n)| n);
        return format!("generated {name}");
    }
    match path.strip_prefix(&tree.root) {
        Ok(name) => name.to_string_lossy().into_owned(),
        Err(_) => file.into(),
    }
}
