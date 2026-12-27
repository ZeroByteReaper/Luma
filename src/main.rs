#![windows_subsystem = "windows"]
mod arke;
mod backdrop;
mod board;
mod catalog;
mod clock;
mod draw;
mod effects;
mod events;
mod gaussian;
mod genie;
mod guide;
mod i18n;
mod input;
mod layout;
mod list;
mod panel;
mod pop;
mod power;
mod recent;
mod search;
mod startup;
mod trigger;
mod ui;
mod update;
mod watch;

use i18n::messages as msg;
use search::App;
use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    sync::mpsc,
    time::Instant,
};
use ui::{Pop, Ui};
use windows::Win32::{Graphics::Gdi::ScreenToClient, UI::Controls::WM_MOUSELEAVE};
use windows::{
    core::{w, HSTRING, PCWSTR},
    Win32::{
        Foundation::*,
        System::{Com::*, LibraryLoader::*},
        UI::{Accessibility::*, HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};

fn trace(s: &str) {
    if std::env::args().any(|a| a == "--diagnose") {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(data().join("debug.txt"))
        {
            let _ = writeln!(f, "{s}");
        }
    }
}
const CLASS: PCWSTR = w!("LumaStart.NativePanel.01");
// Win32 integer resource identifier for the ICON entry in luma.rc.
const APP_ICON: PCWSTR = PCWSTR(101u16 as _);
const SHOW: u32 = WM_APP + 1;
const INDEX: u32 = WM_APP + 2;
const START: u32 = WM_APP + 3;
const CHANGED: u32 = WM_APP + 4;
const SHELL_CHANGED: u32 = WM_APP + 5;
const GUIDE: u32 = WM_APP + 6;
const CHANGE_TIMER: usize = 11;
const SETTLE_TIMER: usize = 12;
const GUIDE_FRAME: usize = 13;
type AnyResult<T> = std::result::Result<T, Box<dyn std::error::Error>>;
thread_local! {
    static HOST:RefCell<Option<Host>>=const{RefCell::new(None)};
    static ACTIVE:Cell<bool>=const{Cell::new(false)};
}
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
enum Scan {
    #[default]
    Initial,
    Automatic,
    Manual,
}

#[derive(Default)]
struct Model {
    apps: Vec<App>,
    pins: Vec<String>,
    groups: Vec<layout::Group>,
    rx: Option<mpsc::Receiver<Vec<App>>>,
    checked: Option<std::time::Instant>,
    mode: Scan,
    queued: Option<Scan>,
    recent: Vec<usize>,
}
fn data() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("LumaStart")
}
impl Model {
    fn catch_up(&mut self, hwnd: HWND) {
        // Recover missed notifications after e.g. sleep, without rescanning every open.
        if self.rx.is_none() && self.checked.is_none_or(|t| t.elapsed().as_secs() >= 300) {
            self.scan(hwnd, Scan::Automatic);
        }
    }
    fn scan(&mut self, hwnd: HWND, mode: Scan) {
        if self.rx.is_some() {
            // Coalesce events during enumeration. A manual request must still reload icons.
            if self.queued != Some(Scan::Manual) {
                self.queued = Some(mode);
            }
            return;
        }
        self.checked = Some(std::time::Instant::now());
        self.mode = mode;
        let cached = if mode == Scan::Automatic {
            self.apps
                .iter()
                .filter_map(|a| a.icon.as_ref().map(|i| (a.id.clone(), i.clone())))
                .collect()
        } else {
            Default::default()
        };
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        let h = hwnd.0 as usize;
        std::thread::spawn(move || {
            let apps = catalog::scan(cached)
                .map_err(|e| trace(&format!("scan {e}")))
                .unwrap_or_default();
            trace(&format!(
                "index {} icons {}",
                apps.len(),
                apps.iter().filter(|a| a.icon.is_some()).count()
            ));
            let _ = tx.send(apps);
            unsafe {
                let _ = PostMessageW(Some(HWND(h as _)), INDEX, WPARAM(0), LPARAM(0));
            }
        });
    }
    fn collect(&mut self) -> bool {
        let apps = self
            .rx
            .take()
            .and_then(|r| r.try_recv().ok())
            .unwrap_or_default();
        if apps.is_empty() {
            return self.mode == Scan::Initial;
        }
        let recent = recent::indices(&apps);
        if self.mode == Scan::Automatic
            && self.recent == recent
            && self.apps.len() == apps.len()
            && self.apps.iter().zip(&apps).all(|(a, b)| {
                a.id == b.id && a.name == b.name && a.added == b.added && a.icon == b.icon
            })
        {
            return false;
        }
        self.recent = recent;
        self.groups = layout::load(&apps);
        self.pins = layout::pinned(&self.groups);
        self.apps = apps;
        true
    }
    fn save(&mut self, groups: Vec<layout::Group>) -> bool {
        let pins = layout::pinned(&groups);
        if pins.iter().any(|id| !self.apps.iter().any(|a| a.id == *id)) || !layout::save(&groups) {
            return false;
        }
        self.pins = pins;
        self.groups = groups;
        true
    }
}
const FRAME: usize = 5;
const RELEASE: usize = 6;
const BITMAP_RELEASE_MS: u32 = 3_000;
const IDLE_RELEASE_MS: u32 = 15_000;
const CLOCK: usize = 7;
const EXPORT: usize = 8;
const BLUR: u32 = WM_APP + 7;
const REDRAW: u32 = WM_APP + 8;
const FOCUS_SEARCH: u32 = WM_APP + 9;
struct Host {
    hwnd: HWND,
    model: Model,
    updater: update::Checker,
    ui: Ui,
    draw: Option<draw::Draw>,
    text_cache: Option<draw::TextCache>,
    backend: draw::Backend,
    hidden_since: Option<Instant>,
    backdrop: backdrop::Backdrop,
    surface: Option<panel::Surface>,
    bounds: panel::Bounds,
    transition: Option<genie::Transition>,
    frame: bool,
    hover_frame: bool,
    painted: Option<[f32; 2]>,
    tracking: bool,
    export: bool,
    preview: bool,
}
impl Host {
    fn language_changed(&mut self) {
        self.ui.toast = None;
        self.painted = None;
        if std::env::var("USERNAME").is_err() {
            self.ui.user = msg::USER.get().into();
        }
        // The window procedure copies the title synchronously.
        if !self.hwnd.is_invalid() {
            unsafe {
                let _ = SetWindowTextW(self.hwnd, &HSTRING::from(msg::TITLE.get()));
            }
        }
    }

    fn select_language(&mut self, choice: Option<i18n::Language>) {
        match i18n::select(&data(), choice, self.preview) {
            Ok(true) => self.language_changed(),
            Ok(false) => (),
            Err(_) => self.ui.note(msg::LANGUAGE_FAILED.get()),
        }
    }

    fn new(hwnd: HWND) -> AnyResult<Self> {
        let prefs = effects::load();
        Ok(Self {
            hwnd,
            model: Model::default(),
            updater: update::Checker::default(),
            ui: Ui {
                prefs,
                user: std::env::var("USERNAME").unwrap_or_else(|_| msg::USER.get().into()),
                ..Ui::default()
            },
            draw: None,
            text_cache: None,
            backend: draw::Backend::default(),
            hidden_since: None,
            backdrop: backdrop::Backdrop::default(),
            surface: None,
            bounds: panel::Bounds::default(),
            transition: None,
            frame: false,
            hover_frame: false,
            painted: None,
            tracking: false,
            preview: false,
            export: std::env::args()
                .any(|a| matches!(a.as_str(), "--snapshot" | "--preview-power")),
        })
    }
    unsafe fn schedule(&mut self) {
        self.schedule_frame(false);
    }
    unsafe fn schedule_frame(&mut self, hover: bool) {
        // A queued layout/animation request always wins over pointer traffic.
        self.hover_frame = hover && (!self.frame || self.hover_frame);
        if !self.frame && IsWindowVisible(self.hwnd).as_bool() {
            self.frame = SetTimer(Some(self.hwnd), FRAME, 12, None) != 0;
        }
    }
    fn render(&mut self) -> windows::core::Result<()> {
        self.render_frame(false)
    }
    fn render_frame(&mut self, hover: bool) -> windows::core::Result<()> {
        if let Err(error) = self.paint_frame(hover) {
            // One full retry on a fresh DC target. Do not keep retrying WIC
            // every time the mouse moves on an incompatible system.
            trace(&format!(
                "render {:?} failed {error}, retry DC",
                self.backend
            ));
            self.backend = draw::Backend::Dc;
            self.release_bitmaps();
            self.paint_frame(false)?;
        }
        Ok(())
    }
    fn release_bitmaps(&mut self) {
        self.painted = None;
        if let Some(draw) = self.draw.take() {
            self.text_cache = Some(draw.into_text_cache());
        }
        self.surface = None;
    }
    fn paint_frame(&mut self, hover: bool) -> windows::core::Result<()> {
        let b = self.bounds;
        let now = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
        // Keep the whole clock tile and recent dates on the same minute, even
        // when the pointer only touches one edge of the tile.
        let minute = |t: SYSTEMTIME| [t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute];
        let mut damage = None;
        if self.draw.is_none()
            || self
                .surface
                .as_ref()
                .is_none_or(|v| v.w != b.w || v.h != b.h)
        {
            // The physical target is sized to this monitor. A new target
            // must receive a complete first frame before any hover updates.
            self.release_bitmaps();
            let surface = panel::Surface::new(b.w, b.h)?;
            self.draw = Some(draw::Draw::new(
                &surface,
                self.text_cache.take(),
                self.backend,
            )?);
            self.surface = Some(surface);
        } else if hover && self.ui.hover_only() && minute(now) == minute(self.ui.now) {
            if let Some(previous) = self.painted {
                damage = self.ui.hover_damage(previous);
                if damage.is_none() {
                    return Ok(());
                }
            }
        }
        self.ui.now = now;
        self.painted = None;
        let target = self.surface.as_mut().unwrap();
        let draw = self.draw.as_mut().unwrap();
        draw.begin(b.scale, damage);
        self.ui.paint(draw, &self.model);
        draw.end(target)?;
        let mask = if self.ui.live() {
            0.
        } else {
            self.ui.outer_radius() * b.scale
        };
        self.painted = Some(self.ui.mouse);
        if self.transition.is_some() {
            target.mask(mask, damage);
            // Keep keyboard focus, hit testing and IME at their final position
            // while the separate, input-transparent window shows the funnel.
            if !unsafe { IsWindowVisible(self.hwnd) }.as_bool() {
                target.upload(self.hwnd, b.at, 1)?;
            }
            return Ok(());
        }
        target.present(self.hwnd, b.at, mask, damage)?;
        if let Err(error) = self.backdrop.place(self.hwnd, b) {
            trace(&format!("glass placement failed {error}"));
            self.static_glass(b);
            return self.paint_frame(false);
        }
        if self.ui.motion.is_some() {
            unsafe { self.schedule() }
        }
        Ok(())
    }
    unsafe fn repaint(&mut self) {
        self.repaint_frame(false)
    }
    unsafe fn repaint_frame(&mut self, hover: bool) {
        if !IsWindowVisible(self.hwnd).as_bool() {
            return;
        }
        if let Err(e) = self.render_frame(hover) {
            trace(&format!("draw error {e}"))
        }
        if self.ui.toast.is_some() {
            SetTimer(Some(self.hwnd), 9, 2000, None);
        }
    }
    fn static_glass(&mut self, b: panel::Bounds) {
        self.backdrop.release();
        let visible = unsafe { IsWindowVisible(self.hwnd).as_bool() };
        let u = &mut self.ui;
        if let Some(bg) = u.bg.as_mut().filter(|g| visible && !g.is_live()) {
            bg.set_blur(u.prefs.blur, u.dark, u.prefs.transparency);
        } else {
            u.bg = Some(panel::Glass::new(
                b,
                u.dark,
                self.export || visible,
                u.prefs.transparency,
                u.prefs.blur,
            ));
        }
        trace("glass static");
    }
    fn update_blur(&mut self) {
        let level = self.ui.prefs.blur;
        if self.ui.live() {
            if let Err(e) = self.backdrop.adjust(level, self.bounds.scale) {
                trace(&format!("adjust blur failed {e}"));
                self.static_glass(self.bounds);
            }
        } else if let Some(bg) = &mut self.ui.bg {
            bg.set_blur(level, self.ui.dark, self.ui.prefs.transparency);
        }
    }
    unsafe fn configure_glass(&mut self, b: panel::Bounds, dark: bool, enable: bool) {
        self.ui.dark = dark;
        self.ui.glass = enable;
        if !enable {
            self.clear_glass();
            return;
        }
        if !self.export {
            match self.backdrop.prepare(self.hwnd, b, self.ui.prefs.blur) {
                Ok(()) => {
                    self.ui.bg = Some(panel::Glass::live(dark, self.ui.prefs.transparency));
                    trace("glass live");
                    return;
                }
                Err(e) => trace(&format!("glass initialization failed {e}")),
            }
        }
        self.static_glass(b);
    }
    unsafe fn clear_glass(&mut self) {
        self.backdrop.hide();
        self.ui.bg = None;
    }
    unsafe fn show(&mut self) -> AnyResult<()> {
        self.show_view(None)
    }
    unsafe fn show_view(&mut self, step: Option<guide::Step>) -> AnyResult<()> {
        self.cancel_slider();
        let start = std::time::Instant::now();
        let hwnd = self.hwnd;
        self.hidden_since = None;
        let _ = KillTimer(Some(hwnd), RELEASE);
        let b = if step.is_some() {
            panel::guide_bounds()
        } else {
            panel::bounds()
        }
        .ok_or("monitor bounds")?;
        if self.ui.popup == Pop::Update {
            self.popup(Pop::None);
        }
        if self.ui.popup == Pop::Guide {
            self.play_guide(false);
        }
        let (dark, enabled) = effects::theme();
        let glass = step.is_none() && enabled && self.ui.prefs.acrylic;
        if self.transition.is_some() {
            self.backdrop.hide();
        }
        self.configure_glass(b, dark, glass);
        let bg = self.ui.bg.take();
        let prepared = start.elapsed();
        let w = b.w as f32 / b.scale;
        self.ui = Ui {
            user: std::mem::take(&mut self.ui.user),
            arke: std::mem::take(&mut self.ui.arke),
            updates: std::mem::take(&mut self.ui.updates),
            replace: self.ui.replace,
            expanded: self.ui.expanded,
            mouse: [-500., -500.],
            w,
            h: b.h as f32 / b.scale,
            left: (w * 0.275).max(226.),
            scale: b.scale,
            dark,
            glass,
            bg,
            prefs: self.ui.prefs,
            ..Ui::default()
        };
        self.bounds = b;
        input::set("", false);
        let mut pt = POINT::default();
        if GetCursorPos(&mut pt).is_ok() {
            self.ui.mouse = [
                (pt.x - b.at.x) as f32 / b.scale,
                (pt.y - b.at.y) as f32 / b.scale,
            ]
        }
        if std::env::args().any(|a| a == "--preview-power") {
            self.popup(Pop::Power)
        }
        if let Some(step) = step {
            self.ui.guide = guide::Draft::new(step, self.ui.replace, self.ui.updates.auto);
            self.popup(Pop::Guide);
            self.play_guide(true);
        }
        self.begin_transition(true);
        self.render()?;
        self.tick_transition();
        panel::activate(hwnd, step.is_none());
        trace(&format!(
            "present {:?} (prepare {:?}), foreground {}",
            start.elapsed(),
            prepared,
            GetForegroundWindow() == hwnd
        ));
        self.model.catch_up(hwnd);
        SetTimer(Some(hwnd), CLOCK, 15000, None);
        if self.export {
            SetTimer(Some(hwnd), EXPORT, 300, None);
        }
        Ok(())
    }
    unsafe fn hide(&mut self) {
        if !IsWindowVisible(self.hwnd).as_bool() {
            return;
        }
        if self.ui.popup == Pop::Guide {
            self.play_guide(false);
        }
        self.cancel_slider();
        input::cancel_composition();
        self.begin_transition(false);
        self.tick_transition();
        if self.transition.is_none() {
            self.clear_glass();
        }
        let _ = ShowWindow(self.hwnd, SW_HIDE);
        self.ui.motion = None;
        self.ui.drag = None;
        self.ui.down = None;
        let _ = ReleaseCapture();
        for id in [FRAME, CLOCK, EXPORT, 9] {
            let _ = KillTimer(Some(self.hwnd), id);
        }
        self.frame = false;
        self.hover_frame = false;
        self.tracking = false;
        self.hidden_since = Some(Instant::now());
        SetTimer(Some(self.hwnd), RELEASE, BITMAP_RELEASE_MS, None);
    }
    unsafe fn release_idle(&mut self) {
        // KillTimer cannot retract an already queued WM_TIMER. Use the most
        // recent hide time, even when a previous hide's notification arrives.
        let _ = KillTimer(Some(self.hwnd), RELEASE);
        let Some(since) = self.hidden_since else {
            return;
        };
        if IsWindowVisible(self.hwnd).as_bool() {
            return;
        }
        let elapsed = since.elapsed().as_millis().min(IDLE_RELEASE_MS as u128) as u32;
        if elapsed >= BITMAP_RELEASE_MS && self.surface.is_some() {
            self.release_bitmaps();
            trace("released menu bitmaps");
        }
        if elapsed >= IDLE_RELEASE_MS {
            self.text_cache = None;
            self.backdrop.release();
            self.hidden_since = None;
            trace("released native drawing buffers");
            return;
        }
        let deadline = if elapsed < BITMAP_RELEASE_MS {
            BITMAP_RELEASE_MS
        } else {
            IDLE_RELEASE_MS
        };
        SetTimer(Some(self.hwnd), RELEASE, deadline - elapsed, None);
    }
    unsafe fn recover_start(&mut self) {
        // The regular hook may already have opened the menu. Restore focus
        // without toggling it closed or clearing search input.
        if IsWindowVisible(self.hwnd).as_bool() {
            if GetForegroundWindow() != self.hwnd {
                panel::activate(self.hwnd, self.ui.popup != Pop::Guide);
            }
        } else if let Err(e) = self.show() {
            trace(&format!("Start recovery failed {e}"));
        }
    }
    unsafe fn timer(&mut self, id: usize) {
        let hwnd = self.hwnd;
        match id {
            CHANGE_TIMER | SETTLE_TIMER => {
                let _ = KillTimer(Some(hwnd), id);
                self.model.scan(hwnd, Scan::Automatic)
            }
            FRAME => {
                let _ = KillTimer(Some(hwnd), id);
                self.frame = false;
                self.repaint_frame(self.hover_frame)
            }
            GUIDE_FRAME => self.tick_guide(),
            trigger::recovery::TIMER => {
                if trigger::recovery::ready() {
                    self.recover_start();
                }
            }
            genie::TIMER => self.tick_transition(),
            update::DUE => self.update_due(),
            CLOCK => self.repaint(),
            RELEASE => self.release_idle(),
            EXPORT if self.model.rx.is_none() && self.export => {
                let _ = KillTimer(Some(hwnd), id);
                if let Some(bitmap) = &mut self.surface {
                    if let Err(e) = bitmap.export(data().join("preview.png")) {
                        trace(&e.to_string())
                    }
                }
            }
            9 => {
                let _ = KillTimer(Some(hwnd), id);
                self.ui.toast = None;
                self.repaint()
            }
            _ => (),
        }
    }
    unsafe fn event(&mut self, msg: u32, w: WPARAM, l: LPARAM) {
        let hwnd = self.hwnd;
        if self.transition.is_some() && IsWindowVisible(hwnd).as_bool() {
            match msg {
                // A real interaction takes priority over the entrance. Leave
                // Esc/Start free to reverse it from the current frame.
                WM_KEYDOWN if w.0 as u16 != VK_ESCAPE.0 => self.finish_transition(),
                WM_COMMAND
                | WM_LBUTTONDOWN
                | WM_RBUTTONUP
                | WM_MOUSEWHEEL
                | WM_SETTINGCHANGE
                | WM_THEMECHANGED
                | WM_DWMCOMPOSITIONCHANGED => self.finish_transition(),
                REDRAW if input::composing() => self.finish_transition(),
                _ => (),
            }
        }
        let point = || {
            [
                (l.0 as i16) as f32 / self.bounds.scale,
                ((l.0 >> 16) as i16) as f32 / self.bounds.scale,
            ]
        };
        match msg {
            update::DONE => self.update_done(),
            GUIDE => {
                if let Err(e) = self.show_view(Some(guide::Step::Intro)) {
                    trace(&format!("guide failed {e}"));
                    let _ = self.show();
                }
            }
            SHOW | START => {
                trigger::recovery::cancel_pending();
                if msg != SHOW && IsWindowVisible(hwnd).as_bool() {
                    self.hide()
                } else if let Err(e) = self.show() {
                    trace(&format!("show failed {e}"));
                    PostQuitMessage(1);
                }
            }
            trigger::recovery::RECOVER => {
                if ACTIVE.get() && trigger::recovery::recover(w.0 as u32, HWND(l.0 as _)) {
                    self.recover_start();
                }
            }
            FOCUS_SEARCH => {
                if IsWindowVisible(hwnd).as_bool() && GetForegroundWindow() == hwnd {
                    if self.ui.popup == Pop::Guide {
                        let _ = SetFocus(Some(hwnd));
                    } else {
                        input::focus();
                    }
                }
            }
            BLUR => {
                if IsWindowVisible(hwnd).as_bool() && GetForegroundWindow() != hwnd {
                    self.hide()
                }
            }
            INDEX => {
                let manual = self.model.mode == Scan::Manual;
                let changed = self.model.collect();
                if changed {
                    self.cancel();
                    // Seed the empty search hint after the first frame. Opening
                    // the menu only reuses this snapshot, never waits on Arke.
                    self.ui.arke = arke::Access::detect();
                    // An application index can change during enumeration. Close only
                    // popups that depend on that index or a particular tile group.
                    if matches!(
                        self.ui.popup,
                        Pop::Context(_) | Pop::ToGroup(_) | Pop::Name(_)
                    ) {
                        self.popup(Pop::None);
                    }
                    self.ui.from.clear();
                    self.ui.motion = None;
                    self.ui.selected = (!self.ui.query.trim().is_empty()).then_some(0);
                    if manual {
                        self.ui.note(msg::REFRESHED.get())
                    }
                    self.repaint();
                } else if manual {
                    self.ui.note(msg::NO_APPS.get());
                    self.repaint()
                }
                if let Some(next) = self.model.queued.take() {
                    self.model.scan(hwnd, next)
                }
            }
            WM_TIMER => self.timer(w.0),
            WM_MOUSELEAVE => {
                self.tracking = false;
                if self.ui.down.is_none() && self.ui.drag.is_none() {
                    self.ui.mouse = [-500., -500.];
                    self.schedule_frame(self.ui.hover_only());
                }
            }
            WM_MOUSEMOVE => {
                if !self.tracking {
                    self.tracking = TrackMouseEvent(&mut TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as _,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        ..Default::default()
                    })
                    .is_ok();
                }
                let p = point();
                if p != self.ui.mouse {
                    // pointer() clears keyboard focus and can also start a drag.
                    // Either transition requires a full refresh.
                    let hover = self.ui.hover_only();
                    self.pointer(msg, p);
                    if hover
                        && !self.frame
                        && !self.ui.prefs.light
                        && self
                            .painted
                            .is_some_and(|old| self.ui.hover_damage(old).is_none())
                    {
                        return;
                    }
                    self.schedule_frame(hover);
                }
            }
            WM_LBUTTONUP | WM_LBUTTONDOWN | WM_RBUTTONUP => {
                self.pointer(msg, point());
                self.repaint()
            }
            WM_CAPTURECHANGED | WM_CANCELMODE => {
                self.cancel();
                self.schedule()
            }
            WM_MOUSEWHEEL => {
                let mut pos = POINT {
                    x: l.0 as i16 as _,
                    y: (l.0 >> 16) as i16 as _,
                };
                let _ = ScreenToClient(hwnd, &mut pos);
                let k = self.bounds.scale;
                self.wheel(
                    [pos.x as f32 / k, pos.y as f32 / k],
                    (w.0 >> 16) as i16 as f32 * 0.8,
                );
                self.repaint()
            }
            WM_KEYDOWN => {
                self.keyboard(VIRTUAL_KEY(w.0 as u16));
                self.repaint()
            }
            WM_COMMAND => {
                if self.ui.popup != Pop::Guide {
                    self.typing();
                    self.repaint()
                }
            }
            REDRAW => self.schedule(),
            WM_DISPLAYCHANGE | WM_SETTINGCHANGE | WM_THEMECHANGED | WM_DWMCOMPOSITIONCHANGED => {
                if matches!(msg, WM_DISPLAYCHANGE | WM_SETTINGCHANGE) {
                    trigger::refresh_taskbar();
                }
                if msg == WM_DISPLAYCHANGE {
                    self.finish_transition();
                    return;
                }
                if msg == WM_SETTINGCHANGE && i18n::refresh_system() {
                    self.language_changed();
                }
                if !IsWindowVisible(hwnd).as_bool() {
                    return;
                }
                let (dark, on) = effects::theme();
                self.configure_glass(
                    self.bounds,
                    dark,
                    self.ui.popup != Pop::Guide && on && self.ui.prefs.acrylic,
                );
                self.repaint()
            }
            _ => (),
        }
    }
}
unsafe fn preprocess(hwnd: HWND, msg: &MSG) -> bool {
    if !input::is_input(msg.hwnd) {
        return false;
    }
    if msg.message == WM_KEYUP {
        let _ = PostMessageW(Some(hwnd), REDRAW, WPARAM(0), LPARAM(0));
    }
    if msg.message != WM_KEYDOWN || input::composing() {
        return false;
    }
    let key = VIRTUAL_KEY(msg.wParam.0 as u16);
    let navigation = matches!(
        key,
        VK_LEFT | VK_RIGHT | VK_HOME | VK_END | VK_PRIOR | VK_NEXT
    ) && HOST.with_borrow(|host| {
        host.as_ref().is_some_and(|host| {
            (host.slider_focused() && !matches!(key, VK_PRIOR | VK_NEXT))
                || (host.ui.popup == Pop::Update && !matches!(key, VK_LEFT | VK_RIGHT))
        })
    });
    if navigation
        || matches!(key, VK_RETURN | VK_UP | VK_DOWN | VK_ESCAPE | VK_TAB)
        || (matches!(key, VK_K | VK_F | VK_A) && GetKeyState(VK_CONTROL.0 as i32) < 0)
    {
        SendMessageW(hwnd, WM_KEYDOWN, Some(msg.wParam), Some(msg.lParam));
        return true;
    }
    false
}
unsafe extern "system" fn window(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_ACTIVATE => {
            if w.0 & 0xffff == 0 {
                let _ = PostMessageW(Some(hwnd), BLUR, WPARAM(0), LPARAM(0));
            } else {
                let _ = PostMessageW(Some(hwnd), FOCUS_SEARCH, WPARAM(0), LPARAM(0));
            }
            return DefWindowProcW(hwnd, msg, w, l);
        }
        WM_CLOSE | WM_DESTROY => PostQuitMessage(0),
        WM_COMMAND
            if (w.0 >> 16) as u32 != EN_CHANGE
                || !input::is_input(HWND(l.0 as _))
                || input::is_setting() =>
        {
            return DefWindowProcW(hwnd, msg, w, l)
        }
        SHELL_CHANGED => {
            use windows::Win32::UI::Shell::{
                SHChangeNotification_Lock, SHChangeNotification_Unlock,
            };
            let mut event = 0;
            let lock =
                SHChangeNotification_Lock(HANDLE(w.0 as _), l.0 as u32, None, Some(&mut event));
            if !lock.is_invalid() {
                let _ = SHChangeNotification_Unlock(lock);
                SetTimer(Some(hwnd), CHANGE_TIMER, 150, None);
            }
        }
        CHANGED => {
            SetTimer(Some(hwnd), CHANGE_TIMER, 650, None);
            SetTimer(Some(hwnd), SETTLE_TIMER, 8500, None);
        }
        GUIDE
        | update::DONE
        | START
        | trigger::recovery::RECOVER
        | SHOW
        | INDEX
        | BLUR
        | FOCUS_SEARCH
        | WM_MOUSELEAVE
        | WM_TIMER
        | WM_KEYDOWN
        | WM_COMMAND
        | WM_MOUSEMOVE
        | WM_LBUTTONDOWN
        | WM_LBUTTONUP
        | WM_RBUTTONUP
        | WM_CAPTURECHANGED
        | WM_CANCELMODE
        | WM_MOUSEWHEEL
        | WM_DISPLAYCHANGE
        | WM_SETTINGCHANGE
        | WM_THEMECHANGED
        | WM_DWMCOMPOSITIONCHANGED
        | REDRAW => {
            HOST.with(|cell| {
                if let Ok(mut h) = cell.try_borrow_mut() {
                    if let Some(host) = h.as_mut() {
                        host.event(msg, w, l)
                    }
                }
            });
        }
        _ => return DefWindowProcW(hwnd, msg, w, l),
    }
    LRESULT(0)
}
unsafe fn run() -> AnyResult<()> {
    let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
    let quit = std::env::args().any(|a| a == "--quit");
    let autostart = std::env::args().any(|a| a == "--autostart");
    let guide = std::env::args().any(|a| a == "--guide");
    if let Ok(hwnd) = FindWindowW(CLASS, None) {
        if quit {
            PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0))?;
            return Ok(());
        }
        if !autostart {
            PostMessageW(
                Some(hwnd),
                if guide { GUIDE } else { SHOW },
                WPARAM(0),
                LPARAM(0),
            )?;
        }
        return Ok(());
    }
    if quit {
        return Ok(());
    }
    std::fs::create_dir_all(data())?;
    trace("init");
    let instance = HINSTANCE(GetModuleHandleW(None)?.0);
    // LoadIconW returns a shared, module-owned icon for the window class.
    let icon = LoadIconW(Some(instance), APP_ICON)?;
    let class = WNDCLASSW {
        hIcon: icon,
        lpfnWndProc: Some(window),
        hInstance: instance,
        lpszClassName: CLASS,
        hCursor: LoadCursorW(None, IDC_ARROW)?,
        ..Default::default()
    };
    RegisterClassW(&class);
    let style = if std::env::args().any(|a| a == "--diagnose") {
        WS_EX_APPWINDOW
    } else {
        WS_EX_TOOLWINDOW
    };
    let hwnd = CreateWindowExW(
        style | WS_EX_TOPMOST | WS_EX_LAYERED,
        CLASS,
        &HSTRING::from(msg::TITLE.get()),
        WS_POPUP,
        0,
        0,
        820,
        622,
        None,
        None,
        Some(instance),
        None,
    )?;
    let mut watch = watch::Watch::start(hwnd);
    input::init(hwnd)?;
    let mut host = Host::new(hwnd)?;
    let preview = host.export || std::env::args().any(|x| x == "--preview");
    host.preview = preview || std::env::args().any(|x| x == "--diagnose");
    let (mode, auto, first) = guide::load(&data());
    host.ui.replace = mode;
    host.init_updates(auto);
    host.model.scan(hwnd, Scan::Initial);
    let hook = if preview {
        None
    } else {
        trigger::install(hwnd, mode)
    };
    ACTIVE.set(hook.is_some());
    trace(&format!("listening {}", ACTIVE.get()));
    // Login starts quietly and never brings an existing instance to the front.
    if !autostart || (!preview && hook.is_none()) {
        if guide || (first && !host.preview && !autostart) {
            host.show_view(Some(guide::Step::Intro))?;
            if first && !host.preview && guide::save(&data(), mode, auto).is_err() {
                host.ui.note(msg::NO_LAUNCH_PREF.get());
                host.repaint();
            }
        } else {
            host.show()?;
        }
    }
    HOST.with_borrow_mut(|h| *h = Some(host));
    watch.pump(hwnd);
    drop(watch);
    drop(hook);
    HOST.with_borrow_mut(|h| *h = None);
    Ok(())
}
fn main() {
    if std::env::args_os().any(|a| a == "--index-worker") {
        std::process::exit(catalog::worker());
    }
    i18n::init(&data());
    unsafe {
        if let Err(e) = run() {
            MessageBoxW(
                None,
                &HSTRING::from(format!("{}\n{e:?}", msg::START_FAILED.get())),
                w!("Luma"),
                MB_ICONERROR,
            );
        }
    }
}

