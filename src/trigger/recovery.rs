//! A privileged foreground can reject SendInput or prevent our key hook
//! from seeing a tap at all. Observe Start's own activation in that case,
//! without raising the integrity of Luma or any app it launches.
use super::*;
use std::sync::atomic::{AtomicU32, AtomicU64};
use windows::{
    core::PWSTR,
    Win32::{
        Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED},
        System::{
            SystemInformation::{GetTickCount, GetWindowsDirectoryW},
            Threading::{
                OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
                PROCESS_QUERY_LIMITED_INFORMATION,
            },
        },
    },
};

pub const RECOVER: u32 = WM_APP + 11;
pub const TIMER: usize = 16;
// An animated SearchHost can own input for ~180 ms after dismissal.
// Stop as soon as focus returns. Never delay the ordinary Win hook.
const HANDOFF_LIMIT: Duration = Duration::from_millis(400);

// An installer or desktop widget can return focus to the shell without a
// Start request. Keep only timestamps and a gesture generation, which
// changes even for two inputs in the same tick.
static LAST_GESTURE: AtomicU64 = AtomicU64::new(0);
static INPUTS: ObservedInput = ObservedInput {
    other: AtomicU32::new(0),
    win_up: AtomicU64::new(0),
};
const FOCUS_GRACE_MS: i32 = 500;

#[derive(Default)]
struct ObservedInput {
    other: AtomicU32,
    win_up: AtomicU64,
}

impl ObservedInput {
    fn key(&self, time: u32, unpaired: Option<GestureStamp>) {
        if let Some(gesture) = unpaired {
            // Bind the release to this gesture so a click or mode change
            // invalidates it even when the two timestamps are identical.
            let stamp = (u64::from(gesture.generation()) << 32) | u64::from(time);
            self.win_up.store(stamp, Ordering::Relaxed);
        } else {
            self.win_up.store(0, Ordering::Relaxed);
            self.other.store(time, Ordering::Relaxed);
        }
    }

    fn pointer_moved(&self, time: u32) {
        self.other.store(time, Ordering::Relaxed);
    }

    fn possible_tap(&self, gesture: GestureStamp, event: u32, last: u32) -> Option<u32> {
        if last != self.other.load(Ordering::Relaxed) {
            return Some(last);
        }
        // Motion can replace Win-up in GetLastInputInfo before Start appears.
        // Only a fresh uncloak may use the saved release, never focus alone.
        let release = GestureStamp(self.win_up.load(Ordering::Relaxed));
        (event == EVENT_OBJECT_UNCLOAKED
            && release.0 != 0
            && release.generation() == gesture.generation()
            && last.wrapping_sub(release.0 as u32) < FOCUS_GRACE_MS as u32)
            .then_some(release.0 as u32)
    }
}

#[derive(Clone, Copy)]
struct GestureStamp(u64);

impl GestureStamp {
    fn current() -> Self {
        Self(LAST_GESTURE.load(Ordering::Relaxed))
    }

    fn generation(self) -> u32 {
        (self.0 >> 32) as u32
    }

    fn next(self, time: u32, start: bool) -> Self {
        // Even generations mark explicit Start gestures.
        let generation = (self.generation() & !1).wrapping_add(2) | u32::from(!start);
        Self((u64::from(generation) << 32) | u64::from(time))
    }

    fn accepts(self, event: u32, time: u32, possible_tap: impl FnOnce() -> Option<u32>) -> bool {
        // WinEvent callbacks may arrive out of order relative to input hooks.
        // Compare DWORD times modulo wrap, before any UI-thread work.
        let age = time.wrapping_sub(self.0 as u32) as i32;
        if age < 0 {
            return false;
        }
        if age < FOCUS_GRACE_MS {
            if self.generation() & 1 == 0 {
                return true;
            }
            // Right after an outside click, focus alone is ambiguous even
            // with new input. Require Start to actually become visible.
            if event != EVENT_OBJECT_UNCLOAKED {
                return false;
            }
        }
        // An elevated app can hide a Win tap from the hook. Require fresh
        // input after the recorded gesture and no later than the shell event.
        // Waiting out the grace period alone must never authorize recovery.
        possible_tap().is_some_and(|tap| {
            let lag = time.wrapping_sub(tap) as i32;
            (0..FOCUS_GRACE_MS).contains(&lag) && lag < age
        })
    }

