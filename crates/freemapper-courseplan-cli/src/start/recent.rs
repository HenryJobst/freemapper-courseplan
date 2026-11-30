// SPDX-License-Identifier: AGPL-3.0-or-later

//! The projects opened lately, for the start page: `recent.json` in the folder of `settings.toml`.

use std::path::{Path, PathBuf};

/// How many projects the list keeps.
const KEEP: usize = 10;

fn file() -> Option<PathBuf> {
    crate::update::settings_dir().map(|dir| dir.join("recent.json"))
}

/// The recent projects that still exist, the newest first.
pub fn load() -> Vec<PathBuf> {
    file().map(|f| load_from(&f)).unwrap_or_default()
}

/// Puts `project` at the top of the list. A failure is not worth an error: the list is a convenience.
pub fn record(project: &Path) {
    if let Some(file) = file() {
        let _ = record_in(&file, project);
    }
}

pub(super) fn load_from(file: &Path) -> Vec<PathBuf> {
    let Ok(text) = std::fs::read_to_string(file) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return Vec::new();
    };
    value["projects"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| p.as_str())
        .map(PathBuf::from)
        .filter(|p| p.is_absolute() && p.is_file())
        .take(KEEP)
        .collect()
}

pub(super) fn record_in(file: &Path, project: &Path) -> std::io::Result<()> {
    let mut list = load_from(file);
    list.retain(|p| p != project);
    list.insert(0, project.to_path_buf());
    list.truncate(KEEP);
    let body = serde_json::json!({
        "projects": list.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
    });
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = file.with_extension("json.tmp");
    std::fs::write(&tmp, body.to_string())?;
    std::fs::rename(&tmp, file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_first_without_repeats_and_only_existing_files() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("cfg/recent.json");
        let names = ["a", "b", "c"];
        let projects: Vec<PathBuf> = names
            .iter()
            .map(|n| {
                let p = tmp.path().join(format!("{n}.courseplan.toml"));
                std::fs::write(&p, "").unwrap();
                p
            })
            .collect();
        for p in &projects {
            record_in(&file, p).unwrap();
        }
        record_in(&file, &projects[0]).unwrap();
        assert_eq!(
            load_from(&file),
            [
                projects[0].clone(),
                projects[2].clone(),
                projects[1].clone()
            ]
        );
        std::fs::remove_file(&projects[2]).unwrap();
        assert_eq!(load_from(&file), [projects[0].clone(), projects[1].clone()]);
    }

    #[test]
    fn the_list_is_capped_and_a_broken_file_is_empty() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("recent.json");
        for i in 0..15 {
            let p = tmp.path().join(format!("{i}.courseplan.toml"));
            std::fs::write(&p, "").unwrap();
            record_in(&file, &p).unwrap();
        }
        assert_eq!(load_from(&file).len(), KEEP);
        std::fs::write(&file, "not json").unwrap();
        assert!(load_from(&file).is_empty());
        assert!(load_from(&tmp.path().join("missing.json")).is_empty());
    }
}
