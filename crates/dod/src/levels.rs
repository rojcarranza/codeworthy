//! Which lints the linter has on by itself, read from its own list. That list is the standard's:
//! a lint it leaves off is no looser when a project turns it off too.

use std::collections::HashMap;

#[derive(Default)]
pub struct Levels {
    /// Each lint, and whether it is on.
    lints: HashMap<String, bool>,
    groups: HashMap<String, Vec<String>>,
}

impl Levels {
    /// Reads what `clippy-driver -W help` prints: a table of `<lint> <level> <meaning>` and one of
    /// `<group> <lint>, <lint>`.
    pub fn read(help: &str) -> Self {
        let mut levels = Self::default();
        for line in help.lines() {
            let mut words = line.split_whitespace();
            let (Some(name), Some(second)) = (words.next(), words.next()) else {
                continue;
            };
            match second {
                "allow" => levels.lints.insert(name.into(), false),
                "warn" | "deny" | "forbid" => levels.lints.insert(name.into(), true),
                _ if second.ends_with(',') || words.next().is_none() => {
                    let members = line.trim_start()[name.len()..].split(',');
                    let members = members.map(|lint| lint.trim().to_string()).collect();
                    levels.groups.insert(name.into(), members);
                    None
                }
                _ => None,
            };
        }
        levels
    }

    /// Whether allowing a lint or a group turns off anything that is on by itself. A name the list
    /// does not hold may do so.
    pub fn loosens(&self, name: &str) -> bool {
        let name = name.replace('_', "-");
        let on = |lint: &String| self.lints.get(lint).copied().unwrap_or(true);
        match self.groups.get(&name) {
            Some(members) => members.iter().any(on),
            None => on(&name),
        }
    }
}