    // Luma targets Windows x64. Carry the generation with the event across
    // PostMessage so a click can cancel it before the UI thread handles it.
    fn message(self, event: u32) -> WPARAM {
        WPARAM(((u64::from(self.generation()) << 32) | u64::from(event)) as usize)
    }

    fn unpack(self, message: WPARAM) -> Option<u32> {
        (self.generation() == ((message.0 as u64) >> 32) as u32).then_some(message.0 as u32)
    }
}

pub(super) fn record_gesture(time: u32, start: bool) {
    // The UI thread can also invalidate outstanding notices on a mode change.
    let _ = LAST_GESTURE.try_update(Ordering::Relaxed, Ordering::Relaxed, |old| {
        Some(GestureStamp(old).next(time, start).0)
    });
}

pub(super) fn key_input(time: u32, missed_down: bool) {
    INPUTS.key(time, missed_down.then(GestureStamp::current));
}

pub(super) fn pointer_moved(time: u32) {
    INPUTS.pointer_moved(time);
}

fn last_input_time() -> Option<u32> {
    let mut input = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    // GetLastInputInfo writes only to this stack value for the duration of the call.
    unsafe {
        GetLastInputInfo(&mut input)
            .as_bool()
            .then_some(input.dwTime)
    }
}

thread_local! {
    static WATCH: Cell<Option<Watch>> = const { Cell::new(None) };
    static PENDING: Cell<Option<(Pending, u32)>> = const { Cell::new(None) };
}

#[derive(Clone, Copy)]
enum Pending {
    Tap(HWND),
    CheckSearch(HWND),
    Closing(HWND, Instant),
}

impl Pending {
    fn for_input(
        self,
        generation: u32,
        current: GestureStamp,
        foreground: HWND,
        now: Instant,
    ) -> Option<bool> {
        if generation != current.generation() {
            return Some(false);
        }
        self.decide(foreground, now)
    }

    // None keeps the short timer running until Explorer releases focus.
    fn decide(self, foreground: HWND, now: Instant) -> Option<bool> {
        match self {
            Self::Tap(owner) | Self::CheckSearch(owner) => Some(owner == foreground),
            Self::Closing(owner, since)
                if (foreground == owner || foreground.is_invalid())
                    && now.duration_since(since) < HANDOFF_LIMIT =>
            {
                None
            }
            Self::Closing(..) => Some(true),
        }
    }
}

struct Watch([HWINEVENTHOOK; 2]);

impl Drop for Watch {
    fn drop(&mut self) {
        // Out-of-context hooks must be removed by their installing thread.
        for hook in self.0 {
            if !hook.is_invalid() {
                unsafe {
                    let _ = UnhookWinEvent(hook);
                }
            }
        }
    }
}

pub(super) fn set_enabled(on: bool) {
    cancel_pending();
    // Invalidate queued notices without manufacturing a Start gesture.
    record_gesture(unsafe { GetTickCount() }, false);
    WATCH.set(None);
    if on && !TARGET.get().is_invalid() {
        let hooks = [EVENT_SYSTEM_FOREGROUND, EVENT_OBJECT_UNCLOAKED].map(|event| unsafe {
            SetWinEventHook(
                event,
                event,
                None,
                Some(notify),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            )
        });
        if hooks.iter().any(HWINEVENTHOOK::is_invalid) {
            trace("Start event fallback unavailable");
        }
        WATCH.set(Some(Watch(hooks)));
    }
}

unsafe fn core_window(hwnd: HWND) -> bool {
    let mut class = [0; 48];
    let n = GetClassNameW(hwnd, &mut class);
    n > 0
        && class[..n as usize]
            .iter()
            .copied()
            .eq("Windows.UI.Core.CoreWindow".encode_utf16())
}

