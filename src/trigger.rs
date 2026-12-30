//! Recognize Start gestures before Explorer can open its menu. The hook thread
//! does no COM or file I/O and stores no text, typed keys, or mouse history.
use super::*;
use std::{
    mem::size_of,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex, RwLock,
    },
    time::Duration,
};
use windows::Win32::System::{Threading::GetCurrentThreadId, Variant::VARIANT};

mod position;
pub mod recovery;
use position::Taskbar;
pub use position::{anchor, available, place, Anchor, Edge};

const MARK: usize = 0x4c554d413032;
static REPLACE: AtomicBool = AtomicBool::new(false);
static TASKBAR: Mutex<Option<mpsc::SyncSender<()>>> = Mutex::new(None);

#[derive(Copy, Clone, PartialEq, Eq)]
enum Chord {
    Win,
    CtrlWin,
}
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Action {
    Pass,
    Consume,
    Toggle,
    MaskWin,
    ToggleWin,
}
#[derive(Default, Copy, Clone)]
struct Modifiers {
    ctrl: bool,
    blocked: bool,
}
#[derive(Default, Copy, Clone)]
struct Gesture {
    win: Option<VIRTUAL_KEY>,
    pending: Option<Chord>,
    ctrl_esc: bool,
}
impl Gesture {
    fn missed_win_down(&self, key: VIRTUAL_KEY, down: bool) -> bool {
        !down && self.win.is_none() && matches!(key, VK_LWIN | VK_RWIN)
    }

    fn cancel(&mut self) {
        // Keep track of the held Win key. An auto-repeat after a shortcut or
        // mouse action must not start a new gesture before the real key-up.
        self.pending = None;
    }
    fn key(&mut self, key: VIRTUAL_KEY, down: bool, mods: Modifiers, replace: bool) -> Action {
        if key == VK_ESCAPE
            && (self.ctrl_esc
                || (down && replace && mods.ctrl && !mods.blocked && self.win.is_none()))
        {
            let first = !self.ctrl_esc;
            self.ctrl_esc = down;
            self.cancel();
            return if first {
                Action::Toggle
            } else {
                Action::Consume
            };
        }
        if matches!(key, VK_LWIN | VK_RWIN) {
            if down {
                if self.win.is_none() {
                    self.win = Some(key);
                    self.pending = if mods.blocked || self.ctrl_esc {
                        None
                    } else if mods.ctrl {
                        Some(Chord::CtrlWin)
                    } else {
                        Some(Chord::Win)
                    };
                } else if self.win != Some(key) {
                    self.cancel();
                }
                return Action::Pass;
            }
            if self.win == Some(key) {
                self.win = None;
                return match (self.pending.take(), replace) {
                    (Some(Chord::Win), true) | (Some(Chord::CtrlWin), false) => Action::ToggleWin,
                    (Some(Chord::CtrlWin), true) => Action::MaskWin,
                    _ => Action::Pass,
                };
            }
        }
        if matches!(key, VK_CONTROL | VK_LCONTROL | VK_RCONTROL) {
            // Ctrl may be pressed second or released first. Only decide at
            // Win-up, so Ctrl+Win+D, arrows, etc. stay Windows shortcuts.
            if down && self.pending == Some(Chord::Win) {
                self.pending = Some(Chord::CtrlWin);
            }
        } else {
            self.cancel();
        }
        Action::Pass
    }
}
thread_local! {
    static KEYS:Cell<Gesture>=Cell::new(Gesture::default());
    static TARGET:Cell<HWND>=Cell::new(HWND::default());
    static CLICK:Cell<bool>=const{Cell::new(false)};
}
static BUTTONS: RwLock<Vec<Taskbar>> = RwLock::new(Vec::new());
fn inside(r: RECT, p: POINT) -> bool {
    p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom
}
unsafe fn start_at(p: POINT) -> bool {
    let Ok(buttons) = BUTTONS.try_read() else {
        return false;
    };
    buttons.iter().any(|bar| bar.hit(p))
}
unsafe fn locate(uia: Option<&IUIAutomation>, bar: HWND) -> Option<RECT> {
    if let Ok(child) = FindWindowExW(Some(bar), None, w!("Start"), None) {
        let mut r = RECT::default();
        if IsWindowVisible(child).as_bool()
            && GetWindowRect(child, &mut r).is_ok()
            && r.right > r.left
        {
            return Some(r);
        }
    }
    let uia = uia?;
    let taskbar = uia.ElementFromHandle(bar).ok()?;
    for (prop, value) in [
        (UIA_AutomationIdPropertyId, "StartButton"),
        (UIA_ClassNamePropertyId, "StartButton"),
        (UIA_ClassNamePropertyId, "Taskbar.StartButton"),
    ] {
        let cond = uia
            .CreatePropertyCondition(prop, &VARIANT::from(value))
            .ok()?;
        if let Ok(el) = taskbar.FindFirst(TreeScope_Descendants, &cond) {
            if let Ok(r) = el.CurrentBoundingRectangle() {
                if r.right > r.left && r.bottom > r.top && r.right - r.left < 300 {
                    return Some(r);
                }
            }
        }
    }
    None
}
unsafe fn regions(uia: Option<&IUIAutomation>) -> Vec<Taskbar> {
    let mut found = vec![];
    for class in [w!("Shell_TrayWnd"), w!("Shell_SecondaryTrayWnd")] {
        let mut prev = None;
        while let Ok(bar) = FindWindowExW(None, prev, class, None) {
            prev = Some(bar);
            if let Some(region) = Taskbar::read(bar, locate(uia, bar)) {
                found.push(region);
            }
        }
    }
    found
}
unsafe fn watch_taskbar(changes: mpsc::Receiver<()>) {
    // Ctrl+Win needs the same geometry but no polling or retained COM client.
    while changes.recv().is_ok() {
        position::read_alignment();
        let initialized = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let uia = if initialized {
            CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok()
        } else {
            None
        };
        loop {
            let next = regions(uia.as_ref());
            if let Ok(mut regions) = BUTTONS.write() {
                if *regions != next {
                    *regions = next;
                    drop(regions);
                    trace(&format!("Start bounds {:?}", BUTTONS.read().ok()));
                }
            }
            if !REPLACE.load(Ordering::Relaxed) {
                break;
            }
            match changes.recv_timeout(Duration::from_secs(3)) {
                Ok(()) => position::read_alignment(),
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => (),
            }
        }
        drop(uia);
        if initialized {
            CoUninitialize();
        }
    }
}
pub fn refresh_taskbar() {
    if let Some(changes) = TASKBAR.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        // A pending refresh will read the latest mode and geometry.
        let _ = changes.try_send(());
    }
}
pub fn set_replacement(enabled: bool) {
    REPLACE.store(enabled, Ordering::Relaxed);
    recovery::set_enabled(enabled);
    refresh_taskbar();
}
unsafe fn toggle() {
    let _ = PostMessageW(Some(TARGET.get()), START, WPARAM(0), LPARAM(0));
}
unsafe fn held(v: VIRTUAL_KEY) -> bool {
    GetAsyncKeyState(v.0 as i32) < 0
}

