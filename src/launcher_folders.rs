//! Chrome OS Start launcher folders.
//! File: `%LOCALAPPDATA%\LiteShell\launcher_folders.json`.

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::logutil;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderItem {
    pub path: String,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LauncherFolder {
    pub id: String,
    pub title: String,
    pub items: Vec<FolderItem>,
}

pub fn folders_path() -> PathBuf {
    logutil::app_dir().join("launcher_folders.json")
}

pub fn load() -> Vec<LauncherFolder> {
    let path = folders_path();
    match fs::read_to_string(&path) {
        Ok(text) => match from_json(&text) {
            Ok(folders) => folders,
            Err(err) => {
                logutil::error(&format!("launcher_folders.json parse: {err}"));
                Vec::new()
            }
        },
        Err(_) => Vec::new(),
    }
}

pub fn save(folders: &[LauncherFolder]) {
    if cfg!(test) {
        return;
    }
    let path = folders_path();
    match to_json(folders) {
        Ok(text) => {
            if let Err(err) = fs::write(&path, text) {
                logutil::error(&format!("launcher_folders.json write: {err}"));
            }
        }
        Err(err) => logutil::error(&format!("launcher_folders.json encode: {err}")),
    }
}

pub fn to_json(folders: &[LauncherFolder]) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(folders)
}

pub fn from_json(text: &str) -> Result<Vec<LauncherFolder>, serde_json::Error> {
    serde_json::from_str(text)
}

/// Merge two launcher shortcuts into a folder (or append into an existing folder id).
pub fn merge_into_folder(
    folders: &mut Vec<LauncherFolder>,
    target_folder_id: Option<&str>,
    a: FolderItem,
    b: FolderItem,
) -> String {
    if let Some(id) = target_folder_id {
        if let Some(folder) = folders.iter_mut().find(|f| f.id == id) {
            push_unique(&mut folder.items, a);
            push_unique(&mut folder.items, b);
            return id.to_string();
        }
    }
    let id = next_folder_id(folders);
    let title = "Folder".into();
    let mut items = Vec::new();
    push_unique(&mut items, a);
    push_unique(&mut items, b);
    folders.push(LauncherFolder {
        id: id.clone(),
        title,
        items,
    });
    id
}

/// Move every item from `source_id` into `target_id` and drop the source folder.
pub fn merge_folders(
    folders: &mut Vec<LauncherFolder>,
    source_id: &str,
    target_id: &str,
) -> bool {
    if source_id == target_id {
        return false;
    }
    let Some(source_index) = folders.iter().position(|folder| folder.id == source_id) else {
        return false;
    };
    if !folders.iter().any(|folder| folder.id == target_id) {
        return false;
    }
    let items = folders.remove(source_index).items;
    let Some(target) = folders.iter_mut().find(|folder| folder.id == target_id) else {
        return false;
    };
    for item in items {
        push_unique(&mut target.items, item);
    }
    true
}

pub fn unpack_folder(folders: &mut Vec<LauncherFolder>, id: &str) -> Vec<FolderItem> {
    let Some(index) = folders.iter().position(|f| f.id == id) else {
        return Vec::new();
    };
    folders.remove(index).items
}

pub fn add_item_to_folder(folders: &mut Vec<LauncherFolder>, id: &str, item: FolderItem) -> bool {
    let Some(folder) = folders.iter_mut().find(|f| f.id == id) else {
        return false;
    };
    push_unique(&mut folder.items, item);
    true
}

pub fn remove_item_from_folder(folders: &mut [LauncherFolder], id: &str, path: &str) -> bool {
    let Some(folder) = folders.iter_mut().find(|f| f.id == id) else {
        return false;
    };
    let before = folder.items.len();
    folder.items.retain(|item| !item.path.eq_ignore_ascii_case(path));
    folder.items.len() != before
}

#[cfg_attr(not(test), allow(dead_code))]
pub fn ensure_named_folder(folders: &mut Vec<LauncherFolder>, title: &str) -> String {
    let trimmed = title.trim();
    let title = if trimmed.is_empty() {
        "Folder".to_string()
    } else {
        trimmed.to_string()
    };
    if let Some(folder) = folders
        .iter()
        .find(|folder| folder.title.eq_ignore_ascii_case(&title))
    {
        return folder.id.clone();
    }
    let id = next_folder_id(folders);
    folders.push(LauncherFolder {
        id: id.clone(),
        title,
        items: Vec::new(),
    });
    id
}

pub fn rename_folder(folders: &mut [LauncherFolder], id: &str, title: &str) -> bool {
    let Some(folder) = folders.iter_mut().find(|f| f.id == id) else {
        return false;
    };
    let trimmed = title.trim();
    folder.title = if trimmed.is_empty() {
        "Folder".into()
    } else {
        trimmed.to_string()
    };
    true
}

pub fn paths_in_any_folder(folders: &[LauncherFolder], path: &str) -> bool {
    folders.iter().any(|f| {
        f.items
            .iter()
            .any(|item| item.path.eq_ignore_ascii_case(path))
    })
}

fn push_unique(items: &mut Vec<FolderItem>, item: FolderItem) {
    if item.path.is_empty() {
        return;
    }
    if items
        .iter()
        .any(|existing| existing.path.eq_ignore_ascii_case(&item.path))
    {
        return;
    }
    items.push(item);
}

pub fn next_folder_id(folders: &[LauncherFolder]) -> String {
    let max = folders
        .iter()
        .filter_map(|f| f.id.strip_prefix("folder-")?.parse::<u64>().ok())
        .max()
        .unwrap_or(0);
    format!("folder-{}", max.saturating_add(1))
}

