//! Splits a command into its words as a shell does. dod starts no shell for it, so whatever only a
//! shell can do is refused: one could end with `|| true`.

use std::path::{Component, Path, PathBuf};

pub fn words(command: &str) -> Result<Vec<String>, String> {
    const SHELL: &str = "|&;<>()$`\\#~\n";
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut letters = command.chars();
    while let Some(letter) = letters.next() {
        match letter {
            '\'' | '"' => {
                let word = word.get_or_insert_default();
                loop {
                    match letters.next() {
                        None => return Err(format!("it has a {letter} with no end")),
                        Some(end) if end == letter => break,
                        // A shell reads these between double quotes too.
                        Some(inside @ ('$' | '`' | '\\')) if letter == '"' => {
                            return Err(format!("it holds {inside}, which needs a shell"));
                        }
                        Some(inside) => word.push(inside),
                    }
                }
            }
            letter if SHELL.contains(letter) => {
                return Err(format!("it holds {letter}, which needs a shell"));
            }
            letter if letter.is_whitespace() => words.extend(word.take()),
            letter => word.get_or_insert_default().push(letter),
        }
    }
    words.extend(word);
    Ok(words)
}

/// Whether a path names something outside the folder it starts from.
pub fn leads_out(path: &Path) -> bool {
    path.is_absolute() || path.components().any(|part| part == Component::ParentDir)
}

/// A file or folder of tests that a command names.
pub fn tests_at(word: &str) -> Result<String, String> {
    if let Some(letter) = word.chars().find(|letter| "*?[{".contains(*letter)) {
        return Err(format!(
            "{word} holds {letter}, which needs a shell. Name the folder"
        ));
    }
    if leads_out(Path::new(word)) {
        return Err(format!("{word} leads out of the project"));
    }
    Ok(plain(Path::new(word)))
}

/// A path written the one way, whatever `./` or `/` stands at its ends, so that one test has one
/// name.
pub fn plain(path: &Path) -> String {
    let parts = path.components().filter(|part| *part != Component::CurDir);
    match parts.collect::<PathBuf>().to_string_lossy() {
        path if path.is_empty() => ".".into(),
        path => path.into_owned(),
    }
}