unsafe extern "system" fn notify(
    _: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    object: i32,
    child: i32,
    _: u32,
    time: u32,
) {
    let input = GestureStamp::current();
    if object == 0
        && child == 0
        && !hwnd.is_invalid()
        && REPLACE.load(Ordering::Relaxed)
        && core_window(hwnd)
        && input.accepts(event, time, || {
            INPUTS.possible_tap(input, event, last_input_time()?)
        })
    {
        let _ = PostMessageW(
            Some(TARGET.get()),
            RECOVER,
            input.message(event),
            LPARAM(hwnd.0 as _),
        );
    }
}

pub(super) unsafe fn unmasked_tap() {
    // Never wait for Explorer or inspect processes from the keyboard hook.
    let _ = PostMessageW(
        Some(TARGET.get()),
        RECOVER,
        GestureStamp::current().message(0),
        LPARAM(GetForegroundWindow().0 as _),
    );
}

pub fn cancel_pending() {
    if PENDING.take().is_some() {
        unsafe {
            let _ = KillTimer(Some(TARGET.get()), TIMER);
        }
    }
}

unsafe fn schedule(pending: Pending, ms: u32, generation: u32) -> bool {
    cancel_pending();
    if SetTimer(Some(TARGET.get()), TIMER, ms, None) == 0 {
        return false;
    }
    PENDING.set(Some((pending, generation)));
    true
}

pub unsafe fn ready() -> bool {
    let Some((pending, generation)) = PENDING.get() else {
        return false;
    };
    let Some(show) = pending.for_input(
        generation,
        GestureStamp::current(),
        GetForegroundWindow(),
        Instant::now(),
    ) else {
        return false;
    };
    cancel_pending();
    if !show || !REPLACE.load(Ordering::Relaxed) {
        return false;
    }
    if let Pending::CheckSearch(fg) = pending {
        return shell(fg) == Shell::Search
            && cloaked(fg) == Some(true)
            && visible_start()
            && dismiss(fg, generation);
    }
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shell {
    Start,
    Search,
    Other,
}

fn identify(windows: &str, path: &str) -> Shell {
    let Some(dir) = path.get(..windows.len()) else {
        return Shell::Other;
    };
    if windows.is_empty() || !dir.eq_ignore_ascii_case(windows) {
        return Shell::Other;
    }
    let suffix = &path[windows.len()..];
    if suffix.eq_ignore_ascii_case(r"\SystemApps\Microsoft.Windows.StartMenuExperienceHost_cw5n1h2txyewy\StartMenuExperienceHost.exe") {
        Shell::Start
    } else if suffix.eq_ignore_ascii_case(r"\SystemApps\MicrosoftWindows.Client.CBS_cw5n1h2txyewy\SearchHost.exe") {
        Shell::Search
    } else {
        Shell::Other
    }
}

unsafe fn shell(hwnd: HWND) -> Shell {
    if !core_window(hwnd) {
        return Shell::Other;
    }
    let mut pid = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
        return Shell::Other;
    };
    let mut path = [0; 512];
    let mut n = path.len() as u32;
    let result =
        QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut n);
    let _ = CloseHandle(handle);
    if result.is_err() {
        return Shell::Other;
    }
    let mut dir = [0; 260];
    let size = GetWindowsDirectoryW(Some(&mut dir)) as usize;
    if size >= dir.len() {
        return Shell::Other;
    }
    identify(
        &String::from_utf16_lossy(&dir[..size]),
        &String::from_utf16_lossy(&path[..n as usize]),
    )
}

fn matches_start(event: u32, source: Shell, foreground: Shell, same: bool) -> bool {
    // On Windows 11 SearchHost may own focus while Start is displayed.
    // Search alone (Win+S) must never count as a request for Luma.
    source == Shell::Start
        && match event {
            EVENT_SYSTEM_FOREGROUND => same,
            EVENT_OBJECT_UNCLOAKED => same || foreground == Shell::Search,
            _ => false,
        }
}

unsafe fn cloaked(hwnd: HWND) -> Option<bool> {
    let mut value = 0u32;
    DwmGetWindowAttribute(
        hwnd,
        DWMWA_CLOAKED,
        std::ptr::addr_of_mut!(value).cast(),
        size_of::<u32>() as u32,
    )
    .ok()
    .map(|()| value != 0)
}

