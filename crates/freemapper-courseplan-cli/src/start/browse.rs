// SPDX-License-Identifier: AGPL-3.0-or-later

//! The folder browser of the start page: sub-folders, maps and projects of one folder. The page only ever
//! gets names and kinds; it cannot read a file through this.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// The most entries one folder gives; a folder with more is cut, the page says so.
const MAX_ENTRIES: usize = 2000;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum Kind {
    Folder,
    Project,
    Map,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Folder => "folder",
            Kind::Project => "project",
            Kind::Map => "map",
        }
    }
}

/// What a file name stands for: a project, a map, or nothing the browser shows.
pub fn kind_of_file(name: &str) -> Option<Kind> {
    let lower = name.to_lowercase();
    if lower.ends_with(".courseplan.toml") {
        Some(Kind::Project)
    } else if lower.ends_with(".omap") || lower.ends_with(".xmap") {
        Some(Kind::Map)
    } else {
        None
    }
}

/// The value of `dir` in a raw query string (`dir=%2Ftmp%2Fa%20b`), percent-decoded; `None` without it or when
/// the bytes are no UTF-8.
pub fn dir_param(query: &str) -> Option<String> {
    let value = query
        .split('&')
        .find_map(|pair| pair.strip_prefix("dir="))?;
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = value.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// The folder the browser starts in: the documents folder, else the home folder, else the working folder.
pub fn default_dir() -> PathBuf {
    dirs::document_dir()
        .or_else(dirs::home_dir)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("/"))
}

/// The listing of `dir` as the page's JSON: `dir`, `parent` (or null at the top), `entries` (folders first,
/// then projects, then maps, each by name) and `cut` when the folder had more than the page takes.
/// Hidden entries (a name that starts with a dot) are left out; a link is shown as what its name says.
pub fn list(dir: &Path) -> std::io::Result<Value> {
    let dir = std::fs::canonicalize(dir)?;
    let mut entries: Vec<(Kind, String)> = Vec::new();
    for entry in std::fs::read_dir(&dir)? {
        let Ok(entry) = entry else { continue };
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let kind = if path.is_dir() {
            Kind::Folder
        } else if path.is_file() {
            match kind_of_file(&name) {
                Some(kind) => kind,
                None => continue,
            }
        } else {
            continue;
        };
        entries.push((kind, name));
    }
    entries.sort_by_key(|(kind, name)| (*kind, name.to_lowercase()));
    let cut = entries.len() > MAX_ENTRIES;
    entries.truncate(MAX_ENTRIES);
    Ok(json!({
        "dir": dir.display().to_string(),
        "parent": dir.parent().map(|p| p.display().to_string()),
        "entries": entries
            .iter()
            .map(|(kind, name)| json!({
                "name": name,
                "kind": kind.name(),
                "path": dir.join(name).display().to_string(),
            }))
            .collect::<Vec<_>>(),
        "cut": cut,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_say_what_an_entry_is() {
        assert_eq!(kind_of_file("Hall.courseplan.toml"), Some(Kind::Project));
        assert_eq!(kind_of_file("map.OMAP"), Some(Kind::Map));
        assert_eq!(kind_of_file("map.xmap"), Some(Kind::Map));
        assert_eq!(kind_of_file("notes.txt"), None);
        assert_eq!(kind_of_file("freemapper.toml"), None);
    }

    #[test]
    fn a_folder_lists_folders_projects_and_maps_in_that_order() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        std::fs::create_dir(root.join("Zeta")).unwrap();
        std::fs::create_dir(root.join("alpha")).unwrap();
        std::fs::create_dir(root.join(".hidden")).unwrap();
        for f in ["b.omap", "a.courseplan.toml", "x.txt", ".secret.omap"] {
            std::fs::write(root.join(f), "").unwrap();
        }
        let listing = list(root).unwrap();
        let names: Vec<(&str, &str)> = listing["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| (e["kind"].as_str().unwrap(), e["name"].as_str().unwrap()))
            .collect();
        assert_eq!(
            names,
            [
                ("folder", "alpha"),
                ("folder", "Zeta"),
                ("project", "a.courseplan.toml"),
                ("map", "b.omap")
            ]
        );
        assert_eq!(listing["cut"], false);
        assert!(listing["parent"].is_string());
        let path = listing["entries"][2]["path"].as_str().unwrap();
        assert!(Path::new(path).is_file());
    }

    #[test]
    fn the_dir_parameter_is_percent_decoded() {
        assert_eq!(
            dir_param("dir=%2Ftmp%2Fa%20b%C3%A4").as_deref(),
            Some("/tmp/a bä")
        );
        assert_eq!(dir_param("x=1&dir=%2Fa").as_deref(), Some("/a"));
        assert_eq!(dir_param("x=1"), None);
        assert_eq!(dir_param("dir=%2"), None);
        assert_eq!(dir_param("dir=%FF"), None);
    }

    #[test]
    fn a_missing_folder_is_an_error() {
        assert!(list(Path::new("/definitely/not/here")).is_err());
    }
}