#[cfg(test)]
mod refresh_tests {
    use super::*;
    #[test]
    fn manual_refresh_survives_a_burst_of_events_during_scan() {
        let mut model = Model::default();
        let (_tx, rx) = mpsc::channel();
        model.rx = Some(rx);
        for mode in [
            Scan::Automatic,
            Scan::Automatic,
            Scan::Manual,
            Scan::Automatic,
        ] {
            model.scan(HWND::default(), mode);
        }
        assert_eq!(model.queued.take(), Some(Scan::Manual));
        assert!(model.queued.is_none());
    }
    #[test]
    fn automatic_scan_keeps_existing_apps_on_failure_or_no_change() {
        let mut model = Model {
            mode: Scan::Automatic,
            apps: vec![App::new("Editor".into(), "edit".into(), None)],
            ..Default::default()
        };
        for result in [Vec::new(), model.apps.clone()] {
            let (tx, rx) = mpsc::channel();
            tx.send(result).unwrap();
            model.rx = Some(rx);
            assert!(!model.collect());
            assert_eq!(model.apps[0].id, "edit");
        }
    }
}

#[cfg(test)]
mod resource_tests {
    use super::*;

    #[test]
    fn window_icon_loads_from_the_running_executable() -> windows::core::Result<()> {
        // The process module and its shared icon outlive this test.
        unsafe {
            let instance = HINSTANCE(GetModuleHandleW(None)?.0);
            let icon = LoadIconW(Some(instance), APP_ICON)?;
            assert!(!icon.is_invalid());
        }
        Ok(())
    }
}