unsafe fn visible_start() -> bool {
    let mut after = None;
    while let Ok(window) = FindWindowExW(None, after, w!("Windows.UI.Core.CoreWindow"), None) {
        if IsWindowVisible(window).as_bool()
            && cloaked(window) == Some(false)
            && shell(window) == Shell::Start
        {
            return true;
        }
        after = Some(window);
    }
    false
}

pub unsafe fn recover(message: WPARAM, hwnd: HWND) -> bool {
    let input = GestureStamp::current();
    let Some(event) = input.unpack(message) else {
        return false;
    };
    let generation = input.generation();
    if !REPLACE.load(Ordering::Relaxed)
        || matches!(PENDING.get(), Some((Pending::Closing(..), g)) if g == generation)
    {
        return false;
    }
    if event == 0 {
        // A real key-up is on its way to Explorer. Give its Start notification
        // priority. If there is none (e.g. a partially sent mask), only act
        // when the user is still in the same foreground window.
        return !hwnd.is_invalid()
            && hwnd == GetForegroundWindow()
            && !schedule(Pending::Tap(hwnd), 100, generation);
    }
    if hwnd.is_invalid() || !IsWindowVisible(hwnd).as_bool() {
        return false;
    }
    let fg = GetForegroundWindow();
    let source = shell(hwnd);
    // Some shell sessions leave Start uncloaked between activations. If a
    // hidden SearchHost received focus, give real Windows Search time to
    // become visible. A fresh Start uncloak supersedes this one-shot check.
    if source == Shell::Search
        && event == EVENT_SYSTEM_FOREGROUND
        && hwnd == fg
        && cloaked(hwnd) == Some(true)
        && visible_start()
    {
        schedule(Pending::CheckSearch(hwnd), 100, generation);
        return false;
    }
    if source != Shell::Start {
        return false;
    }
    let foreground = if fg == hwnd { source } else { shell(fg) };
    if !matches_start(event, source, foreground, fg == hwnd) {
        return false;
    }
    // Ignore delayed notifications after Start was dismissed or Alt+Tab
    // moved the user elsewhere. Foreground can precede uncloaking.
    cloaked(hwnd) == Some(false) && dismiss(fg, generation)
}

