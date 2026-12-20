//! Pure layout / gesture helpers for the bar (native taskbar contracts + tests).

pub const PIN_DRAG_THRESHOLD_DIP: f32 = 10.0;
pub const LAUNCHER_GRID_COLUMNS: usize = 5;
pub const LAUNCHER_ICON_DIP: f32 = 52.0;
/// Equal-width launcher cell (icon + truncated label).
pub const LAUNCHER_CELL_DIP: f32 = 64.0;
pub const LAUNCHER_LABEL_SIZE_DIP: f32 = 12.0;
pub const LAUNCHER_LABEL_LINE_DIP: f32 = 16.0;
pub const LAUNCHER_LABEL_MAX_LINES: usize = 2;
pub const LAUNCHER_CELL_PAD_Y: f32 = 4.0;
/// Folder tile is 2× a regular launcher icon (2×2 preview).
pub const LAUNCHER_FOLDER_DIP: f32 = LAUNCHER_ICON_DIP * 2.0;
pub const LAUNCHER_FOLDER_COLUMNS: usize = 3;
pub const LAUNCHER_GRID_GAP_DIP: f32 = 20.0;
pub const STATUS_CHIP_DIP: f32 = 36.0;
/// Trailing hit target, flush with the screen edge. Win11 uses a narrow show-desktop strip.
pub const SHOW_DESKTOP_DIP: f32 = 12.0;
/// Gap from screen edge to status cluster (native tray is flush-right).
#[cfg_attr(not(test), allow(dead_code))]
pub const STATUS_EDGE_PAD_DIP: f32 = 2.0;
pub const HOVER_SCALE_EXTRA: f32 = 0.12;
pub const WAVE_FOCUS_SCALE: f32 = 2.0;
pub const WAVE_SIDE_SCALE: f32 = 1.5;
pub const WAVE_SIDE_SPAN: i32 = 2;
/// Hover magnify ease duration — slightly longer than a snappy click feels smoother.
pub const WAVE_ANIM_SECS: f32 = 0.30;
/// Room past the 2× tile for the name drawn outside the bar.
pub const WAVE_CAPTION_DIP: f32 = 200.0;
pub const CHROMEOS_RUNNING_BAR_W: f32 = 16.0;
pub const CHROMEOS_RUNNING_BAR_H: f32 = 2.5;
pub const NATIVE_OVERFLOW_CLASSES: &[&str] = &[
    "NotifyIconOverflowWindow",
    "TopLevelWindowForOverflowXamlIsland",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(test), allow(dead_code))]
