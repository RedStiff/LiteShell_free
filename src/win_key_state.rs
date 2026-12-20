//! Pure Left-Win state machine. No HWND, no SendInput — safe to unit-test.
//! Virtual-key 0x5B is VK_LWIN (winuser.h).
//!
//! Swallow discipline: Left Win is swallowed end to end (the OS never sees it down), so
//! nothing has to be released afterwards. Shift / Ctrl / Alt are never swallowed, neither
//! down nor up — a swallowed key-up of a modifier the OS saw go down leaves it stuck.

pub const VK_LWIN: u16 = 0x5B;
const VK_0: u16 = 0x30;
const VK_1: u16 = 0x31;
const VK_9: u16 = 0x39;
const VK_NUMPAD0: u16 = 0x60;
const VK_NUMPAD1: u16 = 0x61;
const VK_NUMPAD9: u16 = 0x69;
const VK_SHIFT: u16 = 0x10;
const VK_LSHIFT: u16 = 0xA0;
const VK_RSHIFT: u16 = 0xA1;
const VK_CONTROL: u16 = 0x11;
const VK_LCONTROL: u16 = 0xA2;
const VK_RCONTROL: u16 = 0xA3;
const VK_MENU: u16 = 0x12;
const VK_LMENU: u16 = 0xA4;
const VK_RMENU: u16 = 0xA5;
const VK_T: u16 = 0x54;
const VK_S: u16 = 0x53;
const VK_A: u16 = 0x41;
#[cfg_attr(not(test), allow(dead_code))]
const VK_N: u16 = 0x4E;
const VK_LEFT: u16 = 0x25;
const VK_UP: u16 = 0x26;
const VK_RIGHT: u16 = 0x27;
const VK_DOWN: u16 = 0x28;
const VK_RETURN: u16 = 0x0D;
const VK_ESCAPE: u16 = 0x1B;
const VK_APPS: u16 = 0x5D;
const VK_F10: u16 = 0x79;
const VK_TAB: u16 = 0x09;
const VK_SNAPSHOT: u16 = 0x2C;

/// What a Print Screen chord captures (`screenshot.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShotKind {
    /// Win+Shift+S / Ctrl+PrtSc — whole virtual screen → clipboard (the classic PrtSc
    /// capture; the user's choice for Win+Shift+S, 2026-10-15).
    Screen,
    /// Alt+PrtSc — foreground window → clipboard.
    Window,
    /// Win+PrtSc — whole virtual screen → clipboard + PNG in Pictures\Screenshots.
    ScreenToFile,
    /// PrtSc — LiteShell's snip overlay (`snip_overlay.rs`): rectangle, window,
    /// screen or all screens → clipboard (+ PNG).
    Snip,
}

/// Window keys Explorer owned (`window_snap.rs` carries them out).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowKey {
    /// Win+← / Win+→.
    SnapLeft,
    SnapRight,
    /// Win+↑.
    Maximize,
    /// Win+↓.
    RestoreOrMinimize,
    /// Win+Home — minimize every other window; again brings them back.
    MinimizeOthers,
    /// Win+M.
    MinimizeAll,
    /// Win+Shift+M — undo Win+M / Win+Home.
    RestoreMinimized,
    /// Win+D — minimize every window; again (nothing left open) brings them back.
    ShowDesktop,
    /// Win+I — LiteShell's settings hub (no Settings app in sole-shell).
    OpenSettings,
    /// Win+P — the «Дисплей» window with the projection modes.
    Project,
    /// Win+Pause — System Properties.
    SystemProperties,
    /// Win+V — LiteShell's clipboard history.
    ClipboardHistory,
    /// Win+Shift+T — tiling on / off.
    ToggleTiling,
    /// Win+Shift+← / Win+Shift+→.
    MonitorLeft,
    MonitorRight,
}

const VK_HOME: u16 = 0x24;
const VK_M: u16 = 0x4D;
const VK_D: u16 = 0x44;
const VK_I: u16 = 0x49;
const VK_P: u16 = 0x50;
const VK_PAUSE: u16 = 0x13;
const VK_V: u16 = 0x56;

