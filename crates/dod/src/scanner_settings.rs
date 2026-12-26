//! The settings betterleaks runs under: `.betterleaks.toml` at the root, of the change and of
//! main. betterleaks reads neither by itself, so a file of another name counts for nothing.

use std::path::{Path, PathBuf};

use toml::{Table, Value};

use crate::betterleaks::Scanner;
use crate::contents::{Contents, File, Main, Reader};
use crate::report::{Fix, Listed};
use crate::scan_folders::write;
use crate::toml_text::table;

const FILE: &str = ".betterleaks.toml";

/// What betterleaks is told to scan by.
pub enum Config {
    Builtin,
    /// The settings in full, with all that they extend.
    File(PathBuf),
}

pub struct Settings {
    pub own: Config,
    /// Main's, where they say something else.
    pub mains: Option<Config>,
    pub listed: Vec<Listed>,
}

impl Settings {
    /// Or why the change's cannot be read, and what betterleaks says of them.
    pub fn read(
        folder: &Path,
        scanner: &Scanner,
        reader: &mut Reader,
        contents: &Contents,
        main: &Main,
    ) -> Result<Self, (Fix, String)> {
        let unread = |log: String| {
            let fix = Fix {
                saw: format!("betterleaks {} cannot read {FILE}", scanner.version),
                cause: "without its settings the scanner does not run".into(),
                write: format!("mend what `betterleaks config check {FILE}` names"),
            };
            (fix, log)
        };
        let change = unpack(&folder.join("change"), &contents.change, reader).map_err(unread)?;
        let on_main = unpack(&folder.join("main"), &main.files, reader).map_err(unread)?;
        if change.is_none() && on_main.is_none() {
            return Ok(Self {
                own: Config::Builtin,
                mains: None,
                listed: Vec::new(),
            });
        }
        // betterleaks takes a second to write settings out, so all three are asked for at once.
        let (builtin, own, mains) = std::thread::scope(|scope| {
            let full = |root: Option<PathBuf>| {
                scope.spawn(move || root.map(|root| scanner.settings(&root, Some(FILE))))
            };
            let (own, mains) = (full(change), full(on_main));
            let ended = "asking betterleaks for its settings does not panic";
            (
                scanner.settings(folder, None),
                own.join().expect(ended).transpose(),
                mains.join().expect(ended).transpose(),
            )
        });
        let builtin = builtin.map_err(unread)?;
        // What betterleaks says quotes a line of the file, which may hold a secret.
        let own = own.map_err(|_| unread(String::new()))?;
        let mut listed = match &own {
            Some(own) => looser(own, &builtin).map_err(unread)?,
            None => Vec::new(),
        };
        let mains = mains.unwrap_or_else(|_| {
            listed.push(Listed {
                saw: format!("betterleaks cannot read main's {FILE}, so its own settings count"),
                write: "nothing, once this change is on main".into(),
            });
            None
        });
        let is_same = own.as_ref().unwrap_or(&builtin) == mains.as_ref().unwrap_or(&builtin);
        let config = |name: &str, settings: Option<String>| {
            let Some(settings) = settings else {
                return Ok(Config::Builtin);
            };
            let path = folder.join(name);
            std::fs::write(&path, settings).map_err(|why| unread(why.to_string()))?;
            Ok(Config::File(path))
        };
        Ok(Self {
            own: config("change.toml", own)?,
            mains: (!is_same).then(|| config("main.toml", mains)).transpose()?,
            listed,
        })
    }
}

/// Writes a side that has settings into `root`, since they may extend another of its files.
fn unpack(root: &Path, files: &[File], reader: &mut Reader) -> Result<Option<PathBuf>, String> {
    if !files.iter().any(|file| file.name == FILE) {
        return Ok(None);
    }
    for file in files {
        write(root, &file.name, &reader.read(file)?)?;
    }
    Ok(Some(root.into()))
}

/// What takes findings away that betterleaks' own settings give. Which way a changed rule or
/// filter goes cannot be told, so each is listed.
fn looser(own: &str, builtin: &str) -> Result<Vec<Listed>, String> {
    let (own, builtin) = (table(own)?, table(builtin)?);
    let (own_rules, rules) = (rules(&own), rules(&builtin));
    let own_rule = |id: &str| own_rules.iter().find(|(own, _)| *own == id);
    let mut off = Vec::new();
    let mut changed = Vec::new();
    for (id, rule) in &rules {
        match own_rule(id) {
            None => off.push(*id),
            Some((_, own)) if !finds_as(own, rule) => changed.push(*id),
            Some(_) => {}
        }
    }
    let mut listed = Vec::new();
    let mut list = |saw: String| {
        listed.push(Listed {
            saw: format!("{FILE} {saw}"),
            write: format!("take that out of {FILE}, so that betterleaks' own counts"),
        });
    };
    if !off.is_empty() {
        list(format!("turns rules of betterleaks off: {}", some(&off)));
    }
    if !changed.is_empty() {
        list(format!("changes rules of betterleaks: {}", some(&changed)));
    }
    let not_the_same = |key: &&String| {
        let is_about = ["title", "description", "minVersion", "rules"].contains(&key.as_str());
        !is_about && own.get(*key) != builtin.get(*key)
    };
    for key in own.keys().filter(not_the_same) {
        list(format!("sets its own `{key}`"));
    }
    Ok(listed)
}

fn rules(settings: &Table) -> Vec<(&str, &Table)> {
    let rules = settings.get("rules").and_then(Value::as_array);
    let rules = rules.into_iter().flatten().filter_map(Value::as_table);
    rules
        .filter_map(|rule| Some((rule.get("id")?.as_str()?, rule)))
        .collect()
}

/// dod never asks an issuer whether a secret works, so how a rule would do that is no matter.
fn finds_as(own: &Table, rule: &Table) -> bool {
    const NO_MATTER: [&str; 5] = ["description", "validate", "analyze", "revoke", "tags"];
    let keys = own.keys().chain(rule.keys());
    let mut keys = keys.filter(|key| !NO_MATTER.contains(&key.as_str()));
    keys.all(|key| own.get(key) == rule.get(key))
}

/// A few of the names, and how many more there are.
fn some(names: &[&str]) -> String {
    const FEW: usize = 10;
    let first = names[..names.len().min(FEW)].join(", ");
    match names.len().saturating_sub(FEW) {
        0 => first,
        more => format!("{first} and {more} more"),
    }
}
