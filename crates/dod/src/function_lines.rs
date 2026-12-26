//! The lint rule's limit on the length of a Shell function, which shellcheck does not count. dod
//! reads shfmt's syntax tree, and no setting of the project moves the limit.

use std::collections::HashSet;
use std::fs::File;

use dod_core::{Finding, Language, Pin};
use serde::Deserialize;
use serde_json::Value;

use crate::check::{Code, Outcome, Rule};
use crate::lint::{self, Beside, Found, Linted, Words};
use crate::report::Listed;
use crate::settings::FUNCTION_LINES;
use crate::shell::{Batch, Shell, named};
use crate::shell_settings::Tool;
use crate::toolchain::text;
use crate::{pins, shfmt};

pub const RULE: Rule<Shell> = Rule {
    name: lint::RULE,
    language: Language::Shell,
    tool: "shfmt",
    pinned: &pins::SHFMT,
    version: shfmt::version,
    looser: |_| Vec::new(),
    judge,
};

const CHECK: &str = "function length";

struct Function {
    /// The line it is declared in, counted from 1.
    at: usize,
    lines: usize,
}

fn judge(shell: &Code<Shell>, pin: Pin) -> Outcome {
    let main = match &shell.sides.main {
        Ok(main) => main,
        Err(why) => return shell.no_main(pin, why),
    };
    let (mut on_main, _) = measure(&shell.tools, &shell.on_main(main));
    lint::rename(&mut on_main.found, &main.renames);
    let (own, measured) = measure(&shell.tools, &shell.own());
    let words = Words {
        tool: "shfmt",
        passed: format!("Shell functions measured: {measured}"),
        unread: "a script is missing or does not parse, so its functions have no known length",
        main_unread: Listed {
            saw: "shfmt cannot read every script of main, so a long function main has there reads \
                  as new"
                .into(),
            write: "mend that script on main in a change of its own, if such a function refuses \
                    this one"
                .into(),
        },
    };
    let beside = Beside {
        files: shell.files.clone(),
        own,
        mains: None,
        main: on_main,
    };
    lint::judge(shell, pin, beside, words)
}

/// The functions that are too long, and how many there are in all.
fn measure(shell: &Shell, batch: &Batch) -> (Linted, usize) {
    let mut linted = Linted {
        found: Vec::new(),
        is_complete: true,
        log: String::new(),
    };
    let mut measured = 0;
    for name in batch.files.keys() {
        let source = std::fs::read(batch.root.join(name)).unwrap_or_default();
        let functions = match functions(shell, batch, name, &source) {
            Ok(functions) => functions,
            Err(why) => {
                linted.is_complete = false;
                linted.log.push_str(&format!("{name}: {}\n", why.trim()));
                continue;
            }
        };
        measured += functions.len();
        for Function { at, lines } in functions {
            if lines <= FUNCTION_LINES as usize {
                continue;
            }
            let line = source.split(|byte| *byte == b'\n').nth(at - 1);
            let line = String::from_utf8_lossy(line.unwrap_or_default().trim_ascii());
            let code = format!("{at} | {line}");
            linted.found.push(Found {
                shown: format!(
                    "{name}:{at}: {CHECK}: {lines} lines, over the standard's {FUNCTION_LINES}\n    \
                     {line}\n"
                ),
                finding: Finding {
                    check: CHECK.into(),
                    file: name.clone(),
                    line: line.into(),
                },
                is_named: true,
                at,
                column: None,
                words: format!("{lines} lines, and the limit is {FUNCTION_LINES}"),
                code,
            });
        }
    }
    (linted, measured)
}

fn functions(
    shell: &Shell,
    batch: &Batch,
    name: &str,
    source: &[u8],
) -> Result<Vec<Function>, String> {
    let script = File::open(batch.root.join(name)).map_err(|why| why.to_string())?;
    // It writes the tree of what it reads from its input alone. An option that names the dialect
    // keeps `.editorconfig` from naming another.
    let out = shell
        .command(Tool::Shfmt, batch.root)?
        .args(["--to-json", "-ln=auto", "--filename", &named(name)])
        .stdin(script)
        .output()
        .map_err(|why| format!("shfmt did not start: {why}"))?;
    if !out.status.success() {
        return Err(text(&out));
    }
    // A chain of a hundred commands nests the tree that deep, and reading it takes stack.
    const STACK: usize = 256 << 20;
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(STACK)
            .spawn_scoped(scope, || {
                let mut json = serde_json::Deserializer::from_slice(&out.stdout);
                json.disable_recursion_limit();
                let tree = Value::deserialize(&mut json).map_err(|why| why.to_string())?;
                let mut comments = HashSet::new();
                note_comments(&tree, &mut comments);
                let mut functions = Vec::new();
                find(&tree, source, &comments, &mut functions)
                    .ok_or("shfmt's syntax tree is not one that dod can read")?;
                Ok(functions)
            })
            .map_err(|why| why.to_string())?
            .join()
            .unwrap_or_else(|_| Err("the syntax tree could not be read".into()))
    })
}

fn offset(position: &Value) -> Option<usize> {
    position.get("Offset")?.as_u64()?.try_into().ok()
}

/// Where each comment starts. A `#` in a here-document is text, which only the tree can tell.
fn note_comments(node: &Value, comments: &mut HashSet<usize>) {
    match node {
        Value::Object(fields) => {
            comments.extend(fields.get("Hash").and_then(offset));
            fields.values().for_each(|f| note_comments(f, comments));
        }
        Value::Array(nodes) => nodes.iter().for_each(|n| note_comments(n, comments)),
        _ => {}
    }
}

/// `None` where the tree does not say what dod asks of it.
fn find(
    node: &Value,
    source: &[u8],
    comments: &HashSet<usize>,
    functions: &mut Vec<Function>,
) -> Option<()> {
    let fields = match node {
        Value::Object(fields) => fields,
        Value::Array(nodes) => {
            return nodes
                .iter()
                .try_for_each(|node| find(node, source, comments, functions));
        }
        _ => return Some(()),
    };
    // A test of bats is a function too.
    if let Some("FuncDecl" | "TestDecl") = fields.get("Type").and_then(Value::as_str) {
        let body = fields.get("Body")?.get("Cmd")?;
        let (start, end) = (offset(body.get("Pos")?)?, offset(body.get("End")?)?);
        // The brackets are no part of what they hold.
        let bracket = match body.get("Type")?.as_str()? {
            "Block" | "Subshell" => 1,
            _ => 0,
        };
        let held = source.get(start + bracket..end.checked_sub(bracket)?)?;
        functions.push(Function {
            at: fields.get("Pos")?.get("Line")?.as_u64()?.try_into().ok()?,
            lines: count(held, start + bracket, comments),
        });
    }
    fields
        .values()
        .try_for_each(|field| find(field, source, comments, functions))
}

/// The lines of a function's body, without blank ones and those of a comment alone, as clippy
/// counts them. `from` is where the body stands in the script.
fn count(body: &[u8], from: usize, comments: &HashSet<usize>) -> usize {
    let mut start = from;
    let mut lines = 0;
    for line in body.split(|byte| *byte == b'\n') {
        let text = line.trim_ascii_start();
        let first = start + line.len() - text.len();
        if !text.is_empty() && !comments.contains(&first) {
            lines += 1;
        }
        start += line.len() + 1;
    }
    lines
}