/// The window key of `vk` with Win held and these modifiers (Ctrl / Alt chords are not).
fn window_key(vk: u16, shift: bool) -> Option<WindowKey> {
    Some(match (vk, shift) {
        (VK_LEFT, false) => WindowKey::SnapLeft,
        (VK_RIGHT, false) => WindowKey::SnapRight,
        (VK_UP, false) => WindowKey::Maximize,
        (VK_DOWN, false) => WindowKey::RestoreOrMinimize,
        (VK_HOME, false) => WindowKey::MinimizeOthers,
        (VK_M, false) => WindowKey::MinimizeAll,
        (VK_M, true) => WindowKey::RestoreMinimized,
        (VK_D, false) => WindowKey::ShowDesktop,
        (VK_I, false) => WindowKey::OpenSettings,
        (VK_P, false) => WindowKey::Project,
        (VK_PAUSE, false) => WindowKey::SystemProperties,
        (VK_V, false) => WindowKey::ClipboardHistory,
        (VK_T, true) => WindowKey::ToggleTiling,
        (VK_LEFT, true) => WindowKey::MonitorLeft,
        (VK_RIGHT, true) => WindowKey::MonitorRight,
        _ => return None,
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TaskMods {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
}

/// Keyboard focus on the task buttons. Win+T starts it; arrows move; Enter opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskNav {
    Advance,
    Move(i8),
    Activate,
    Cancel,
    Menu,
}

fn task_nav_direction(vk: u16) -> Option<TaskNav> {
    match vk {
        VK_LEFT | VK_UP => Some(TaskNav::Move(-1)),
        VK_RIGHT | VK_DOWN => Some(TaskNav::Move(1)),
        VK_RETURN => Some(TaskNav::Activate),
        VK_ESCAPE => Some(TaskNav::Cancel),
        _ => None,
    }
}

#[derive(Clone, Copy)]
enum ModKind {
    Shift,
    Ctrl,
    Alt,
}

fn mod_bit(vk: u16) -> Option<(ModKind, u8)> {
    match vk {
        VK_SHIFT => Some((ModKind::Shift, 0b001)),
        VK_LSHIFT => Some((ModKind::Shift, 0b010)),
        VK_RSHIFT => Some((ModKind::Shift, 0b100)),
        VK_CONTROL => Some((ModKind::Ctrl, 0b001)),
        VK_LCONTROL => Some((ModKind::Ctrl, 0b010)),
        VK_RCONTROL => Some((ModKind::Ctrl, 0b100)),
        VK_MENU => Some((ModKind::Alt, 0b001)),
        VK_LMENU => Some((ModKind::Alt, 0b010)),
        VK_RMENU => Some((ModKind::Alt, 0b100)),
        _ => None,
    }
}

/// Main row and numpad. `1` is the first taskbar button, `0` is the tenth.
pub fn task_slot_from_vk(vk: u16) -> Option<u8> {
    match vk {
        VK_1..=VK_9 => Some((vk - VK_1) as u8),
        VK_0 => Some(9),
        VK_NUMPAD1..=VK_NUMPAD9 => Some((vk - VK_NUMPAD1) as u8),
        VK_NUMPAD0 => Some(9),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostCmd {
    DummyCancelStart,
    ReplayChord { vk: u16 },
    ReplayChordWinUp,
    AllowForeground,
    ToggleMenu,
    /// Win+S: open Start with the search box focused.
    OpenSearch,
    /// Win+R: LiteShell Run popout.
    OpenRun,
    /// Win+E: LiteShell Files browser (B4); thin explorer via «У Explorer».
    OpenExplorer,
    /// Win+A: toggle Quick Settings (volume / radios / brightness).
    ToggleQuickSettings,
    /// Win+N: system Notification Center (ReplayChord); calendar stays on clock click.
    #[allow(dead_code)]
    ToggleCalendar,
    /// Win+1 … Win+9, Win+0. Modifiers match the task-button clicks.
    ActivateTask { index: u8, mods: TaskMods },
    TaskNavigate(TaskNav),
    /// Win+Ctrl+Left/Right — previous / next LiteShell desk.
    DeskDelta { delta: i32 },
    /// Alt+Tab / Alt+Shift+Tab — open or step the window switcher.
    AltTabStep { backward: bool },
    /// First Tab of an Alt+Tab session: tap the menu-mask key while Alt is down, so the
    /// Alt key-up that ends the session does not open the menu bar of the app.
    AltMenuMask,
    /// Alt released while the switcher is open — activate selection.
    AltTabCommit,
    /// Esc while switcher open — dismiss without activating.
    AltTabCancel,
    /// Win+Tab — desks overview (replaces system Task View inject).
    OpenDesksOverview,
    /// PrtSc (fragment) / Alt+PrtSc / Win+PrtSc / Win+Shift+S (whole screen) — LiteShell
    /// owns screen capture.
    Screenshot(ShotKind),
    /// Win+arrows / Home / M — snap, maximize, minimize (Explorer's own hotkeys).
    Window(WindowKey),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyOutcome {
    pub swallow: bool,
    pub cmds: Vec<HostCmd>,
}

#[derive(Debug, Default)]
pub struct WinKeyMachine {
    lwin_held: bool,
    saw_combo: bool,
    win_replayed: bool,
    chord_queued: bool,
    /// Digit swallowed with Win, so its repeat and key-up stay swallowed.
    number_vk: Option<u16>,
    shift_bits: u8,
    ctrl_bits: u8,
    alt_bits: u8,
    task_nav: bool,
    nav_vk: Option<u16>,
    /// S swallowed with Win, so its repeat and key-up stay swallowed.
    search_vk: Option<u16>,
    /// E swallowed with Win for thin Explorer (B4).
    explorer_vk: Option<u16>,
    /// A swallowed with Win for Quick Settings.
    qs_vk: Option<u16>,
    /// N swallowed with Win for calendar.
    calendar_vk: Option<u16>,
    /// R swallowed with Win for the Run popout.
    run_vk: Option<u16>,
    /// Alt+Tab switcher session is live (Tab steps until Alt up / Esc).
    alt_tab: bool,
    /// Tab swallowed with Alt or Win, so its repeat and key-up stay swallowed.
    tab_down: bool,
    /// PrtSc swallowed, so its repeat and key-up stay swallowed.
    snap_down: bool,
    /// Arrow / Home / M swallowed with Win as a window key, so its key-up stays swallowed.
    window_vk: Option<u16>,
}

impl WinKeyMachine {
    pub fn new() -> Self {
        Self::default()
    }

    fn task_mods(&self) -> TaskMods {
        TaskMods {
            shift: self.shift_bits != 0,
            ctrl: self.ctrl_bits != 0,
            alt: self.alt_bits != 0,
        }
    }

    fn set_mod_bit(&mut self, kind: ModKind, bit: u8) {
        let bits = match kind {
            ModKind::Shift => &mut self.shift_bits,
            ModKind::Ctrl => &mut self.ctrl_bits,
            ModKind::Alt => &mut self.alt_bits,
        };
        *bits |= bit;
    }

    fn clear_mod_bit(&mut self, kind: ModKind, bit: u8) {
        let bits = match kind {
            ModKind::Shift => &mut self.shift_bits,
            ModKind::Ctrl => &mut self.ctrl_bits,
            ModKind::Alt => &mut self.alt_bits,
        };
        *bits &= !bit;
    }

    pub fn mark_chord_replayed(&mut self) {
        self.win_replayed = true;
        self.chord_queued = false;
    }

    /// The OS reports Alt released while a bit is still set here: its key-up never reached
    /// the hook (secure desktop, lock screen). Drops the bits and a live Alt+Tab session.
    pub fn alt_lost(&mut self) -> Vec<HostCmd> {
        self.alt_bits = 0;
        if std::mem::take(&mut self.alt_tab) {
            vec![HostCmd::AltTabCancel]
        } else {
            Vec::new()
        }
    }

    pub fn alt_held(&self) -> bool {
        self.alt_bits != 0
    }

    /// Shift / Ctrl are never swallowed either, so the OS state is the truth for them too:
    /// a key-up the hook missed (UAC, lock screen, a slow moment) left a bit set, and with
    /// it every Win+letter stopped being LiteShell's and was replayed to the system (the
    /// stock Quick Settings on Win+A). Drop the bits the OS says are up.
    pub fn sync_modifiers(&mut self, shift_down: bool, ctrl_down: bool) {
        if !shift_down {
            self.shift_bits = 0;
        }
        if !ctrl_down {
            self.ctrl_bits = 0;
        }
    }

    /// LiteShell replayed Win to the system and still owes it the key-up (`ReplayChordWinUp`
    /// on the Win release). `false` while nothing is owed.
    pub fn owes_win_up(&self) -> bool {
        self.win_replayed
    }

    /// Left Win is down as far as LiteShell knows (the OS never sees it — it is swallowed).
    pub fn win_held(&self) -> bool {
        self.lwin_held
    }

    /// No chord in progress — nothing held, no switcher, no key whose up is still owed.
    /// The moment to re-install the hook without splitting a key press across two hooks.
    pub fn idle(&self) -> bool {
        !self.lwin_held
            && !self.alt_tab
            && !self.tab_down
            && !self.snap_down
            && !self.win_replayed
            && self.window_vk.is_none()
            && self.shift_bits == 0
            && self.ctrl_bits == 0
            && self.alt_bits == 0
    }

    /// `injected` must already include LLKHF_INJECTED / LOWER_IL / extraInfo magic.
    pub fn on_key(&mut self, vk: u16, is_down: bool, is_up: bool, injected: bool) -> KeyOutcome {
        if injected {
            return KeyOutcome {
                swallow: false,
                cmds: Vec::new(),
            };
        }

        if vk == VK_LWIN {
            if is_down {
                let was_held = self.lwin_held;
                self.lwin_held = true;
                let cmds = vec![HostCmd::DummyCancelStart];
                if !was_held {
                    self.saw_combo = false;
                    self.win_replayed = false;
                    self.chord_queued = false;
                    self.number_vk = None;
                    self.search_vk = None;
                    self.explorer_vk = None;
                    self.qs_vk = None;
                    self.calendar_vk = None;
                    self.run_vk = None;
                }
                return KeyOutcome {
                    swallow: true,
                    cmds,
                };
            }
            if is_up {
                self.lwin_held = false;
                self.number_vk = None;
                self.search_vk = None;
                self.explorer_vk = None;
                self.qs_vk = None;
                self.calendar_vk = None;
                self.run_vk = None;
                let was_chord = self.saw_combo;
                self.saw_combo = false;
                if was_chord {
                    let mut cmds = Vec::new();
                    if self.win_replayed {
                        self.win_replayed = false;
                        cmds.push(HostCmd::ReplayChordWinUp);
                    }
                    self.chord_queued = false;
                    return KeyOutcome {
                        swallow: true,
                        cmds,
                    };
                }
                self.win_replayed = false;
                self.chord_queued = false;
                return KeyOutcome {
                    swallow: true,
                    cmds: vec![
                        HostCmd::DummyCancelStart,
                        HostCmd::AllowForeground,
                        HostCmd::ToggleMenu,
                    ],
                };
            }
            return KeyOutcome {
                swallow: true,
                cmds: Vec::new(),
            };
        }

        if let Some((kind, bit)) = mod_bit(vk) {
            if is_down {
                self.set_mod_bit(kind, bit);
                if self.lwin_held {
                    self.saw_combo = true;
                }
            } else if is_up {
                self.clear_mod_bit(kind, bit);
                // Alt released while Alt+Tab switcher is open → commit. The key-up still
                // goes to the OS: it saw the key-down, and would keep Alt held without it.
                if matches!(kind, ModKind::Alt)
                    && self.alt_bits == 0
                    && self.alt_tab
                {
                    self.alt_tab = false;
                    return KeyOutcome {
                        swallow: false,
                        cmds: vec![HostCmd::AltTabCommit],
                    };
                }
            }
            return KeyOutcome {
                swallow: false,
                cmds: Vec::new(),
            };
        }

        // Print Screen: nothing else captures in sole-shell. Swallowed down, repeat and up.
        if vk == VK_SNAPSHOT && is_up && self.snap_down {
            self.snap_down = false;
            return KeyOutcome {
                swallow: true,
                cmds: Vec::new(),
            };
        }
        if vk == VK_SNAPSHOT && is_down {
            let repeat = std::mem::replace(&mut self.snap_down, true);
            let mut cmds = Vec::new();
            if !repeat {
                let kind = if self.lwin_held {
                    self.saw_combo = true;
                    ShotKind::ScreenToFile
                } else if self.ctrl_bits != 0 {
                    ShotKind::Screen
                } else if self.alt_bits != 0 {
                    // Alt is not swallowed: without the mask its lone key-up opens the
                    // menu bar of the window being captured.
                    cmds.push(HostCmd::AltMenuMask);
                    ShotKind::Window
                } else {
                    ShotKind::Snip
                };
                cmds.push(HostCmd::Screenshot(kind));
            }
            return KeyOutcome {
                swallow: true,
                cmds,
            };
        }

        if vk == VK_TAB && is_up && self.tab_down {
            self.tab_down = false;
            return KeyOutcome {
                swallow: true,
                cmds: Vec::new(),
            };
        }

        // Alt+Tab / Alt+Shift+Tab — own switcher (swallow so OS Alt+Tab does not flash).
        // A held Tab keeps stepping, as in the system switcher.
        if vk == VK_TAB
            && is_down
            && self.alt_bits != 0
            && self.lwin_held == false
            && self.ctrl_bits == 0
        {
            let first = !self.alt_tab;
            self.alt_tab = true;
            self.tab_down = true;
            let backward = self.shift_bits != 0;
            let mut cmds = Vec::new();
            if first {
                cmds.push(HostCmd::AltMenuMask);
            }
            cmds.push(HostCmd::AltTabStep { backward });
            return KeyOutcome {
                swallow: true,
                cmds,
            };
        }

        // Esc cancels an open Alt+Tab switcher.
        if vk == VK_ESCAPE && is_down && self.alt_tab {
            self.alt_tab = false;
            return KeyOutcome {
                swallow: true,
                cmds: vec![HostCmd::AltTabCancel],
            };
        }

        // Win+Tab — desks overview (not system Task View).
        if vk == VK_TAB
            && is_down
            && self.lwin_held
            && self.ctrl_bits == 0
            && self.alt_bits == 0
            && self.shift_bits == 0
        {
            self.saw_combo = true;
            // The overview is a toggle: a held Tab must not flip it on every repeat.
            let repeat = self.tab_down;
            self.tab_down = true;
            return KeyOutcome {
                swallow: true,
                cmds: if repeat {
                    Vec::new()
                } else {
                    vec![HostCmd::OpenDesksOverview]
                },
            };
        }

        // Tab still held after its chord ended (Alt released first): no stray Tab repeats
        // into the window that was just activated.
        if vk == VK_TAB && is_down && self.tab_down {
            if self.lwin_held {
                self.saw_combo = true;
            }
            return KeyOutcome {
                swallow: true,
                cmds: Vec::new(),
            };
        }

        // Win+Shift+T is tiling (`window_key`).
        if vk == VK_T && is_down && self.lwin_held && self.shift_bits == 0 {
            self.saw_combo = true;
            self.task_nav = true;
            let repeat = self.nav_vk == Some(VK_T);
            self.nav_vk = Some(VK_T);
            return KeyOutcome {
                swallow: true,
                cmds: if repeat {
                    Vec::new()
                } else {
                    vec![HostCmd::TaskNavigate(TaskNav::Advance)]
                },
            };
        }
        if vk == VK_T && is_up && self.nav_vk == Some(VK_T) {
            self.nav_vk = None;
            return KeyOutcome {
                swallow: true,
                cmds: Vec::new(),
            };
        }

        if vk == VK_S
            && is_down
            && self.lwin_held
            && self.shift_bits == 0
            && self.ctrl_bits == 0
            && self.alt_bits == 0
        {
            self.saw_combo = true;
            self.task_nav = false;
            let repeat = self.search_vk == Some(VK_S);
            self.search_vk = Some(VK_S);
            return KeyOutcome {
                swallow: true,
                cmds: if repeat {
                    Vec::new()
                } else {
                    vec![HostCmd::OpenSearch]
                },
            };
        }
        // Win+Shift+S — whole virtual screen → clipboard (PrtSc is the fragment snip).
        // Shares `search_vk` so the S repeat / key-up stay ours.
        if vk == VK_S
            && is_down
            && self.lwin_held
            && self.shift_bits != 0
            && self.ctrl_bits == 0
            && self.alt_bits == 0
        {
            self.saw_combo = true;
            self.task_nav = false;
            let repeat = self.search_vk == Some(VK_S);
            self.search_vk = Some(VK_S);
            return KeyOutcome {
                swallow: true,
                cmds: if repeat {
                    Vec::new()
                } else {
                    vec![HostCmd::Screenshot(ShotKind::Screen)]
                },
            };
        }
        if vk == VK_S && is_up && self.search_vk == Some(VK_S) {
            self.search_vk = None;
            return KeyOutcome {
                swallow: true,
                cmds: Vec::new(),
            };
        }

        const VK_E: u16 = 0x45;
        if vk == VK_E
            && is_down
            && self.lwin_held
            && self.shift_bits == 0
            && self.ctrl_bits == 0
            && self.alt_bits == 0
        {
            self.saw_combo = true;
            let cancel_nav = self.task_nav;
            self.task_nav = false;
            let repeat = self.explorer_vk == Some(VK_E);
            self.explorer_vk = Some(VK_E);
            let mut cmds = Vec::new();
            if !repeat {
                if cancel_nav {
                    cmds.push(HostCmd::TaskNavigate(TaskNav::Cancel));
                }
                cmds.push(HostCmd::OpenExplorer);
            }
            return KeyOutcome {
                swallow: true,
                cmds,
            };
        }
        if vk == VK_E && is_up && self.explorer_vk == Some(VK_E) {
            self.explorer_vk = None;
            return KeyOutcome {
                swallow: true,
                cmds: Vec::new(),
            };
        }

        if vk == VK_A
            && is_down
            && self.lwin_held
            && self.shift_bits == 0
            && self.ctrl_bits == 0
            && self.alt_bits == 0
        {
            self.saw_combo = true;
            self.task_nav = false;
            let repeat = self.qs_vk == Some(VK_A);
            self.qs_vk = Some(VK_A);
            return KeyOutcome {
                swallow: true,
                cmds: if repeat {
                    Vec::new()
                } else {
                    vec![HostCmd::ToggleQuickSettings]
                },
            };
        }
        if vk == VK_A && is_up && self.qs_vk == Some(VK_A) {
            self.qs_vk = None;
            return KeyOutcome {
                swallow: true,
                cmds: Vec::new(),
            };
        }

        // Win+Ctrl+←/→ — virtual desks (before generic ReplayChord).
        const VK_LEFT: u16 = 0x25;
        const VK_RIGHT: u16 = 0x27;
        if is_down
            && self.lwin_held
            && self.ctrl_bits != 0
            && self.shift_bits == 0
            && self.alt_bits == 0
            && (vk == VK_LEFT || vk == VK_RIGHT)
        {
            self.saw_combo = true;
            let delta = if vk == VK_LEFT { -1 } else { 1 };
            return KeyOutcome {
                swallow: true,
                cmds: vec![HostCmd::DeskDelta { delta }],
            };
        }

        const VK_R: u16 = 0x52;
        if vk == VK_R
            && is_down
            && self.lwin_held
            && self.shift_bits == 0
            && self.ctrl_bits == 0
            && self.alt_bits == 0
        {
            self.saw_combo = true;
            let cancel_nav = self.task_nav;
            self.task_nav = false;
            let repeat = self.run_vk == Some(VK_R);
            self.run_vk = Some(VK_R);
            let mut cmds = Vec::new();
            if !repeat {
                if cancel_nav {
                    cmds.push(HostCmd::TaskNavigate(TaskNav::Cancel));
                }
                cmds.push(HostCmd::OpenRun);
            }
            return KeyOutcome {
                swallow: true,
                cmds,
            };
        }
        if vk == VK_R && is_up && self.run_vk == Some(VK_R) {
            self.run_vk = None;
            return KeyOutcome {
                swallow: true,
                cmds: Vec::new(),
            };
        }

        // Win+N falls through to ReplayChord → system Notification Center (Win11).
        // Calendar flyout: LMB / ПКМ on the clock chip.

        if let Some(index) = task_slot_from_vk(vk) {
            if is_down && self.lwin_held {
                self.task_nav = false;
                self.saw_combo = true;
                let repeat = self.number_vk == Some(vk);
                self.number_vk = Some(vk);
                let mods = self.task_mods();
                return KeyOutcome {
                    swallow: true,
                    cmds: if repeat {
                        Vec::new()
                    } else {
                        vec![HostCmd::ActivateTask { index, mods }]
                    },
                };
            }
            if is_up && self.number_vk == Some(vk) {
                self.number_vk = None;
                return KeyOutcome {
                    swallow: true,
                    cmds: Vec::new(),
                };
            }
        }

        if is_up && self.window_vk == Some(vk) {
            self.window_vk = None;
            return KeyOutcome {
                swallow: true,
                cmds: Vec::new(),
            };
        }
        // Win+arrows / Home / M — no Explorer to handle them in sole-shell. Not while Win+T
        // keyboard focus on the task buttons owns the arrows. Held arrows repeat, as Win+→
        // stepping on to the next monitor does in Windows; Home / M act once.
        if is_down && self.lwin_held && !self.task_nav && self.ctrl_bits == 0 && self.alt_bits == 0
        {
            if let Some(key) = window_key(vk, self.shift_bits != 0) {
                self.saw_combo = true;
                let repeat = self.window_vk == Some(vk);
                self.window_vk = Some(vk);
                let once = matches!(vk, VK_HOME | VK_M | VK_D | VK_I | VK_P | VK_PAUSE | VK_V | VK_T);
                return KeyOutcome {
                    swallow: true,
                    cmds: if repeat && once {
                        Vec::new()
                    } else {
                        vec![HostCmd::Window(key)]
                    },
                };
            }
        }

        let mut dropped_nav = false;
        if self.task_nav && is_down {
            let menu_key = vk == VK_APPS || (vk == VK_F10 && self.shift_bits != 0);
            if menu_key {
                self.task_nav = false;
                if self.lwin_held {
                    self.saw_combo = true;
                }
                return KeyOutcome {
                    swallow: true,
                    cmds: vec![HostCmd::TaskNavigate(TaskNav::Menu)],
                };
            }
            if let Some(nav) = task_nav_direction(vk) {
                if matches!(nav, TaskNav::Activate | TaskNav::Cancel) {
                    self.task_nav = false;
                }
                if self.lwin_held {
                    self.saw_combo = true;
                }
                return KeyOutcome {
                    swallow: true,
                    cmds: vec![HostCmd::TaskNavigate(nav)],
                };
            }
            self.task_nav = false;
            dropped_nav = true;
            if !self.lwin_held {
                return KeyOutcome {
                    swallow: false,
                    cmds: vec![HostCmd::TaskNavigate(TaskNav::Cancel)],
                };
            }
        }

        // Win+(modifiers)+A is never the system's: it opens the stock Quick Settings that
        // LiteShell's own replaces (plain Win+A is handled above).
        if is_down && self.lwin_held && vk == VK_A {
            self.saw_combo = true;
            return KeyOutcome {
                swallow: true,
                cmds: Vec::new(),
            };
        }

        if is_down && self.lwin_held {
            self.saw_combo = true;
            if !self.win_replayed && !self.chord_queued {
                self.chord_queued = true;
                let mut cmds = Vec::new();
                if dropped_nav {
                    cmds.push(HostCmd::TaskNavigate(TaskNav::Cancel));
                }
                cmds.push(HostCmd::ReplayChord { vk });
                return KeyOutcome {
                    swallow: true,
                    cmds,
                };
            }
        }

        if dropped_nav {
            return KeyOutcome {
                swallow: false,
                cmds: vec![HostCmd::TaskNavigate(TaskNav::Cancel)],
            };
        }

        KeyOutcome {
            swallow: false,
            cmds: Vec::new(),
        }
    }
}