// Unassigned key used to mask a standalone Win tap without typing text.
const MASK: u16 = 0xe8;

fn stroke(vk: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(vk),
                dwFlags: flags,
                dwExtraInfo: MARK,
                ..Default::default()
            },
        },
    }
}

unsafe extern "system" fn keyboard(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let k = &*(l.0 as *const KBDLLHOOKSTRUCT);
        if k.dwExtraInfo == MARK {
            recovery::key_input(k.time, false);
            return CallNextHookEx(None, code, w, l);
        }
        let down = matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
        let key = VIRTUAL_KEY(k.vkCode as u16);
        let mut state = KEYS.get();
        let mods = if down && matches!(key, VK_LWIN | VK_RWIN | VK_ESCAPE) {
            Modifiers {
                ctrl: held(VK_CONTROL),
                blocked: held(VK_MENU)
                    || held(VK_SHIFT)
                    || (key == VK_ESCAPE && (held(VK_LWIN) || held(VK_RWIN))),
            }
        } else {
            Modifiers::default()
        };
        let replace = REPLACE.load(Ordering::Relaxed);
        // A privileged window may hide just Win-down. A tracked release
        // after a shortcut such as Win+S is not a missed tap.
        let missed_down = state.missed_win_down(key, down);
        let action = state.key(key, down, mods, replace);
        KEYS.set(state);
        if matches!(action, Action::Toggle | Action::ToggleWin) {
            recovery::record_gesture(k.time, true);
        } else if replace {
            recovery::key_input(k.time, missed_down);
        }
        match action {
            Action::Pass => (),
            Action::Consume => return LRESULT(1),
            Action::Toggle => {
                toggle();
                return LRESULT(1);
            }
            Action::MaskWin | Action::ToggleWin => {
                // Win-down reached Windows so combinations remain native. Mask the
                // shell menu and replace Win-up once. If injection fails, pass
                // through the original release so the modifier is never stuck.
                let batch = [
                    stroke(MASK, KEYBD_EVENT_FLAGS(0)),
                    stroke(MASK, KEYEVENTF_KEYUP),
                    stroke(key.0, KEYEVENTF_KEYUP | KEYEVENTF_EXTENDEDKEY),
                ];
                let sent = SendInput(&batch, size_of::<INPUT>() as _);
                if sent == batch.len() as u32 {
                    if action == Action::ToggleWin {
                        toggle();
                    }
                    return LRESULT(1);
                }
                // An elevated foreground can reject the mask. Win-down has
                // already passed, so let the physical release reach Windows.
                // Only recover in replacement mode. Ctrl+Win in coexistence
                // mode must not start watching or dismissing the system menu.
                if action == Action::ToggleWin && REPLACE.load(Ordering::Relaxed) {
                    recovery::unmasked_tap();
                }
            }
        }
    }
    CallNextHookEx(None, code, w, l)
}
unsafe extern "system" fn mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // The hook supplies a valid MSLLHOOKSTRUCT for this call only.
        let pointer = &*(l.0 as *const MSLLHOOKSTRUCT);
        match w.0 as u32 {
            WM_MOUSEMOVE if REPLACE.load(Ordering::Relaxed) => {
                recovery::pointer_moved(pointer.time)
            }
            WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN | WM_MOUSEWHEEL
            | WM_MOUSEHWHEEL => {
                let mut keys = KEYS.get();
                keys.cancel();
                KEYS.set(keys);
                if REPLACE.load(Ordering::Relaxed) {
                    let start = w.0 as u32 == WM_LBUTTONDOWN && start_at(pointer.pt);
                    recovery::record_gesture(pointer.time, start);
                    if start {
                        CLICK.set(true);
                        toggle();
                        return LRESULT(1);
                    }
                }
            }
            WM_LBUTTONUP if CLICK.replace(false) => return LRESULT(1),
            WM_LBUTTONUP | WM_RBUTTONUP | WM_MBUTTONUP | WM_XBUTTONUP
                if REPLACE.load(Ordering::Relaxed) =>
            {
                recovery::record_gesture(pointer.time, false);
            }
            _ => {}
        }
    }
    CallNextHookEx(None, code, w, l)
}
pub struct Hooks(u32);
impl Drop for Hooks {
    fn drop(&mut self) {
        TASKBAR.lock().unwrap_or_else(|e| e.into_inner()).take();
        REPLACE.store(false, Ordering::Relaxed);
        recovery::set_enabled(false);
        TARGET.set(HWND::default());
        unsafe {
            let _ = PostThreadMessageW(self.0, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    }
}
pub fn install(hwnd: HWND, replace: bool) -> Option<Hooks> {
    let raw = hwnd.0 as usize;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || unsafe {
        TARGET.set(HWND(raw as _));
        let mut msg = MSG::default();
        let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);
        let module = GetModuleHandleW(None).ok().map(|m| HINSTANCE(m.0));
        let keyboard = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard), module, 0);
        let mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), module, 0);
        if keyboard.is_ok() && mouse.is_ok() && tx.send(GetCurrentThreadId()).is_ok() {
            while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                DispatchMessageW(&msg);
            }
        }
        if let Ok(h) = keyboard {
            let _ = UnhookWindowsHookEx(h);
        }
        if let Ok(h) = mouse {
            let _ = UnhookWindowsHookEx(h);
        }
    });
    let id = rx.recv().ok()?;
    // WinEvents belong to this UI thread, separate from the input hooks.
    TARGET.set(hwnd);
    let (changes, notifications) = mpsc::sync_channel(1);
    *TASKBAR.lock().unwrap_or_else(|e| e.into_inner()) = Some(changes);
    std::thread::spawn(move || unsafe { watch_taskbar(notifications) });
    set_replacement(replace);
    Some(Hooks(id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use Action::*;
    const PLAIN: Modifiers = Modifiers {
        ctrl: false,
        blocked: false,
    };
    const CTRL: Modifiers = Modifiers {
        ctrl: true,
        blocked: false,
    };

    #[test]
    fn tap_and_chords() {
        for replace in [true, false] {
            for win in [VK_LWIN, VK_RWIN] {
                let mut s = Gesture::default();
                assert_eq!(s.key(win, true, PLAIN, replace), Pass);
                assert_eq!(s.key(win, true, PLAIN, replace), Pass);
                assert_eq!(
                    s.key(win, false, PLAIN, replace),
                    if replace { ToggleWin } else { Pass }
                );
                assert_eq!(s.key(win, false, PLAIN, replace), Pass);
                for ctrl in [true, false] {
                    let mods = Modifiers {
                        ctrl,
                        blocked: true,
                    };
                    assert_eq!(s.key(win, true, mods, replace), Pass);
                    assert_eq!(s.key(win, false, PLAIN, replace), Pass);
                }
            }
        }
    }

    #[test]
    fn ctrl_win_has_one_exclusive_action_for_either_press_and_release_order() {
        for win in [VK_LWIN, VK_RWIN] {
            for ctrl in [VK_LCONTROL, VK_RCONTROL, VK_CONTROL] {
                for replace in [true, false] {
                    for ctrl_first in [true, false] {
                        for ctrl_up_first in [true, false] {
                            let mut s = Gesture::default();
                            let down = if ctrl_first { [ctrl, win] } else { [win, ctrl] };
                            for k in down {
                                let mods = if ctrl_first && k == win { CTRL } else { PLAIN };
                                assert_eq!(s.key(k, true, mods, replace), Pass);
                            }
                            assert_eq!(s.key(win, true, CTRL, replace), Pass);
                            let up = if ctrl_up_first {
                                [ctrl, win]
                            } else {
                                [win, ctrl]
                            };
                            for k in up {
                                let expected = if k == ctrl {
                                    Pass
                                } else if replace {
                                    MaskWin
                                } else {
                                    ToggleWin
                                };
                                assert_eq!(s.key(k, false, PLAIN, replace), expected);
                            }
                            assert_eq!(s.key(win, false, PLAIN, replace), Pass);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn only_an_unpaired_win_release_can_be_a_missed_tap() {
        for win in [VK_LWIN, VK_RWIN] {
            let mut s = Gesture::default();
            assert!(s.missed_win_down(win, false));
            assert!(!s.missed_win_down(VK_RETURN, false));
            assert!(!s.missed_win_down(win, true));
            for (key, down) in [(win, true), (VK_S, true), (VK_S, false), (win, false)] {
                assert!(!s.missed_win_down(key, down));
                assert_eq!(s.key(key, down, PLAIN, true), Pass);
            }
        }
    }

    #[test]
    fn third_keys_and_mouse_cancel_even_if_win_repeats() {
        for replace in [true, false] {
            for mods in [PLAIN, CTRL] {
                for k in [
                    VK_E, VK_D, VK_L, VK_R, VK_S, VK_TAB, VK_SHIFT, VK_LEFT, VK_RIGHT, VK_ESCAPE,
                ] {
                    let mut s = Gesture::default();
                    assert_eq!(s.key(VK_LWIN, true, mods, replace), Pass);
                    assert_eq!(s.key(k, true, mods, replace), Pass);
                    assert_eq!(s.key(k, false, mods, replace), Pass);
                    assert_eq!(s.key(VK_LWIN, true, mods, replace), Pass);
                    assert_eq!(s.key(VK_LWIN, false, mods, replace), Pass);
                }
                let mut s = Gesture::default();
                s.key(VK_RWIN, true, mods, replace);
                s.cancel();
                assert_eq!(s.key(VK_RWIN, true, mods, replace), Pass);
                assert_eq!(s.key(VK_RWIN, false, mods, replace), Pass);
            }
        }
    }

    #[test]
    fn ctrl_escape_only_replaces_native_start_and_does_not_repeat() {
        let mut s = Gesture::default();
        assert_eq!(s.key(VK_ESCAPE, true, CTRL, false), Pass);
        assert_eq!(s.key(VK_ESCAPE, false, CTRL, false), Pass);
        assert_eq!(s.key(VK_ESCAPE, true, CTRL, true), Toggle);
        assert_eq!(s.key(VK_ESCAPE, true, CTRL, true), Consume);
        assert_eq!(s.key(VK_ESCAPE, false, PLAIN, false), Consume);
        assert_eq!(s.key(VK_ESCAPE, true, PLAIN, true), Pass);
    }
    #[test]
    fn taskbar_edges() {
        let r = RECT {
            left: 12,
            top: 1032,
            right: 60,
            bottom: 1080,
        };
        assert!(inside(r, POINT { x: 31, y: 1050 }));
        assert!(!inside(r, POINT { x: 60, y: 1046 }));
        assert!(!inside(r, POINT { x: 12, y: 1031 }));
    }
}
