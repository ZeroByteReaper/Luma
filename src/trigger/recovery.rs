//! A privileged foreground can reject SendInput or prevent our key hook
//! from seeing a tap at all. Observe Start's own activation in that case,
//! without raising the integrity of Luma or any app it launches.
use super::*;
use windows::{
    core::PWSTR,
    Win32::{
        Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED},
        System::{
            SystemInformation::GetWindowsDirectoryW,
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

thread_local! {
    static WATCH: Cell<Option<Watch>> = const { Cell::new(None) };
    static PENDING: Cell<Option<Pending>> = const { Cell::new(None) };
}

#[derive(Clone, Copy)]
enum Pending {
    Tap(HWND),
    CheckSearch(HWND),
    Closing(HWND, Instant),
}

impl Pending {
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
    _: u32,
) {
    if object == 0
        && child == 0
        && !hwnd.is_invalid()
        && REPLACE.load(Ordering::Relaxed)
        && core_window(hwnd)
    {
        let _ = PostMessageW(
            Some(TARGET.get()),
            RECOVER,
            WPARAM(event as _),
            LPARAM(hwnd.0 as _),
        );
    }
}

pub(super) unsafe fn unmasked_tap() {
    // Never wait for Explorer or inspect processes from the keyboard hook.
    let _ = PostMessageW(
        Some(TARGET.get()),
        RECOVER,
        WPARAM(0),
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

unsafe fn schedule(pending: Pending, ms: u32) -> bool {
    cancel_pending();
    if SetTimer(Some(TARGET.get()), TIMER, ms, None) == 0 {
        return false;
    }
    PENDING.set(Some(pending));
    true
}

pub unsafe fn ready() -> bool {
    let Some(pending) = PENDING.get() else {
        return false;
    };
    let Some(show) = pending.decide(GetForegroundWindow(), Instant::now()) else {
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
            && dismiss(fg);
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

pub unsafe fn recover(event: u32, hwnd: HWND) -> bool {
    if !REPLACE.load(Ordering::Relaxed) || matches!(PENDING.get(), Some(Pending::Closing(..))) {
        return false;
    }
    if event == 0 {
        // A real key-up is on its way to Explorer. Give its Start notification
        // priority. If there is none (e.g. a partially sent mask), only act
        // when the user is still in the same foreground window.
        return !hwnd.is_invalid()
            && hwnd == GetForegroundWindow()
            && !schedule(Pending::Tap(hwnd), 100);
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
        schedule(Pending::CheckSearch(hwnd), 100);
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
    cloaked(hwnd) == Some(false) && dismiss(fg)
}

unsafe fn dismiss(fg: HWND) -> bool {
    // Dismiss only the verified active shell. Never toggle Start again or
    // combine Escape with a held modifier (e.g. Ctrl+Esc reopens Start).
    if [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN, VK_ESCAPE]
        .into_iter()
        .any(|key| held(key))
        || GetForegroundWindow() != fg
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
    !schedule(Pending::Closing(fg, Instant::now()), 10)
}

#[cfg(test)]
mod tests {
    use super::*;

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