pub enum PinGesture {
    None,
    Launch,
    Reorder,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskClickAction {
    Restore,
    Minimize,
    Activate,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LauncherIconAction {
    None,
    Launch,
    BeginDrag,
    /// Drop source path onto this tile — never launch the target.
    MergeInto { source: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FolderTileAction {
    None,
    Open,
    ReceiveDrop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PinTileAction {
    None,
    Launch,
    BeginDrag,
    DropReorder { from: usize, to: usize },
}

#[cfg_attr(not(test), allow(dead_code))]
pub fn pin_gesture(clicked: bool, drag_delta: f32) -> PinGesture {
    if drag_delta >= PIN_DRAG_THRESHOLD_DIP {
        PinGesture::Reorder
    } else if clicked {
        PinGesture::Launch
    } else {
        PinGesture::None
    }
}

/// Chrome OS launcher: drop on another icon merges; the target must not launch.
/// `hovered` is unreliable under pointer capture — production uses `launcher_drop_from_hits`.
#[cfg_attr(not(test), allow(dead_code))]
pub fn launcher_icon_action(
    dragging_source: Option<&str>,
    this_path: &str,
    this_is_drag_source: bool,
    drag_delta: f32,
    clicked: bool,
    hovered: bool,
    released: bool,
) -> LauncherIconAction {
    if released && hovered {
        if let Some(src) = dragging_source {
            if !src.eq_ignore_ascii_case(this_path) {
                return LauncherIconAction::MergeInto {
                    source: src.to_string(),
                };
            }
            return LauncherIconAction::None;
        }
    }
    if this_is_drag_source && drag_delta >= PIN_DRAG_THRESHOLD_DIP {
        return LauncherIconAction::BeginDrag;
    }
    if dragging_source.is_some() {
        return LauncherIconAction::None;
    }
    if clicked || (this_is_drag_source && released && drag_delta < PIN_DRAG_THRESHOLD_DIP) {
        return LauncherIconAction::Launch;
    }
    LauncherIconAction::None
}

#[cfg_attr(not(test), allow(dead_code))]
pub fn launcher_folder_action(
    dragging: bool,
    hovered: bool,
    released: bool,
    clicked: bool,
) -> FolderTileAction {
    if dragging && hovered && released {
        return FolderTileAction::ReceiveDrop;
    }
    if clicked && !dragging {
        return FolderTileAction::Open;
    }
    FolderTileAction::None
}

pub fn pin_tile_action(
    dragging_from: Option<usize>,
    this_index: usize,
    this_is_drag_source: bool,
    drag_delta: f32,
    clicked: bool,
    hovered: bool,
    released: bool,
) -> PinTileAction {
    if released && hovered {
        if let Some(from) = dragging_from {
            if from != this_index {
                return PinTileAction::DropReorder {
                    from,
                    to: this_index,
                };
            }
            return PinTileAction::None;
        }
    }
    if this_is_drag_source && drag_delta >= PIN_DRAG_THRESHOLD_DIP {
        return PinTileAction::BeginDrag;
    }
    if dragging_from.is_some() {
        return PinTileAction::None;
    }
    if clicked || (this_is_drag_source && released && drag_delta < PIN_DRAG_THRESHOLD_DIP) {
        return PinTileAction::Launch;
    }
    PinTileAction::None
}

/// Native taskbar: if the window is already foreground and not minimized, click minimizes it.
pub fn task_click_action(is_iconic: bool, is_foreground: bool) -> TaskClickAction {
    if is_iconic {
        TaskClickAction::Restore
    } else if is_foreground {
        TaskClickAction::Minimize
    } else {
        TaskClickAction::Activate
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskMiddleClick {
    Close,
    Launch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskPrimaryModifier {
    Focus,
    NewInstance,
    RunAsAdmin,
    CycleWindows,
}

/// Shift opens another instance. Ctrl+Shift asks Windows to elevate it.
pub fn task_primary_modifier(ctrl: bool, shift: bool, has_target: bool) -> TaskPrimaryModifier {
    if !has_target {
        return TaskPrimaryModifier::Focus;
    }
    if ctrl && shift {
        TaskPrimaryModifier::RunAsAdmin
    } else if shift {
        TaskPrimaryModifier::NewInstance
    } else if ctrl {
        TaskPrimaryModifier::CycleWindows
    } else {
        TaskPrimaryModifier::Focus
    }
}

/// Middle click closes a live window. A pin with no window opens the app.
pub fn task_middle_click(running: bool, has_target: bool) -> Option<TaskMiddleClick> {
    if running {
        Some(TaskMiddleClick::Close)
    } else if has_target {
        Some(TaskMiddleClick::Launch)
    } else {
        None
    }
}

pub fn next_layout_index(current: usize, count: usize) -> Option<usize> {
    if count <= 1 {
        return None;
    }
    Some((current + 1) % count)
}

pub fn language_tag_from_iso(iso: &str) -> String {
    iso.trim().to_uppercase()
}

/// Next live window of the same executable, wrapping around the bar order.
pub fn next_same_app_window(hwnds: &[isize], paths: &[&str], current: isize) -> Option<isize> {
    step_same_app_window(hwnds, paths, current, 1)
}

/// Move among live windows of the same executable. Positive `steps` goes forward.
pub fn step_same_app_window(
    hwnds: &[isize],
    paths: &[&str],
    current: isize,
    steps: i32,
) -> Option<isize> {
    if current == 0 || steps == 0 {
        return None;
    }
    let anchor = hwnds.iter().position(|hwnd| *hwnd == current)?;
    let group: Vec<isize> = same_app_indexes(paths, anchor)
        .into_iter()
        .filter_map(|index| {
            let hwnd = *hwnds.get(index)?;
            (hwnd != 0).then_some(hwnd)
        })
        .collect();
    let len = group.len();
    if len <= 1 {
        return None;
    }
    let pos = group.iter().position(|hwnd| *hwnd == current)?;
    let offset = steps.rem_euclid(len as i32) as usize;
    if offset == 0 {
        return None;
    }
    Some(group[(pos + offset) % len])
}

/// Whole wheel notches in `scroll_y`. Up is positive. Noise under half a notch is ignored.
pub fn wheel_notches(scroll_y: f32) -> i32 {
    (scroll_y / VOLUME_WHEEL_NOTCH_PX).round() as i32
}

#[cfg_attr(not(test), allow(dead_code))]
pub fn next_hwnd_in_group(hwnds: &[isize], current: isize) -> Option<isize> {
    if hwnds.len() <= 1 {
        return None;
    }
    let pos = hwnds.iter().position(|hwnd| *hwnd == current)?;
    Some(hwnds[(pos + 1) % hwnds.len()])
}

/// Windows of one app: every index whose path matches the anchor path.
pub fn same_app_indexes(paths: &[&str], anchor: usize) -> Vec<usize> {
    let Some(key) = paths.get(anchor).filter(|path| !path.is_empty()) else {
        return Vec::new();
    };
    paths
        .iter()
        .enumerate()
        .filter(|(_, path)| path.eq_ignore_ascii_case(key))
        .map(|(index, _)| index)
        .collect()
}

pub fn hkl_langid(hkl: isize) -> u32 {
    (hkl as u32) & 0xffff
}

/// Index of the next keyboard layout, matching on LANGID (not the full HKL handle).
pub fn next_layout_by_langid(current_langid: u32, langids: &[u32]) -> Option<usize> {
    if langids.len() <= 1 {
        return None;
    }
    let pos = langids
        .iter()
        .position(|&id| id == current_langid)
        .unwrap_or(0);
    next_layout_index(pos, langids.len())
}

/// Taskbar caption: folder/file name, never a full path.
pub fn short_task_label(title: &str, exe: &str) -> String {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        return exe_stem(exe).unwrap_or_else(|| "App".into());
    }
    if looks_like_fs_path(trimmed) {
        let path = std::path::Path::new(trimmed);
        let name = path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| trimmed.to_string());
        return strip_exe_extension(&name);
    }
    if let Some(stem) = exe_stem(exe) {
        let suffix = format!(" - {stem}");
        if trimmed.len() > suffix.len()
            && trimmed
                .to_lowercase()
                .ends_with(&suffix.to_lowercase())
        {
            return trimmed[..trimmed.len() - suffix.len()].trim().to_string();
        }
    }
    trimmed.to_string()
}

fn looks_like_fs_path(text: &str) -> bool {
    text.contains('\\') || text.contains('/') || text.chars().nth(1) == Some(':')
}

fn exe_stem(exe: &str) -> Option<String> {
    std::path::Path::new(exe)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
}

fn strip_exe_extension(name: &str) -> String {
    let path = std::path::Path::new(name);
    if path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
    {
        path.file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| name.to_string())
    } else {
        name.to_string()
    }
}

/// Compact vertical clock: hour, minute, optional `dd.MM` (no year wrap).
pub fn vertical_clock_lines(time: &str, date: Option<&str>) -> (String, String, Option<String>) {
    let mut parts = time.split(':');
    let hour = parts.next().unwrap_or(time).to_string();
    let minute = parts.next().unwrap_or("").to_string();
    let date_short = date.and_then(|d| {
        let segs: Vec<&str> = d.split('.').collect();
        if segs.len() >= 2 {
            Some(format!("{}.{}", segs[0], segs[1]))
        } else if d.len() >= 5 {
            Some(d[..5].to_string())
        } else {
            Some(d.to_string())
        }
    });
    (hour, minute, date_short)
}

pub fn vertical_clock_height(show_date: bool) -> f32 {
    if show_date {
        42.0
    } else {
        30.0
    }
}

#[cfg_attr(not(test), allow(dead_code))]
pub fn status_cluster_width(
    show_date: bool,
    show_language: bool,
    show_overflow: bool,
    show_volume: bool,
    show_bluetooth: bool,
    show_wifi: bool,
    show_battery: bool,
    corner_icons: usize,
) -> f32 {
    let mut width = 88.0;
    if show_date {
        width += 16.0;
    }
    if show_language {
        width += 48.0;
    }
    for flag in [
        show_overflow,
        show_volume,
        show_bluetooth,
        show_wifi,
        show_battery,
    ] {
        if flag {
            width += STATUS_CHIP_DIP;
        }
    }
    width += corner_icons.min(8) as f32 * STATUS_CHIP_DIP;
    width + 8.0
}

/// Status band split into the chip cluster and a trailing show-desktop strip.
/// Coordinates match the status rectangle `(x, y, w, h)`.
pub fn status_with_show_desktop(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    show: bool,
    vertical: bool,
) -> ((f32, f32, f32, f32), Option<(f32, f32, f32, f32)>) {
    if !show {
        return ((x, y, w, h), None);
    }
    if vertical {
        let cluster_h = (h - SHOW_DESKTOP_DIP).max(1.0);
        (
            (x, y, w, cluster_h),
            Some((x, y + h - SHOW_DESKTOP_DIP, w, SHOW_DESKTOP_DIP)),
        )
    } else {
        let cluster_w = (w - SHOW_DESKTOP_DIP).max(1.0);
        (
            (x, y, cluster_w, h),
            Some((x + w - SHOW_DESKTOP_DIP, y, SHOW_DESKTOP_DIP, h)),
        )
    }
}

/// Hours and minutes. `u32::MAX` is the Win32 unknown lifetime sentinel.
pub fn brightness_percent(current: u32, min: u32, max: u32) -> u8 {
    if max <= min {
        return 0;
    }
    let span = u64::from(max - min);
    let pos = u64::from(current.saturating_sub(min).min(max - min));
    ((pos * 100) / span) as u8
}

pub fn brightness_raw(percent: u8, min: u32, max: u32) -> u32 {
    if max <= min {
        return min;
    }
    let span = max - min;
    min + (u32::from(percent.min(100)) * span) / 100
}

pub fn battery_remaining_parts(seconds: u32) -> Option<(u32, u32)> {
    if seconds == u32::MAX {
        return None;
    }
    Some((seconds / 3600, (seconds % 3600) / 60))
}

const VOLUME_WHEEL_NOTCH_PX: f32 = 50.0;
const VOLUME_WHEEL_STEP: i32 = 2;

/// Wheel up (`scroll_y` > 0) raises volume. One notch is about 50 px and moves 2%.
pub fn volume_after_wheel(percent: u8, scroll_y: f32) -> u8 {
    let notches = wheel_notches(scroll_y);
    if notches == 0 {
        return percent;
    }
    let notches = notches.clamp(-8, 8);
    let next = i32::from(percent) + notches * VOLUME_WHEEL_STEP;
    next.clamp(0, 100) as u8
}

#[cfg_attr(not(test), allow(dead_code))]
pub fn status_cluster_x(bar_width: f32, cluster_width: f32, pad: f32) -> f32 {
    (bar_width - cluster_width - pad).max(0.0)
}

#[cfg_attr(not(test), allow(dead_code))]
pub fn status_cluster_height(
    show_date: bool,
    show_language: bool,
    show_overflow: bool,
    show_volume: bool,
    show_bluetooth: bool,
    show_wifi: bool,
    show_battery: bool,
    corner_icons: usize,
) -> f32 {
    let mut height = 40.0;
    if show_date {
        height += 16.0;
    }
    if show_language {
        height += STATUS_CHIP_DIP;
    }
    for flag in [
        show_overflow,
        show_volume,
        show_bluetooth,
        show_wifi,
        show_battery,
    ] {
        if flag {
            height += STATUS_CHIP_DIP + 4.0;
        }
    }
    height += corner_icons.min(8) as f32 * (STATUS_CHIP_DIP + 4.0);
    height + 8.0
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DockBands {
    pub start: f32,
    pub start_len: f32,
    pub seat: f32,
    pub seat_len: f32,
    pub status: f32,
    pub status_len: f32,
}

/// Split a bar along its long axis: launcher | hotseat | status, no overlap.
/// Status keeps its requested length; a tight bar shrinks the hotseat (icons scroll).
pub fn dock_bands(total: f32, start_len: f32, status_len: f32, gap: f32) -> DockBands {
    let total = total.max(0.0);
    let gap = gap.max(0.0);
    let start_len = start_len.clamp(0.0, total);
    let max_status = (total - start_len - gap).max(0.0);
    let status_len = status_len.clamp(0.0, max_status);
    let seat_len = (total - start_len - status_len - 2.0 * gap).max(0.0);
    DockBands {
        start: 0.0,
        start_len,
        seat: start_len + gap,
        seat_len,
        status: start_len + gap + seat_len + gap,
        status_len,
    }
}

/// `dock_bands` with the three blocks in `order` (0 = launcher, 1 = apps, 2 = status): each
/// fixed-length block keeps its length, the apps band takes what is left.
pub fn dock_bands_ordered(
    total: f32,
    start_len: f32,
    status_len: f32,
    gap: f32,
    order: [u8; 3],
) -> DockBands {
    let base = dock_bands(total, start_len, status_len, gap);
    let len = |block: u8| match block {
        0 => base.start_len,
        1 => base.seat_len,
        _ => base.status_len,
    };
    let mut at = 0.0;
    let mut out = base;
    for block in order {
        match block {
            0 => out.start = at,
            1 => out.seat = at,
            _ => out.status = at,
        }
        at += len(block) + gap;
    }
    out
}

#[cfg_attr(not(test), allow(dead_code))]
pub fn bands_overlap(bands: DockBands) -> bool {
    let a_end = bands.start + bands.start_len;
    let b_end = bands.seat + bands.seat_len;
    a_end > bands.seat + 0.01 || b_end > bands.status + 0.01
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DockEdge {
    Bottom,
    Top,
    Left,
    Right,
}

/// Place a flyout against the bar near the cursor, never free-floating on the desktop.
pub fn popout_against_bar(
    bar: (i32, i32, i32, i32),
    monitor: (i32, i32, i32, i32),
    edge: DockEdge,
    cursor: (i32, i32),
    width: i32,
    height: i32,
    pad: i32,
) -> (i32, i32) {
    let (bar_l, bar_t, bar_r, bar_b) = bar;
    let (mon_l, mon_t, mon_r, mon_b) = monitor;
    let (cx, cy) = cursor;
    let mut x;
    let mut y;
    match edge {
        DockEdge::Bottom => {
            y = bar_t - height - pad;
            x = cx - width / 5;
        }
        DockEdge::Top => {
            y = bar_b + pad;
            x = cx - width / 5;
        }
        DockEdge::Left => {
            x = bar_r + pad;
            y = cy - height / 5;
        }
        DockEdge::Right => {
            x = bar_l - width - pad;
            y = cy - height / 5;
        }
    }
    let max_x = (mon_r - width).max(mon_l);
    let max_y = (mon_b - height).max(mon_t);
    x = x.clamp(mon_l, max_x);
    y = y.clamp(mon_t, max_y);
    (x, y)
}

pub fn hit_index(px: f32, py: f32, rects: &[(f32, f32, f32, f32)]) -> Option<usize> {
    rects.iter().position(|&(x, y, w, h)| {
        px >= x && py >= y && px < x + w && py < y + h
    })
}

/// Center a strip in leftover space. Do not also use `horizontal_centered` — that double-shifts tiles.
pub fn strip_lead_space(available: f32, item_count: usize, tile: f32, gap: f32) -> f32 {
    if item_count == 0 {
        return 0.0;
    }
    let need = item_count as f32 * (tile + gap);
    (available - need).max(0.0) * 0.5
}

/// How many buttons of `lens` (each its own length, `gap` between) fit in `available`; when
/// not all do, room for the «…» button (`ellipsis` long) is kept and fewer are shown.
pub fn fit_lens(available: f32, lens: &[f32], gap: f32, ellipsis: f32) -> usize {
    let need = |n: usize| lens[..n].iter().map(|l| l + gap).sum::<f32>();
    if need(lens.len()) <= available + 0.5 {
        return lens.len();
    }
    let room = available - (ellipsis + gap);
    (0..=lens.len()).rev().find(|&n| need(n) <= room + 0.5).unwrap_or(0)
}

/// Lead space that centres buttons `used` long in `available` (0 when they overflow).
pub fn lead_for(available: f32, used: f32) -> f32 {
    (available - used).max(0.0) * 0.5
}

/// How many hotseat tiles fit. If not all fit, reserve one slot for the "…" control.
pub fn hotseat_visible_count(available: f32, total: usize, pitch: f32) -> usize {
    if total == 0 || pitch <= 0.0 {
        return 0;
    }
    let fit = (available / pitch).floor() as usize;
    if total <= fit {
        total
    } else {
        fit.saturating_sub(1)
    }
}

/// Raw tile capacity of the hotseat (no ellipsis reserved).
pub fn hotseat_tile_capacity(available: f32, pitch: f32) -> usize {
    if pitch <= 0.0 {
        return 0;
    }
    (available / pitch).floor().max(0.0) as usize
}

/// True when Never-combine would overflow the seat (Win11 "when full").
pub fn should_combine_when_full(never_count: usize, capacity: usize) -> bool {
    capacity > 0 && never_count > capacity
}

/// Pin reorder from pointer geometry (pointer capture makes `hovered()` false on the target).
pub fn pin_drop_to(from: usize, hit: Option<usize>) -> Option<usize> {
    match hit {
        Some(to) if to != from => Some(to),
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LauncherHit {
    App { path: String },
    Folder { id: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LauncherDrop {
    MergeApps { target_path: String },
    IntoFolder { id: String },
    MergeFolders { source_id: String, target_id: String },
}

pub fn is_launcher_folder_id(id: &str) -> bool {
    id.starts_with("catalog:")
        || id
            .strip_prefix("folder-")
            .is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()))
}

/// Drop target from pointer-in-rect, not egui `hovered()` (false while the source captures the pointer).
pub fn launcher_drop_from_hits(
    source_path: &str,
    px: f32,
    py: f32,
    hits: &[(f32, f32, f32, f32, LauncherHit)],
) -> Option<LauncherDrop> {
    let rects: Vec<(f32, f32, f32, f32)> = hits.iter().map(|h| (h.0, h.1, h.2, h.3)).collect();
    let index = hit_index(px, py, &rects)?;
    let source_is_folder = is_launcher_folder_id(source_path);
    match &hits[index].4 {
        LauncherHit::Folder { id } if source_is_folder && id != source_path => {
            Some(LauncherDrop::MergeFolders {
                source_id: source_path.to_string(),
                target_id: id.clone(),
            })
        }
        LauncherHit::Folder { id } if source_is_folder => None,
        LauncherHit::Folder { id } => Some(LauncherDrop::IntoFolder { id: id.clone() }),
        LauncherHit::App { path } if source_is_folder => Some(LauncherDrop::MergeApps {
            target_path: path.clone(),
        }),
        LauncherHit::App { path } if !path.eq_ignore_ascii_case(source_path) => {
            Some(LauncherDrop::MergeApps {
                target_path: path.clone(),
            })
        }
        _ => None,
    }
}

/// Used by pin-reorder tests and available for strip drop targeting.
#[cfg_attr(not(test), allow(dead_code))]
pub fn drop_index_for_pointer(origin: usize, delta_x: f32, tile: f32, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    let shift = (delta_x / tile).round() as i32;
    let next = origin as i32 + shift;
    next.clamp(0, count as i32 - 1) as usize
}

/// Accept .lnk / .exe (and resolve title from file stem) for pin-from-desktop.
pub fn pin_candidate_from_path(path: &str) -> Option<(String, String)> {
    let p = std::path::Path::new(path);
    if !p.is_file() && !path.to_lowercase().ends_with(".lnk") && !path.to_lowercase().ends_with(".exe") {
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !(ext.eq_ignore_ascii_case("lnk") || ext.eq_ignore_ascii_case("exe")) {
            return None;
        }
    } else {
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !(ext.eq_ignore_ascii_case("lnk") || ext.eq_ignore_ascii_case("exe")) {
            return None;
        }
    }
    let title = p
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Pinned".into());
    Some((path.to_string(), title))
}

#[cfg_attr(not(test), allow(dead_code))]
pub fn hover_scale(t: f32) -> f32 {
    1.0 + HOVER_SCALE_EXTRA * t.clamp(0.0, 1.0)
}

/// Dock wave: the focused button is 2×, and two buttons on each side are 1.5×.
pub fn wave_scale(distance: i32) -> f32 {
    match distance.abs() {
        0 => WAVE_FOCUS_SCALE,
        1..=WAVE_SIDE_SPAN => WAVE_SIDE_SCALE,
        _ => 1.0,
    }
}

pub fn wave_target(index: usize, center: Option<usize>) -> f32 {
    match center {
        Some(center) => wave_scale(index as i32 - center as i32),
        None => 1.0,
    }
}

/// The most the wave lengthens a row of buttons `lens` long (whichever one is under the
/// cursor): the room a dock keeps so the magnified row stays clear of its neighbours.
pub fn wave_headroom(lens: &[f32]) -> f32 {
    (0..lens.len())
        .map(|center| {
            lens.iter()
                .enumerate()
                .map(|(i, len)| (wave_target(i, Some(center)) - 1.0) * len)
                .sum::<f32>()
        })
        .fold(0.0, f32::max)
}

pub fn wave_eased_value(from: f32, to: f32, progress: f32) -> f32 {
    let t = progress.clamp(0.0, 1.0);
    // Quintic smoothstep — softer than cubic; pairs with WAVE_ANIM_SECS ≈ 0.30.
    let eased = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    from + (to - from) * eased
}

/// Along-bar and cross-bar both follow the scale, so a 2× icon can leave the bar strip.
pub fn wave_button_size(
    scale: f32,
    along_rest: f32,
    cross_rest: f32,
    icon_rest: f32,
    vertical: bool,
) -> (f32, f32, f32) {
    let icon = icon_rest * scale;
    let along = along_rest * scale;
    let cross = cross_rest * scale;
    if vertical {
        (cross, along, icon)
    } else {
        (along, cross, icon)
    }
}

/// Extra client pixels inward of the resting bar so the 2× tile is not clipped.
pub fn wave_overflow_dip(tile: f32, bar_thick: f32) -> f32 {
    (tile * WAVE_FOCUS_SCALE - bar_thick).max(0.0) + WAVE_CAPTION_DIP
}

/// How far to pull resting tiles off the screen edge so they share the status midline.
pub fn hotseat_cross_inset(bar_thick: f32, tile: f32) -> f32 {
    ((bar_thick - tile) * 0.5).max(0.0)
}

/// Shrink the hotseat layout rect on the docked edge so Align::Max/Min centers tiles
/// in the visible strip while the wave still grows into the overflow band.
pub fn hotseat_layout_rect(
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    inset: f32,
    edge: DockEdge,
) -> (f32, f32, f32, f32) {
    let inset = inset.max(0.0);
    match edge {
        DockEdge::Bottom => (left, top, right, bottom - inset),
        DockEdge::Top => (left, top + inset, right, bottom),
        DockEdge::Left => (left + inset, top, right, bottom),
        DockEdge::Right => (left, top, right - inset, bottom),
    }
}

/// Extra glyph nudge toward the panel interior (bitmaps sit optically outward).
pub fn icon_optical_nudge(edge: DockEdge, amount: f32) -> (f32, f32) {
    let a = amount.max(0.0);
    match edge {
        DockEdge::Bottom => (0.0, -a),
        DockEdge::Top => (0.0, a),
        DockEdge::Left => (a, 0.0),
        DockEdge::Right => (-a, 0.0),
    }
}

/// Inner-edge accent line (x, y, w, h) inside the visible strip.
pub fn edge_accent_rect(
    strip_left: f32,
    strip_top: f32,
    strip_w: f32,
    strip_h: f32,
    thick: f32,
    edge: DockEdge,
) -> (f32, f32, f32, f32) {
    let t = thick.max(1.0);
    match edge {
        DockEdge::Bottom => (strip_left, strip_top, strip_w, t),
        DockEdge::Top => (strip_left, strip_top + strip_h - t, strip_w, t),
        DockEdge::Left => (strip_left + strip_w - t, strip_top, t, strip_h),
        DockEdge::Right => (strip_left, strip_top, t, strip_h),
    }
}

/// Visible strip when the auto-hide bar is tucked off-screen.
pub const AUTO_HIDE_PEEK_DIP: f32 = 3.0;
/// Extra cursor hit pad around the screen edge that reveals the bar.
pub const AUTO_HIDE_REVEAL_PAD_DIP: f32 = 10.0;

/// Slide the HWND outward so only `peek` pixels stay on the monitor.
pub fn tuck_bar_outward(
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    peek: i32,
    edge: DockEdge,
) -> (i32, i32, i32, i32) {
    let peek = peek.max(1);
    match edge {
        DockEdge::Top => (x, y - (height - peek).max(0), width, height),
        DockEdge::Bottom => (x, y + (height - peek).max(0), width, height),
        DockEdge::Left => (x - (width - peek).max(0), y, width, height),
        DockEdge::Right => (x + (width - peek).max(0), y, width, height),
    }
}

/// True when the cursor is on the dock edge (or the visible peek).
pub fn cursor_on_auto_hide_edge(
    cursor_x: i32,
    cursor_y: i32,
    monitor: (i32, i32, i32, i32),
    pad: i32,
    edge: DockEdge,
) -> bool {
    let (left, top, right, bottom) = monitor;
    let pad = pad.max(1);
    match edge {
        DockEdge::Top => {
            cursor_y >= top && cursor_y <= top + pad && cursor_x >= left && cursor_x < right
        }
        DockEdge::Bottom => {
            cursor_y <= bottom && cursor_y >= bottom - pad && cursor_x >= left && cursor_x < right
        }
        DockEdge::Left => {
            cursor_x >= left && cursor_x <= left + pad && cursor_y >= top && cursor_y < bottom
        }
        DockEdge::Right => {
            cursor_x <= right && cursor_x >= right - pad && cursor_y >= top && cursor_y < bottom
        }
    }
}

/// Grow the HWND inward. The work-area strip stays the resting rectangle.
pub fn expand_bar_inward(
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    overflow: i32,
    edge: DockEdge,
) -> (i32, i32, i32, i32) {
    if overflow <= 0 {
        return (x, y, width, height);
    }
    match edge {
        DockEdge::Top => (x, y, width, height.saturating_add(overflow)),
        DockEdge::Bottom => (x, y.saturating_sub(overflow), width, height.saturating_add(overflow)),
        DockEdge::Left => (x, y, width.saturating_add(overflow), height),
        DockEdge::Right => (
            x.saturating_sub(overflow),
            y,
            width.saturating_add(overflow),
            height,
        ),
    }
}

/// Chrome OS shelf: short accent dash under a running tile (not a full-tile fill).
/// `active` widens the dash for the foreground window (C3.2 polish).
#[cfg_attr(not(test), allow(dead_code))]
pub fn chromeos_running_bar(tile_x: f32, tile_y: f32, tile_w: f32, tile_h: f32) -> (f32, f32, f32, f32) {
    chromeos_running_bar_ex(tile_x, tile_y, tile_w, tile_h, false)
}

pub fn chromeos_running_bar_ex(
    tile_x: f32,
    tile_y: f32,
    tile_w: f32,
    tile_h: f32,
    active: bool,
) -> (f32, f32, f32, f32) {
    let bar_w = if active {
        CHROMEOS_RUNNING_BAR_W * 1.75
    } else {
        CHROMEOS_RUNNING_BAR_W
    };
    let bar_h = if active {
        CHROMEOS_RUNNING_BAR_H + 0.5
    } else {
        CHROMEOS_RUNNING_BAR_H
    };
    let x = tile_x + (tile_w - bar_w) * 0.5;
    let y = tile_y + tile_h - 5.0;
    (x, y, bar_w, bar_h)
}

/// Preview grid side length: 2×2, then 3×3, then 4×4 as the folder fills.
pub fn folder_preview_side(count: usize) -> usize {
    match count {
        0..=4 => 2,
        5..=9 => 3,
        _ => 4,
    }
}

/// Folder tile grows slightly with more items; inner icons shrink on denser grids.
pub fn folder_tile_dip(count: usize) -> f32 {
    match folder_preview_side(count.max(1)) {
        2 => LAUNCHER_FOLDER_DIP,
        3 => LAUNCHER_FOLDER_DIP * 1.12,
        _ => LAUNCHER_FOLDER_DIP * 1.22,
    }
}

pub fn launcher_flyout_width(max_folder_tile: f32) -> f32 {
    let gap = LAUNCHER_GRID_GAP_DIP;
    let apps = LAUNCHER_GRID_COLUMNS as f32 * LAUNCHER_CELL_DIP
        + (LAUNCHER_GRID_COLUMNS.saturating_sub(1) as f32) * gap;
    let folders = LAUNCHER_FOLDER_COLUMNS as f32 * max_folder_tile.max(LAUNCHER_FOLDER_DIP)
        + (LAUNCHER_FOLDER_COLUMNS.saturating_sub(1) as f32) * gap;
    apps.max(folders)
}

/// Monday-first month grid. `None` is a leading or trailing blank.
pub fn month_cells(year: i32, month: u32) -> [Option<u8>; 42] {
    let mut cells = [None; 42];
    let month = month.clamp(1, 12);
    let first = weekday_monday0(year, month, 1) as usize;
    let count = days_in_month(year, month);
    for day in 1..=count {
        let index = first + (day as usize - 1);
        if index < cells.len() {
            cells[index] = Some(day as u8);
        }
    }
    cells
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 30,
    }
}

pub fn shift_month(year: i32, month: u32, delta: i32) -> (i32, u32) {
    let index = year * 12 + (month.clamp(1, 12) as i32 - 1) + delta;
    let shifted_year = index.div_euclid(12);
    let shifted_month = index.rem_euclid(12) as u32 + 1;
    (shifted_year, shifted_month)
}

fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// 0 = Monday … 6 = Sunday (Sakamoto, then shifted from Sunday).
fn weekday_monday0(year: i32, month: u32, day: u32) -> u32 {
    let offsets = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let year = if month < 3 { year - 1 } else { year };
    let sunday0 = (year + year / 4 - year / 100 + year / 400
        + offsets[(month as usize).saturating_sub(1)]
        + day as i32)
        .rem_euclid(7);
    (sunday0 + 6).rem_euclid(7) as u32
}

/// Equal column width so a 5-wide launcher grid fills `available` (not label width).
pub fn launcher_cell_width(available: f32, cols: usize) -> f32 {
    let cols = cols.max(1) as f32;
    let inner = (available - LAUNCHER_GRID_GAP_DIP * (cols - 1.0)).max(LAUNCHER_CELL_DIP);
    (inner / cols).max(LAUNCHER_CELL_DIP)
}

/// Icon plus two wrapped caption lines, so labels never paint into the next row.
pub fn launcher_cell_height(icon: f32) -> f32 {
    icon + LAUNCHER_CELL_PAD_Y
        + LAUNCHER_LABEL_LINE_DIP * LAUNCHER_LABEL_MAX_LINES as f32
        + LAUNCHER_CELL_PAD_Y
}

/// Preview cell inside a folder tile (`side` is 2, 3, or 4).
#[cfg_attr(not(test), allow(dead_code))]
pub fn folder_preview_cell(tile_x: f32, tile_y: f32, tile: f32, index: usize) -> (f32, f32, f32) {
    folder_preview_cell_grid(tile_x, tile_y, tile, index, 2)
}

pub fn folder_preview_cell_grid(
    tile_x: f32,
    tile_y: f32,
    tile: f32,
    index: usize,
    side: usize,
) -> (f32, f32, f32) {
    let side = side.max(2) as f32;
    let pad = 6.0;
    let gap = 3.0;
    let cell = ((tile - pad * 2.0 - gap * (side - 1.0)) / side).max(6.0);
    let col = (index as f32) % side;
    let row = ((index as f32) / side).floor();
    (
        tile_x + pad + col * (cell + gap),
        tile_y + pad + row * (cell + gap),
        cell,
    )
}

/// HWND size in DIP: content plus chrome padding, clamped to the popout limits.
pub fn fitted_popout_dip(
    content_w: f32,
    content_h: f32,
    pad: f32,
    min_w: f32,
    min_h: f32,
    max_w: f32,
    max_h: f32,
) -> (f32, f32) {
    let width = (content_w + pad).clamp(min_w.min(max_w), max_w.max(min_w));
    let height = (content_h + pad).clamp(min_h.min(max_h), max_h.max(min_h));
    (width.ceil(), height.ceil())
}

/// Intrinsic size of the "…" window list (one row per hidden app, up to `max_visible`).
pub fn windows_overflow_size(
    count: usize,
    tile: f32,
    item_spacing: f32,
    header: f32,
    max_visible: usize,
) -> (f32, f32) {
    let n = count.max(1).min(max_visible.max(1)) as f32;
    let body = n * tile + (n - 1.0) * item_spacing;
    (280.0, header + body)
}

/// Place a flyout against the taskbar, preferring alignment to an anchor chip
/// (screen px: left, top, right, bottom). Falls back to cursor when `anchor` is None.
///
/// Horizontal/vertical start edge of the flyout aligns with the chip's start edge when
/// the panel still fits on the monitor; otherwise it flips to the trailing edge.
pub fn popout_at_chip(
    bar: (i32, i32, i32, i32),
    monitor: (i32, i32, i32, i32),
    edge: DockEdge,
    anchor: Option<(i32, i32, i32, i32)>,
    cursor: (i32, i32),
    width: i32,
    height: i32,
    pad: i32,
) -> (i32, i32) {
    let (bar_l, bar_t, bar_r, bar_b) = bar;
    let (mon_l, mon_t, mon_r, mon_b) = monitor;
    let (ax, ay) = match anchor {
        Some((l, t, r, b)) => ((l + r) / 2, (t + b) / 2),
        None => cursor,
    };
    let mut x;
    let mut y;
    match edge {
        DockEdge::Bottom => {
            y = bar_t - height - pad;
            x = match anchor {
                Some((l, _, r, _)) => {
                    if l + width <= mon_r {
                        l
                    } else {
                        (r - width).max(mon_l)
                    }
                }
                None => ax - width / 2,
            };
        }
        DockEdge::Top => {
            y = bar_b + pad;
            x = match anchor {
                Some((l, _, r, _)) => {
                    if l + width <= mon_r {
                        l
                    } else {
                        (r - width).max(mon_l)
                    }
                }
                None => ax - width / 2,
            };
        }
        DockEdge::Left => {
            x = bar_r + pad;
            y = match anchor {
                Some((_, t, _, b)) => {
                    if t + height <= mon_b {
                        t
                    } else {
                        (b - height).max(mon_t)
                    }
                }
                None => ay - height / 2,
            };
        }
        DockEdge::Right => {
            x = bar_l - width - pad;
            y = match anchor {
                Some((_, t, _, b)) => {
                    if t + height <= mon_b {
                        t
                    } else {
                        (b - height).max(mon_t)
                    }
                }
                None => ay - height / 2,
            };
        }
    }
    let max_x = (mon_r - width).max(mon_l);
    let max_y = (mon_b - height).max(mon_t);
    x = x.clamp(mon_l, max_x);
    y = y.clamp(mon_t, max_y);
    (x, y)
}

/// Intrinsic size of the tray chevron flyout (wrapped icon grid).
/// `cols` is the painted column count (already clamped to icon count).
pub fn tray_overflow_size(
    count: usize,
    tile: f32,
    gap: f32,
    max_cols: usize,
    header: f32,
    footer: f32,
) -> (f32, f32) {
    let n = count.max(1);
    let cols = max_cols.max(1).min(n);
    let rows = n.div_ceil(cols);
    let pitch = tile + gap;
    let grid_w = cols as f32 * pitch - gap;
    // Title needs room; with 5×tiles the grid usually wins over the old 4-col clamp.
    let width = grid_w.max(TRAY_OVERFLOW_MIN_CONTENT_WIDTH);
    let height =
        header + rows as f32 * tile + (rows.saturating_sub(1) as f32) * gap + footer.max(0.0);
    (width.max(tile), height)
}

/// Minimum content width so the overflow title does not wrap awkwardly.
pub const TRAY_OVERFLOW_MIN_CONTENT_WIDTH: f32 = 280.0;

/// Column count for tray overflow given icon count and a max.
pub fn tray_overflow_cols(count: usize, max_cols: usize) -> usize {
    max_cols.max(1).min(count.max(1))
}

/// Drag a NotifyIcon between the overflow flyout and the corner strip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayIconGesture {
    None,
    /// Short primary press — activate / open.
    Click,
    /// Drag past threshold then release — pin ↔ unpin (corner ↔ overflow).
    TogglePin,
}

pub fn tray_icon_gesture(
    drag_delta: f32,
    primary_clicked: bool,
    drag_stopped: bool,
) -> TrayIconGesture {
    if drag_stopped && drag_delta >= PIN_DRAG_THRESHOLD_DIP {
        return TrayIconGesture::TogglePin;
    }
    if primary_clicked && drag_delta < PIN_DRAG_THRESHOLD_DIP {
        return TrayIconGesture::Click;
    }
    TrayIconGesture::None
}

/// Wi-Fi flyout: grow with networks up to `max_visible` rows, then the list scrolls.
pub fn wifi_flyout_size(
    count: usize,
    row: f32,
    gap: f32,
    header: f32,
    max_visible: usize,
) -> (f32, f32) {
    let shown = count.max(1).min(max_visible.max(1)) as f32;
    let body = shown * row + (shown - 1.0) * gap;
    (300.0, header + body)
}

