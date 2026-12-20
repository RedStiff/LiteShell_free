//! Name collisions of a paste or a drop, as Explorer's «Replace or skip»: the transfer is
//! planned as explicit `(from, to)` pairs for one `SHFileOperationW` (`FOF_MULTIDESTFILES`),
//! and each name already taken in the destination is asked about (or answered for all).

use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    /// A file: overwritten. A folder: the old one to the Recycle Bin, the new one in its place.
    Replace,
    /// The new item under a free name («name (2)»).
    KeepBoth,
    Skip,
    /// Folders: the content goes in, item by item (asked again for names taken inside).
    Merge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// `all`: the same for every later collision of this kind (files / folders).
    Pick { choice: Choice, all: bool },
    /// The whole transfer is called off.
    Cancel,
}

/// A name taken: `src` would go to `dst`, which exists. `folders` when both are folders.
pub struct Conflict<'a> {
    pub src: &'a Path,
    pub dst: &'a Path,
    pub folders: bool,
}

#[derive(Debug, Default, PartialEq)]
pub struct Plan {
    pub pairs: Vec<(PathBuf, PathBuf)>,
    /// Replaced entirely: to the Recycle Bin before the transfer.
    pub recycle: Vec<PathBuf>,
    /// Source folders merged item by item, parents first: after a move, removed when empty.
    pub merged: Vec<PathBuf>,
}

/// Plan `sources` going into `root`. An item pasted into its own folder gets
/// «name - копія» unasked, as in Explorer. `None` = cancelled.
pub fn plan(sources: &[PathBuf], root: &Path, ask: &mut dyn FnMut(&Conflict) -> Answer) -> Option<Plan> {
    let mut planner = Planner { ask, plan: Plan::default(), taken: HashSet::new(), all_files: None, all_folders: None };
    planner.place(sources, root)?;
    Some(planner.plan)
}

struct Planner<'a> {
    ask: &'a mut dyn FnMut(&Conflict) -> Answer,
    plan: Plan,
    /// Destinations already in the plan (lower case): two sources of the same name.
    taken: HashSet<String>,
    all_files: Option<Choice>,
    all_folders: Option<Choice>,
}

fn key(path: &Path) -> String {
    path.to_string_lossy().trim_end_matches('\\').to_lowercase()
}

impl Planner<'_> {
    fn place(&mut self, sources: &[PathBuf], root: &Path) -> Option<()> {
        for src in sources {
            let Some(name) = src.file_name() else {
                continue;
            };
            let dst = root.join(name);
            if key(src) == key(&dst) {
                let copy = self.free_name(root, src, true);
                self.push(src, copy);
                continue;
            }
            if self.taken.contains(&key(&dst)) {
                let other = self.free_name(root, src, false);
                self.push(src, other);
                continue;
            }
            if !dst.exists() {
                self.push(src, dst);
                continue;
            }
            let folders = src.is_dir() && dst.is_dir();
            let sticky = if folders { self.all_folders } else { self.all_files };
            let choice = match sticky {
                Some(choice) => choice,
                None => match (self.ask)(&Conflict { src, dst: &dst, folders }) {
                    Answer::Cancel => return None,
                    Answer::Pick { choice, all } => {
                        if all {
                            *(if folders { &mut self.all_folders } else { &mut self.all_files }) = Some(choice);
                        }
                        choice
                    }
                },
            };
            match choice {
                Choice::Skip => {}
                Choice::KeepBoth => {
                    let other = self.free_name(root, src, false);
                    self.push(src, other);
                }
                Choice::Merge if folders => {
                    self.plan.merged.push(src.clone());
                    let mut children: Vec<PathBuf> = std::fs::read_dir(src)
                        .map(|dir| dir.flatten().map(|e| e.path()).collect())
                        .unwrap_or_default();
                    children.sort();
                    self.place(&children, &dst)?;
                }
                Choice::Replace | Choice::Merge => {
                    // A file over a file is overwritten; anything with a folder goes first.
                    if src.is_dir() || dst.is_dir() {
                        self.plan.recycle.push(dst.clone());
                    }
                    self.push(src, dst);
                }
            }
        }
        Some(())
    }

    fn push(&mut self, src: &Path, dst: PathBuf) {
        self.taken.insert(key(&dst));
        self.plan.pairs.push((src.to_path_buf(), dst));
    }

    /// «name (2).ext» (kept both) or «name - копія.ext» (a copy in its own folder), free on
    /// disk and in the plan.
    fn free_name(&self, root: &Path, src: &Path, copy: bool) -> PathBuf {
        let name = src.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let (stem, ext) = match name.rfind('.') {
            Some(dot) if dot > 0 && !src.is_dir() => (name[..dot].to_string(), name[dot..].to_string()),
            _ => (name.clone(), String::new()),
        };
        let word = crate::loc::t("копія", "Copy");
        let candidate = |n: u32| match (copy, n) {
            (true, 1) => format!("{stem} - {word}{ext}"),
            (true, n) => format!("{stem} - {word} ({n}){ext}"),
            (false, n) => format!("{stem} ({n}){ext}"),
        };
        (if copy { 1 } else { 2 }..)
            .map(|n| root.join(candidate(n)))
            .find(|p| !p.exists() && !self.taken.contains(&key(p)))
            .expect("some free name")
    }
}

