//! Alt+Tab / Win+Tab data: ordered window lists for the current desk and all desks.

use crate::desks::{self, DESK_COUNT};
use crate::taskbar::{self, TaskEntry};

#[derive(Clone, Debug, Default)]
pub struct SwitcherEntry {
    pub hwnd: isize,
    pub title: String,
    pub exe: String,
}

impl From<&TaskEntry> for SwitcherEntry {
    fn from(t: &TaskEntry) -> Self {
        Self {
            hwnd: t.hwnd,
            title: t.title.clone(),
            exe: t.exe_path.clone(),
        }
    }
}

/// Running windows on the current desk (newest / Z-order as taskbar lists them).
pub fn entries_current_desk(skip: &[isize]) -> Vec<SwitcherEntry> {
    taskbar::list_tasks(skip)
        .into_iter()
        .filter(|t| {
            desks::note_window(t.hwnd);
            desks::visible_on_current(t.hwnd)
        })
        .map(|t| SwitcherEntry::from(&t))
        .collect()
}

/// The window Alt+Tab starts from at the head, the rest in their order: the first step
/// goes to `entries[1]`. Z-order puts every always-on-top window ahead of the foreground
/// one (Steps Recorder, a pinned player), and the first Alt+Tab picked the window in front.
pub fn foreground_first(entries: &mut [SwitcherEntry], fg: isize) {
    if let Some(at) = entries.iter().position(|e| e.hwnd == fg) {
        entries[..=at].rotate_right(1);
    }
}

/// Per-desk window lists for the overview (length = DESK_COUNT). Includes windows that
/// `desks::switch_to` SW_HIDE'd on the other desks; untagged ones join the current desk.
pub fn entries_all_desks(skip: &[isize]) -> [Vec<SwitcherEntry>; DESK_COUNT] {
    let entries: Vec<SwitcherEntry> = taskbar::list_tasks_all_desks(skip)
        .iter()
        .map(|t| {
            desks::note_window(t.hwnd);
            SwitcherEntry::from(t)
        })
        .collect();
    bucket_by_desk(entries, desks::desk_of, desks::current())
}

/// Split `entries` into desk columns: `desk_of` → its desk, unknown / out of range →
/// `current`. Keeps the input order within each column.
pub fn bucket_by_desk(
    entries: Vec<SwitcherEntry>,
    desk_of: impl Fn(isize) -> Option<usize>,
    current: usize,
) -> [Vec<SwitcherEntry>; DESK_COUNT] {
    let mut out: [Vec<SwitcherEntry>; DESK_COUNT] = Default::default();
    let current = current.min(DESK_COUNT - 1);
    for entry in entries {
        let desk = desk_of(entry.hwnd)
            .filter(|d| *d < DESK_COUNT)
            .unwrap_or(current);
        out[desk].push(entry);
    }
    out
}

pub fn step_index(len: usize, current: usize, backward: bool) -> usize {
    if len == 0 {
        return 0;
    }
    if backward {
        current.checked_sub(1).unwrap_or(len - 1)
    } else {
        (current + 1) % len
    }
}

/// Gap between the Alt+Tab tiles.
pub const GRID_GAP_DIP: f32 = 12.0;
/// Title strip of a tile, under its preview.
pub const TILE_TITLE_DIP: f32 = 28.0;
const TILE_MIN_DIP: f32 = 120.0;
const TILE_MAX_DIP: f32 = 420.0;
/// Preview height per tile width.
const TILE_ASPECT: f32 = 0.6;

/// Grid of `n` tiles in an `area` (`width, height` DIP): `(cols, rows, (tile_w, tile_h))`.
/// The tiles are as large as fits — up to a cap, the row count kept low — and shrink as
/// `n` grows, down to a minimum; past it the grid no longer fits the area.
pub fn fit_grid(n: usize, area: (f32, f32)) -> (usize, usize, (f32, f32)) {
    let n = n.max(1);
    let tile = |width: f32| (width, width * TILE_ASPECT + TILE_TITLE_DIP);
    let (mut best_cols, mut best_w) = (1, 0.0_f32);
    for cols in 1..=n {
        let rows = n.div_ceil(cols);
        let by_w = (area.0 - GRID_GAP_DIP * (cols - 1) as f32) / cols as f32;
        let by_h = ((area.1 - GRID_GAP_DIP * (rows - 1) as f32) / rows as f32 - TILE_TITLE_DIP)
            / TILE_ASPECT;
        let width = by_w.min(by_h).min(TILE_MAX_DIP);
        // On a tie the wider grid: fewer rows.
        if width >= best_w {
            (best_cols, best_w) = (cols, width);
        }
    }
    if best_w < TILE_MIN_DIP {
        let cols = (((area.0 + GRID_GAP_DIP) / (TILE_MIN_DIP + GRID_GAP_DIP)).floor() as usize)
            .clamp(1, n);
        return (cols, n.div_ceil(cols), tile(TILE_MIN_DIP));
    }
    (best_cols, n.div_ceil(best_cols), tile(best_w.floor()))
}

