//! Physical desktop coordinates shared by the Start hit test and menu transition.
use super::*;
use windows::Win32::{
    Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST},
    System::Registry::*,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchor {
    pub point: POINT,
    pub edge: Edge,
}
// windows-rs derives only PartialEq for POINT, whose fields are both i32.
impl Eq for Anchor {}

// Only a hint when Explorer has not exposed Start. A centered group doesn't
// generally put the actual Start button at the middle of the display.
static CENTERED: AtomicBool = AtomicBool::new(false);

pub(super) unsafe fn read_alignment() {
    let mut value = 1u32;
    let mut size = size_of::<u32>() as u32;
    let _ = RegGetValueW(
        HKEY_CURRENT_USER,
        w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced"),
        w!("TaskbarAl"),
        RRF_RT_REG_DWORD,
        None,
        Some((&mut value as *mut u32).cast()),
        Some(&mut size),
    );
    CENTERED.store(value == 1, Ordering::Relaxed);
}

fn center(r: RECT) -> POINT {
    POINT {
        x: r.left + (r.right - r.left) / 2,
        y: r.top + (r.bottom - r.top) / 2,
    }
}

fn size(r: RECT) -> (i32, i32) {
    (r.right - r.left, r.bottom - r.top)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Taskbar {
    // Explorer owns this HWND. GetWindowRect also checks that it still exists.
    window: usize,
    monitor: RECT,
    bounds: RECT,
    button: Option<RECT>,
}

impl Taskbar {
    pub(super) unsafe fn read(hwnd: HWND, button: Option<RECT>) -> Option<Self> {
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        if !GetMonitorInfoW(mon, &mut info).as_bool() {
            return None;
        }
        let mut bounds = RECT::default();
        GetWindowRect(hwnd, &mut bounds).ok()?;
        let mut button = button.filter(|r| inside(bounds, center(*r)));
        // Some shells stop exposing descendants while the bar is off-screen.
        // Only reuse an observed button on this very same, unresized bar.
        if button.is_none() && !inside(info.rcMonitor, center(bounds)) {
            button = BUTTONS.read().ok().and_then(|bars| {
                bars.iter()
                    .find(|bar| bar.window == hwnd.0 as usize && bar.monitor == info.rcMonitor)?
                    .translated(bounds)
            });
        }
        Some(Self {
            window: hwnd.0 as usize,
            monitor: info.rcMonitor,
            bounds,
            button,
        })
    }

    unsafe fn current(self) -> Option<RECT> {
        let mut bounds = RECT::default();
        GetWindowRect(HWND(self.window as _), &mut bounds).ok()?;
        (bounds.right > bounds.left && bounds.bottom > bounds.top).then_some(bounds)
    }

    // Auto-hide moves the entire taskbar between UIA samples. Translate the
    // measured rectangle with it, but never use a guess to intercept a click.
    fn translated(self, now: RECT) -> Option<RECT> {
        if size(self.bounds) != size(now) {
            return None;
        }
        let mut r = self.button?;
        let dx = now.left - self.bounds.left;
        let dy = now.top - self.bounds.top;
        r.left += dx;
        r.right += dx;
        r.top += dy;
        r.bottom += dy;
        Some(r)
    }

    pub(super) unsafe fn hit(self, p: POINT) -> bool {
        let Some(button) = self.button else {
            return false;
        };
        // Most clicks miss the Start button along its fixed axis. Keep
        // those on the cheap path, even while Explorer is animating.
        let (w, h) = size(self.bounds);
        let aligned = if w >= h {
            (button.left..button.right).contains(&p.x)
        } else {
            (button.top..button.bottom).contains(&p.y)
        };
        aligned
            && inside(self.monitor, p)
            && self
                .current()
                .and_then(|r| self.translated(r))
                .is_some_and(|r| inside(r, p))
            && GetAncestor(WindowFromPoint(p), GA_ROOT).0 as usize == self.window
    }

    fn target(self, now: RECT, centered: bool) -> Anchor {
        let (w, h) = size(now);
        let bar = center(now);
        let mid = center(self.monitor);
        let edge = if w >= h {
            if bar.y < mid.y {
                Edge::Top
            } else {
                Edge::Bottom
            }
        } else if bar.x < mid.x {
            Edge::Left
        } else {
            Edge::Right
        };
        let mut p = match self.translated(now) {
            Some(r) => center(r),
            None if centered => bar,
            None => POINT {
                x: now.left + w.min(h) / 2,
                y: now.top + w.min(h) / 2,
            },
        };
        // A hidden taskbar's center can be outside its monitor.
        p.x = p.x.clamp(self.monitor.left, self.monitor.right - 1);
        p.y = p.y.clamp(self.monitor.top, self.monitor.bottom - 1);
        Anchor { point: p, edge }
    }
}

fn fallback(m: RECT, work: RECT, centered: bool) -> Anchor {
    // No measured bar (e.g. Explorer restarting). Use the largest reserved
    // work-area inset, preferring bottom when all four are zero.
    let (edge, inset) = [
        (Edge::Top, work.top - m.top),
        (Edge::Left, work.left - m.left),
        (Edge::Right, m.right - work.right),
        (Edge::Bottom, m.bottom - work.bottom),
    ]
    .into_iter()
    .max_by_key(|&(_, inset)| inset)
    .unwrap();
    let offset = inset.max(32) / 2;
    let x = if centered {
        center(m).x
    } else {
        m.left + offset
    };
    let y = if centered {
        center(m).y
    } else {
        m.top + offset
    };
    let point = match edge {
        Edge::Top => POINT {
            x,
            y: m.top + inset / 2,
        },
        Edge::Bottom => POINT {
            x,
            y: m.bottom - (inset / 2).max(1),
        },
        Edge::Left => POINT {
            x: m.left + inset / 2,
            y,
        },
        Edge::Right => POINT {
            x: m.right - (inset / 2).max(1),
            y,
        },
    };
    Anchor { point, edge }
}

pub unsafe fn anchor(monitor: RECT, work: RECT) -> Anchor {
    let bar = BUTTONS
        .read()
        .ok()
        .and_then(|bars| bars.iter().find(|bar| bar.monitor == monitor).copied());
    if bar.is_none() || !REPLACE.load(Ordering::Relaxed) {
        refresh_taskbar();
    }
    let centered = CENTERED.load(Ordering::Relaxed);
    if let Some(bar) = bar {
        if let Some(now) = bar.current() {
            return bar.target(now, centered);
        }
    }
    fallback(monitor, work, centered)
}

pub fn place(anchor: Anchor, work: RECT, w: i32, h: i32, gap: i32) -> POINT {
    let left = work.left + gap;
    let top = work.top + gap;
    let right = (work.right - gap - w).max(left);
    let bottom = (work.bottom - gap - h).max(top);
    // Center along the taskbar, sliding just far enough to stay on screen.
    let x = (anchor.point.x - w / 2).clamp(left, right);
    let y = (anchor.point.y - h / 2).clamp(top, bottom);
    match anchor.edge {
        Edge::Top => POINT { x, y: top },
        Edge::Bottom => POINT { x, y: bottom },
        Edge::Left => POINT { x: left, y },
        Edge::Right => POINT { x: right, y },
    }
}

// Revealed auto-hide bars can overlap rcWork. Allow for their thickness
// before sizing the menu, including when high DPI already fills the screen.
pub fn available(anchor: Anchor, mut work: RECT) -> RECT {
    let overlap = |inset: i32| if inset > 1 { 2 * inset } else { 0 };
    match anchor.edge {
        Edge::Top => work.top += overlap(anchor.point.y - work.top),
        Edge::Bottom => work.bottom -= overlap(work.bottom - anchor.point.y),
        Edge::Left => work.left += overlap(anchor.point.x - work.left),
        Edge::Right => work.right -= overlap(work.right - anchor.point.x),
    }
    work
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT {
            left,
            top,
            right,
            bottom,
        }
    }
    fn bar(monitor: RECT, bounds: RECT, button: RECT) -> Taskbar {
        Taskbar {
            window: 0,
            monitor,
            bounds,
            button: Some(button),
        }
    }

    #[test]
    fn centered_group_uses_actual_button_on_secondary_monitor() {
        let m = rect(-1920, -200, 0, 880);
        let b = bar(m, rect(-1920, 808, 0, 880), rect(-1278, 812, -1212, 876));
        let a = b.target(b.bounds, true);
        assert_eq!(
            a,
            Anchor {
                edge: Edge::Bottom,
                point: POINT { x: -1245, y: 844 }
            }
        );
        assert_eq!(
            place(a, rect(-1920, -200, 0, 808), 960, 640, 18),
            POINT { x: -1725, y: 150 }
        );
    }

    #[test]
    fn four_taskbar_edges_keep_menu_on_screen_and_away_from_bar() {
        let m = rect(0, 0, 1920, 1080);
        let cases = [
            (
                Edge::Bottom,
                rect(0, 1032, 1920, 1080),
                rect(0, 0, 1920, 1032),
                rect(8, 1036, 52, 1076),
                12,
                346,
            ),
            (
                Edge::Top,
                rect(0, 0, 1920, 48),
                rect(0, 48, 1920, 1080),
                rect(1810, 4, 1854, 44),
                946,
                60,
            ),
            (
                Edge::Left,
                rect(0, 0, 72, 1080),
                rect(72, 0, 1920, 1080),
                rect(8, 520, 64, 568),
                84,
                207,
            ),
            (
                Edge::Right,
                rect(1848, 0, 1920, 1080),
                rect(0, 0, 1848, 1080),
                rect(1856, 12, 1912, 60),
                874,
                12,
            ),
        ];
        for (edge, bounds, work, button, x, y) in cases {
            let a = bar(m, bounds, button).target(bounds, false);
            assert_eq!(
                a,
                Anchor {
                    edge,
                    point: center(button)
                }
            );
            assert_eq!(place(a, work, 962, 674, 12), POINT { x, y });
            // With auto-hide, the otherwise identical revealed bar covers
            // part of the work area instead of shrinking it.
            assert_eq!(available(a, m), work);
            assert_eq!(available(a, work), work);
            assert_eq!(fallback(m, work, false).edge, edge);
        }
    }

    #[test]
    fn hidden_bar_tracks_start_along_edge_but_never_intercepts_a_guess() {
        let m = rect(0, 0, 1920, 1080);
        let hidden = rect(0, 1078, 1920, 1126);
        let shown = rect(0, 1032, 1920, 1080);
        let b = bar(m, hidden, rect(652, 1082, 696, 1122));
        assert_eq!(b.target(hidden, true).point, POINT { x: 674, y: 1079 });
        assert_eq!(b.target(shown, true).point, POINT { x: 674, y: 1056 });
        assert_eq!(b.translated(shown), Some(rect(652, 1036, 696, 1076)));
        assert_eq!(b.translated(rect(0, 0, 72, 1080)), None);
        assert_eq!(
            fallback(m, m, true),
            Anchor {
                edge: Edge::Bottom,
                point: POINT { x: 960, y: 1079 }
            }
        );
        let unknown = Taskbar { button: None, ..b };
        assert_eq!(unknown.translated(shown), None);
        assert_eq!(unknown.target(shown, false).point, POINT { x: 24, y: 1056 });
    }
}
