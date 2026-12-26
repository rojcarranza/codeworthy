//! Folders of plain files for a tool that reads a disk: each content the change wrote, under the
//! name the project gives it. Two contents of one file cannot share a folder, so each further one
//! goes in the next folder.

use std::collections::{HashMap, HashSet};
use std::io::{ErrorKind, Write};
use std::path::{Component, Path, PathBuf};

use crate::contents::File;

pub struct ScanFolders {
    root: PathBuf,
    folders: Vec<ScanFolder>,
    held: HashSet<File>,
}

pub struct ScanFolder {
    pub path: PathBuf,
    /// Each file and folder by its name in small letters, since macOS takes `A` for `a`. The
    /// value is the name as written, and whether it is a folder.
    taken: HashMap<String, (String, bool)>,
    files: HashMap<String, File>,
}

impl ScanFolders {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            folders: Vec::new(),
            held: HashSet::new(),
        }
    }

    pub fn holds(&self, file: &File) -> bool {
        self.held.contains(file)
    }

    pub fn add(&mut self, file: &File, content: &[u8]) -> Result<(), String> {
        if !self.held.insert(file.clone()) {
            return Ok(());
        }
        for next in 0.. {
            if next == self.folders.len() {
                self.folders.push(ScanFolder {
                    path: self.root.join(next.to_string()),
                    taken: HashMap::new(),
                    files: HashMap::new(),
                });
            }
            if self.folders[next].take(file, content)? {
                break;
            }
        }
        Ok(())
    }

    pub fn iter(&self) -> impl Iterator<Item = &ScanFolder> {
        self.folders.iter()
    }
}

impl ScanFolder {
    /// Writes the file, or gives false when its name is taken here.
    fn take(&mut self, file: &File, content: &[u8]) -> Result<bool, String> {
        let name = &file.name;
        let folders = name.match_indices('/').map(|(end, _)| (&name[..end], true));
        let parts: Vec<(&str, bool)> = folders.chain([(name.as_str(), false)]).collect();
        let is_free = |(part, is_folder): &(&str, bool)| match self.taken.get(&part.to_lowercase())
        {
            None => true,
            Some((taken, was_folder)) => *is_folder && *was_folder && taken == part,
        };
        if !parts.iter().all(is_free) || !write(&self.path, name, content)? {
            return Ok(false);
        }
        for (part, is_folder) in parts {
            let taken = (part.to_string(), is_folder);
            self.taken.insert(part.to_lowercase(), taken);
        }
        self.files.insert(name.clone(), file.clone());
        Ok(true)
    }

    pub fn file(&self, name: &str) -> Option<&File> {
        self.files.get(name)
    }

    /// The files and folders at its top, in the order of their names.
    pub fn tops(&self) -> Vec<&str> {
        let tops = self.taken.values().map(|(name, _)| name.as_str());
        let mut tops: Vec<&str> = tops.filter(|name| !name.contains('/')).collect();
        tops.sort_unstable();
        tops
    }
}

/// Writes a plain file under `folder`, or gives false when the disk has one of that name. A link
/// is written as the text it holds, so nothing leads out.
pub fn write(folder: &Path, name: &str, content: &[u8]) -> Result<bool, String> {
    // Git itself makes no such name, but a commit written by another program may hold one.
    let mut parts = Path::new(name).components();
    if !parts.all(|part| matches!(part, Component::Normal(_))) {
        return Err(format!("{name} leads out of the project"));
    }
    let failed = |why: std::io::Error| format!("{name} cannot be copied: {why}");
    let path = folder.join(name);
    std::fs::create_dir_all(path.parent().unwrap_or(folder)).map_err(failed)?;
    match std::fs::File::create_new(&path) {
        Ok(mut file) => file.write_all(content).map_err(failed)?,
        Err(why) if why.kind() == ErrorKind::AlreadyExists => return Ok(false),
        Err(why) => return Err(failed(why)),
    }
    Ok(true)
}