unsafe fn dismiss(fg: HWND, generation: u32) -> bool {
    // Dismiss only the verified active shell. Never toggle Start again or
    // combine Escape with a held modifier (e.g. Ctrl+Esc reopens Start).
    if [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN, VK_ESCAPE]
        .into_iter()
        .any(|key| held(key))
        || GetForegroundWindow() != fg
        || generation != GestureStamp::current().generation()
    {
        return false;
    }
    let escape = [
        stroke(VK_ESCAPE.0, KEYBD_EVENT_FLAGS(0)),
        stroke(VK_ESCAPE.0, KEYEVENTF_KEYUP),
    ];
    if SendInput(&escape, size_of::<INPUT>() as _) != escape.len() as u32 {
        return false;
    }
    !schedule(Pending::Closing(fg, Instant::now()), 10, generation)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_unpin_does_not_turn_shell_focus_into_start() {
        let click = GestureStamp(0).next(10_000, false);
        // Neither an already-uncloaked Start nor a hidden SearchHost
        // returning to the foreground proves the user requested Start.
        for time in [9_990, 10_000, 10_100, 10_400] {
            assert!(!click.accepts(EVENT_SYSTEM_FOREGROUND, time, || Some(time)));
            assert!(!click.accepts(EVENT_OBJECT_UNCLOAKED, time, || Some(10_000)));
        }
        let inputs = ObservedInput::default();
        inputs.pointer_moved(10_080);
        assert!(!click.accepts(EVENT_OBJECT_UNCLOAKED, 10_100, || {
            inputs.possible_tap(click, EVENT_OBJECT_UNCLOAKED, 10_080)
        }));
        assert!(!click.accepts(EVENT_OBJECT_UNCLOAKED, 10_100, || Some(10_200)));
        assert!(!click.accepts(EVENT_OBJECT_UNCLOAKED, 10_100, || None));
        assert!(click.accepts(EVENT_OBJECT_UNCLOAKED, 10_100, || Some(10_080)));
        assert!(!click.accepts(EVENT_SYSTEM_FOREGROUND, 10_500, || None));
        // A real gesture, even in the very same tick, needs no grace period.
        let start = click.next(10_000, true);
        assert!(start.accepts(EVENT_SYSTEM_FOREGROUND, 10_000, || None));
        assert!(!start.accepts(EVENT_SYSTEM_FOREGROUND, 9_990, || None));
        assert_eq!(start.unpack(start.message(0)), Some(0));
    }

    #[test]
    fn unpaired_win_release_survives_pointer_motion_until_start_uncloaks() {
        let click = GestureStamp(0).next(9_000, false);
        let mut keys = Gesture::default();
        let missed_down = keys.missed_win_down(VK_LWIN, false);
        assert_eq!(
            keys.key(VK_LWIN, false, Modifiers::default(), true),
            Action::Pass
        );
        let inputs = ObservedInput::default();
        inputs.key(10_000, missed_down.then_some(click));
        inputs.pointer_moved(10_016);
        let accepts =
            |event, time| click.accepts(event, time, || inputs.possible_tap(click, event, 10_016));
        assert!(accepts(EVENT_OBJECT_UNCLOAKED, 10_050));
        assert!(!accepts(EVENT_SYSTEM_FOREGROUND, 10_050));
        assert!(!accepts(EVENT_OBJECT_UNCLOAKED, 9_999));
        assert!(accepts(EVENT_OBJECT_UNCLOAKED, 10_499));
        assert!(!accepts(EVENT_OBJECT_UNCLOAKED, 10_500));
    }

    #[test]
    fn new_gestures_and_keys_invalidate_an_unpaired_release_across_tick_wrap() {
        let inputs = ObservedInput::default();
        let click = GestureStamp(0).next(u32::MAX - 100, false);
        inputs.key(u32::MAX - 10, Some(click));
        inputs.pointer_moved(5);
        let tap = |stamp| inputs.possible_tap(stamp, EVENT_OBJECT_UNCLOAKED, 5);
        assert!(click.accepts(EVENT_OBJECT_UNCLOAKED, 39, || tap(click)));
        // Both an outside click and a mode change advance the generation.
        assert_eq!(tap(click.next(u32::MAX - 10, false)), None);
        inputs.key(8, None);
        inputs.pointer_moved(12);
        assert_eq!(inputs.possible_tap(click, EVENT_OBJECT_UNCLOAKED, 12), None);
    }

    #[test]
    fn delayed_installer_focus_cannot_reuse_an_old_click_or_start_tap() {
        for start in [false, true] {
            let input = GestureStamp(0).next(10_000, start);
            for event in [EVENT_SYSTEM_FOREGROUND, EVENT_OBJECT_UNCLOAKED] {
                assert!(!input.accepts(event, 10_500, || Some(10_000)));
                assert!(!input.accepts(event, 18_500, || None));
                assert!(!input.accepts(event, 18_500, || Some(18_000)));
                let inputs = ObservedInput::default();
                inputs.key(18_450, None);
                assert!(!input.accepts(event, 18_500, || inputs.possible_tap(input, event, 18_450)));
                assert!(!input.accepts(event, 18_500, || Some(18_510)));
                // A privileged foreground can still hide a new Win tap from the hook.
                assert!(input.accepts(event, 18_500, || Some(18_001)));
                assert!(input.accepts(event, 18_500, || Some(18_500)));
            }
        }
    }

    #[test]
    fn outside_click_invalidates_queued_recovery_even_within_one_tick() {
        let start = GestureStamp(0).next(42, true);
        let click = start.next(42, false);
        let release = click.next(42, false);
        for event in [0, EVENT_SYSTEM_FOREGROUND, EVENT_OBJECT_UNCLOAKED] {
            assert_eq!(start.unpack(start.message(event)), Some(event));
            assert_eq!(click.unpack(start.message(event)), None);
            assert_eq!(release.unpack(click.message(event)), None);
            assert_eq!(release.next(42, true).unpack(start.message(event)), None);
        }
    }

    #[test]
    fn desktop_click_guard_survives_tick_wrap() {
        let click = GestureStamp(0).next(u32::MAX - 20, false);
        assert!(!click.accepts(EVENT_SYSTEM_FOREGROUND, 12, || None));
        assert!(click.accepts(EVENT_OBJECT_UNCLOAKED, 12, || Some(5)));
        assert!(!click.accepts(EVENT_SYSTEM_FOREGROUND, 500, || None));
        assert!(click.accepts(EVENT_SYSTEM_FOREGROUND, 500, || Some(490)));
        assert!(!GestureStamp(0)
            .next(0, false)
            .accepts(EVENT_SYSTEM_FOREGROUND, 1, || None));
    }

    #[test]
    fn new_click_cancels_all_delayed_actions_including_handoff_timeout() {
        let before = GestureStamp(0).next(50, true);
        let after = before.next(150, false);
        let owner = HWND(1usize as _);
        let now = Instant::now();
        for pending in [
            Pending::Tap(owner),
            Pending::CheckSearch(owner),
            Pending::Closing(owner, now),
        ] {
            let due = now + HANDOFF_LIMIT;
            assert_eq!(
                pending.for_input(before.generation(), before, owner, due),
                Some(true)
            );
            assert_eq!(
                pending.for_input(before.generation(), after, owner, due),
                Some(false)
            );
            assert_eq!(
                pending.for_input(before.generation(), after, HWND(2usize as _), now),
                Some(false)
            );
        }
    }

    #[test]
    fn failed_mask_expires_on_focus_change_and_shell_handoff_is_bounded() {
        let owner = HWND(1usize as _);
        let shell = HWND(2usize as _);
        let now = Instant::now();
        let tap = Pending::Tap(owner);
        assert_eq!(tap.decide(owner, now), Some(true));
        assert_eq!(tap.decide(shell, now), Some(false));
        let closing = Pending::Closing(shell, now);
        assert_eq!(closing.decide(shell, now), None);
        assert_eq!(closing.decide(HWND::default(), now), None);
        assert_eq!(closing.decide(owner, now), Some(true));
        assert_eq!(
            closing.decide(shell, now + Duration::from_millis(160)),
            None
        );
        assert_eq!(closing.decide(shell, now + HANDOFF_LIMIT), Some(true));
        let search = Pending::CheckSearch(shell);
        assert_eq!(search.decide(owner, now), Some(false));
    }

    #[test]
    fn only_the_system_start_window_can_request_recovery() {
        let dir = r"C:\Windows";
        let start = r"C:\WINDOWS\SystemApps\Microsoft.Windows.StartMenuExperienceHost_cw5n1h2txyewy\StartMenuExperienceHost.exe";
        let search =
            r"C:\Windows\SystemApps\MicrosoftWindows.Client.CBS_cw5n1h2txyewy\SearchHost.exe";
        assert_eq!(identify(dir, start), Shell::Start);
        assert_eq!(identify(dir, search), Shell::Search);
        for bad in [
            "",
            r"C:\Downloads\StartMenuExperienceHost.exe",
            r"D:\Windows\StartMenuExperienceHost.exe",
            "开始",
        ] {
            assert_eq!(identify(dir, bad), Shell::Other);
        }
        assert_eq!(identify(r"D:\Windows", start), Shell::Other);
    }

    #[test]
    fn search_alone_or_a_stale_activation_does_not_open_luma() {
        use Shell::*;
        assert!(matches_start(EVENT_SYSTEM_FOREGROUND, Start, Start, true));
        assert!(matches_start(EVENT_OBJECT_UNCLOAKED, Start, Search, false));
        assert!(!matches_start(
            EVENT_SYSTEM_FOREGROUND,
            Start,
            Search,
            false
        ));
        assert!(!matches_start(EVENT_OBJECT_UNCLOAKED, Start, Other, false));
        for event in [EVENT_SYSTEM_FOREGROUND, EVENT_OBJECT_UNCLOAKED] {
            assert!(!matches_start(event, Search, Search, true));
            assert!(!matches_start(event, Other, Search, false));
        }
    }
}
