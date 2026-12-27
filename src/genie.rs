//! Animate the retained premultiplied DIB. Only the temporary projection
//! is a separate window. Search and IME keep their final screen coordinates.
use crate::{
    panel::{Bounds, Surface},
    trigger::{Anchor, Edge},
    *,
};
use windows::core::{Error, Result};

pub const TIMER: usize = 15;
const OPEN_MS: f32 = 226.;
const CLOSE_MS: f32 = 194.;
pub const OPEN_FROM: f32 = 0.085;
pub const CLOSE_FROM: f32 = 0.975;

// Use the same travel rate for the guide and the live menu. On reversal
// the retained frame is the new origin, so there is no jump back to an end.
pub fn progress(opening: bool, from: f32, elapsed_ms: f32, speed: u8) -> f32 {
    let ms = elapsed_ms * f32::from(speed) / f32::from(effects::SPEED_UNIT);
    from + if opening {
        ms / OPEN_MS
    } else {
        -ms / CLOSE_MS
    }
}

pub(crate) fn enabled() -> bool {
    let mut on = 0i32;
    // SPI_GETCLIENTAREAANIMATION writes one BOOL into the caller's storage.
    unsafe {
        let result = SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(std::ptr::addr_of_mut!(on).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
        result.is_ok() && on != 0
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Work in two axes: along the taskbar (span) and perpendicular to it
// (depth). Transposing them for vertical bars never rotates the content.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Shape {
    frame: RECT,
    sideways: bool,
    reverse: bool,
    tip: [i32; 2],
    origin: [i32; 2],
    span: i32,
    depth: i32,
    radius: f32,
}
impl Shape {
    fn new(b: Bounds, anchor: Anchor) -> Option<Self> {
        let sideways = matches!(anchor.edge, Edge::Left | Edge::Right);
        let reverse = matches!(anchor.edge, Edge::Bottom | Edge::Right);
        let axes = |x, y| if sideways { [y, x] } else { [x, y] };
        let [span, depth] = axes(b.w, b.h);
        let [x, y] = axes(b.at.x, b.at.y);
        let [a, k] = axes(anchor.point.x, anchor.point.y);
        // Never allocate a desktop-sized frame on a stale monitor change.
        if span < 2
            || depth < 2
            || a < x - span
            || a > x + 2 * span
            || k < y - depth
            || k > y + 2 * depth
            || (reverse && k < y + depth)
            || (!reverse && k > y)
        {
            return None;
        }
        let radius = (8. * b.scale).max(1.);
        let rim = radius.ceil() as i32;
        let (across, along) = (x.min(a - rim), y.min(k));
        let [left, top] = axes(across, along);
        let [right, bottom] = axes((x + span).max(a + rim), (y + depth).max(k));
        Some(Self {
            frame: RECT {
                left,
                top,
                right,
                bottom,
            },
            sideways,
            reverse,
            tip: [a - across, k - along],
            origin: [x - across, y - along],
            span,
            depth,
            radius,
        })
    }

    fn range(&self, p: f32) -> (i32, i32) {
        let tip = self.tip[1];
        // The lip reaches Start before the far side. A continuous neck then
        // remains attached to the button as the rest of the menu flows in.
        let rest = self.origin[1] + if self.reverse { self.depth } else { 0 };
        let neck = tip + ((rest - tip) as f32 * smooth((p - 0.36) / 0.64)).round() as i32;
        // Round the length once so two independently rounded ends never
        // bounce back by a pixel near the end of the animation.
        let length = (self.depth as f32 * smooth(p)).round() as i32;
        if self.reverse {
            (neck - length, neck)
        } else {
            (neck, neck + length)
        }
    }

    fn line(&self, p: f32, t: f32) -> (f32, f32) {
        let near = if self.reverse { t } else { 1. - t };
        let spread = smooth((p - 0.42 * near) / 0.58);
        if spread == 1. {
            return (self.origin[0] as f32, (self.origin[0] + self.span) as f32);
        }
        let narrow = self.radius * smooth(p / 0.23);
        let center = self.tip[0] as f32;
        let left = center - narrow;
        let right = center + narrow;
        (
            left + (self.origin[0] as f32 - left) * spread,
            right + ((self.origin[0] + self.span) as f32 - right) * spread,
        )
    }

    fn project(&self, src: &[u32], dst: &mut [u32], p: f32, live: bool, outline: &mut Vec<POINT>) {
        let (first, last) = self.range(p);
        let lines = last - first;
        dst.fill(0);
        outline.clear();
        if lines <= 0 {
            return;
        }
        let pitch = (self.frame.right - self.frame.left) as usize;
        let span = self.span as usize;
        let depth = self.depth as usize;
        let (du, dv, out_u, out_v) = if self.sideways {
            (depth, 1, pitch, 1)
        } else {
            (1, span, 1, pitch)
        };
        let point = |x, y| {
            if self.sideways {
                POINT { x: y, y: x }
            } else {
                POINT { x, y }
            }
        };
        // Live surfaces are normally rounded by DWM. Keep the outer corners
        // round while the temporary window has no rectangular DWM frame.
        let profile = |y: f32| {
            let (l, r) = self.line(p, y / lines as f32);
            let d = y.min(lines as f32 - y);
            let radius = self.radius.min((r - l) * 0.25).min(lines as f32 * 0.5);
            if live && d < radius {
                let inset = radius - (d * (2. * radius - d)).sqrt();
                (l + inset, r - inset)
            } else {
                (l, r)
            }
        };
        // A small polygon for the compositor, generated from the same curve.
        if live {
            let steps = lines.min(96);
            outline.resize(2 * (steps as usize + 1), POINT::default());
            for i in 0..=steps {
                let y = lines * i / steps;
                let (l, r) = profile(y as f32);
                outline[i as usize] = point(l.ceil() as i32, first + y);
                outline[(2 * steps + 1 - i) as usize] = point(r.floor() as i32, first + y);
            }
        }
        for j in 0..lines {
            let (l, r) = profile(j as f32 + 0.5);
            let len = r - l;
            if len < 1. {
                continue;
            }
            let v = ((j as f32 + 0.5) * depth as f32 / lines as f32 - 0.5)
                .clamp(0., (depth - 1) as f32);
            let base = v as usize * dv;
            let next = ((v as usize + 1).min(depth - 1)) * dv;
            let fy = (v.fract() * 256.) as u32;
            let out = (first + j) as usize * out_v;
            // Most of the far end reaches full width early. Interpolate only
            // in depth here, especially important at 150% and 200% scaling.
            if len == span as f32 && l == self.origin[0] as f32 {
                let first = out + l as usize * out_u;
                if self.sideways {
                    for i in 0..span {
                        dst[first + i * pitch] =
                            mix(src[base + i * depth], src[next + i * depth], fy);
                    }
                } else {
                    let a = &src[base..base + span];
                    let b = &src[next..next + span];
                    for (i, px) in dst[first..first + span].iter_mut().enumerate() {
                        *px = mix(a[i], b[i], fy);
                    }
                }
                continue;
            }
            let step = span as f32 / len;
            // Incremental fixed-point coordinates keep text and icon edges
            // antialiased without floating-point division per pixel.
            let start = l.floor() as usize;
            let end = r.ceil() as usize;
            let mut u = (((start as f32 + 0.5 - l) * step - 0.5) * 65536.) as i64;
            let delta = (step * 65536.).round() as i64;
            for x in start..end {
                let pos = u.clamp(0, ((span - 1) << 16) as i64) as usize;
                let a = (pos >> 16) * du;
                let b = ((pos >> 16) + 1).min(span - 1) * du;
                let fx = ((pos >> 8) & 255) as u32;
                let top = mix(src[base + a], src[base + b], fx);
                let bottom = mix(src[next + a], src[next + b], fx);
                dst[out + x * out_u] = mix(top, bottom, fy);
                u += delta;
            }
            for (x, alpha) in [(start, 1. - l.fract()), (end - 1, r - (end - 1) as f32)] {
                let pixel = &mut dst[out + x * out_u];
                *pixel = mix(0, *pixel, (alpha * 256.) as u32);
            }
        }
    }
}

// Project a miniature into the tour's own bitmap. No real window, taskbar
// lookup or animation timer is needed. Both surfaces start at (0, 0).
pub fn preview(src: &mut Surface, dst: &mut Surface, tip: i32, p: f32) -> bool {
    let bounds = Bounds {
        w: src.w,
        h: src.h,
        scale: 1.,
        ..Bounds::default()
    };
    let anchor = Anchor {
        edge: Edge::Bottom,
        point: POINT { x: tip, y: dst.h },
    };
    let Some(shape) = Shape::new(bounds, anchor) else {
        return false;
    };
    if shape.frame
        != (RECT {
            left: 0,
            top: 0,
            right: dst.w,
            bottom: dst.h,
        })
    {
        return false;
    }
    shape.project(
        src.argb(),
        dst.argb(),
        p.clamp(0., 1.),
        false,
        &mut Vec::new(),
    );
    true
}

// Bilinear interpolation in premultiplied BGRA. Two channels per operation.
#[inline]
fn mix(a: u32, b: u32, t: u32) -> u32 {
    const MASK: u32 = 0x00ff00ff;
    let pair =
        |x: u32, y: u32| (((x & MASK) * (256 - t) + (y & MASK) * t + 0x00800080) >> 8) & MASK;
    pair(a, b) | (pair(a >> 8, b >> 8) << 8)
}

pub struct Transition {
    shape: Shape,
    overlay: HWND,
    scratch: Surface,
    outline: Vec<POINT>,
    opening: bool,
    start: Instant,
    from: f32,
    shown: f32,
    frames: usize,
}

impl Drop for Transition {
    fn drop(&mut self) {
        // The non-activating projection belongs to this UI thread only.
        unsafe {
            let _ = DestroyWindow(self.overlay);
        }
    }
}

impl Transition {
    fn start(b: Bounds, opening: bool, previous: Option<Self>) -> Option<Self> {
        let shape = Shape::new(b, b.anchor?)?;
        if let Some(mut old) = previous.filter(|old| old.shape == shape) {
            old.from = old.shown;
            old.opening = opening;
            old.frames = 0;
            old.start = Instant::now();
            return Some(old);
        }
        let r = shape.frame;
        let scratch = Surface::new(r.right - r.left, r.bottom - r.top).ok()?;
        // WS_EX_TRANSPARENT passes mouse events to the real menu or the app
        // underneath. Closing never keeps a hidden keyboard target alive.
        let overlay = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_NOACTIVATE
                    | WS_EX_TOOLWINDOW
                    | WS_EX_TRANSPARENT
                    | WS_EX_TOPMOST,
                w!("STATIC"),
                w!(""),
                WS_POPUP,
                r.left,
                r.top,
                1,
                1,
                None,
                None,
                None,
                None,
            )
            .ok()?
        };
        let from = if opening { OPEN_FROM } else { CLOSE_FROM };
        Some(Self {
            shape,
            overlay,
            scratch,
            opening,
            from,
            shown: from,
            start: Instant::now(),
            frames: 0,
            outline: Vec::with_capacity(194),
        })
    }

    fn step(
        &mut self,
        src: &mut Surface,
        glass: Option<&mut backdrop::Backdrop>,
        speed: u8,
    ) -> Result<bool> {
        if self.frames == 0 {
            self.start = Instant::now();
        }
        let ms = self.start.elapsed().as_secs_f32() * 1000.;
        let p = progress(self.opening, self.from, ms, speed);
        if !(0.02..1.).contains(&p) {
            trace(&format!(
                "genie {} {:.1} ms, {} frames",
                if self.opening { "open" } else { "close" },
                ms,
                self.frames
            ));
            return Ok(false);
        }
        let r = self.shape.frame;
        let (w, h) = if self.shape.sideways {
            (src.h, src.w)
        } else {
            (src.w, src.h)
        };
        if w != self.shape.span || h != self.shape.depth {
            return Err(Error::from(E_INVALIDARG));
        }
        self.shape.project(
            src.argb(),
            self.scratch.argb(),
            p,
            glass.is_some(),
            &mut self.outline,
        );
        let alpha = (smooth(p / 0.26) * 255.).round() as u8;
        self.scratch.upload(
            self.overlay,
            POINT {
                x: r.left,
                y: r.top,
            },
            alpha,
        )?;
        if self.frames == 0 {
            unsafe {
                let _ = ShowWindow(self.overlay, SW_SHOWNOACTIVATE);
            }
        }
        if let Some(bg) = glass {
            if self.outline.len() >= 4 {
                bg.warp(self.overlay, r, &self.outline)?;
            }
        }
        self.shown = p;
        self.frames += 1;
        Ok(true)
    }
}

impl Host {
    pub(super) unsafe fn begin_transition(&mut self, opening: bool) {
        let previous = self.transition.take();
        if previous.is_some() {
            let _ = KillTimer(Some(self.hwnd), TIMER);
        }
        if self.export
            || self.bounds.anchor.is_none()
            || !self.ui.prefs.genie
            || (opening && IsWindowVisible(self.hwnd).as_bool())
            || !enabled()
        {
            return;
        }
        let mut bounds = self.bounds;
        if !opening && previous.is_none() {
            if let Some(now) = panel::menu_anchor(bounds) {
                if Shape::new(bounds, now).is_some() {
                    bounds.anchor = Some(now);
                }
            }
        }
        self.transition = Transition::start(bounds, opening, previous);
    }

    pub(super) unsafe fn tick_transition(&mut self) {
        let Some(anim) = self.transition.as_mut() else {
            return;
        };
        let first = anim.frames == 0;
        if let Some(src) = &mut self.surface {
            match anim.step(
                src,
                self.ui.live().then_some(&mut self.backdrop),
                self.ui.prefs.genie_speed,
            ) {
                Ok(true) if !first || SetTimer(Some(self.hwnd), TIMER, 10, None) != 0 => return,
                Err(e) => trace(&format!("genie projection failed {e}")),
                _ => (),
            }
        }
        self.finish_transition();
    }

    pub(super) unsafe fn finish_transition(&mut self) {
        let Some(anim) = self.transition.take() else {
            return;
        };
        let _ = KillTimer(Some(self.hwnd), TIMER);
        if anim.opening {
            if let Some(src) = &self.surface {
                if src.upload(self.hwnd, self.bounds.at, 255).is_ok()
                    && self.backdrop.place(self.hwnd, self.bounds).is_ok()
                {
                    return;
                }
            }
            // A driver that cannot clip live glass must still leave the
            // ordinary panel fully visible and operable.
            if let Err(err) = self.render() {
                trace(&format!("restore menu failed {err}"));
            }
        } else {
            self.clear_glass();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn example(edge: Edge, offset: i32) -> (Bounds, Anchor) {
        let point = match edge {
            Edge::Top => POINT {
                x: -118 + offset,
                y: -230,
            },
            Edge::Bottom => POINT {
                x: -118 + offset,
                y: -112,
            },
            Edge::Left => POINT {
                x: -153,
                y: -204 + offset,
            },
            Edge::Right => POINT {
                x: 16,
                y: -204 + offset,
            },
        };
        let anchor = Anchor { edge, point };
        let bounds = Bounds {
            at: POINT { x: -118, y: -204 },
            w: 109,
            h: 61,
            scale: 1.25,
            anchor: Some(anchor),
        };
        (bounds, anchor)
    }

    #[test]
    fn four_edges_converge_at_start_and_restore_every_pixel_upright() {
        let mut outline = vec![];
        for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
            for offset in [-5, 2, 30, 54, 62, 105] {
                let (b, anchor) = example(edge, offset);
                let shape = Shape::new(b, anchor).unwrap();
                let r = shape.frame;
                let pitch = (r.right - r.left) as usize;
                let src: Vec<_> = (0..(b.w * b.h) as u32).map(|n| n | 0xff000000).collect();
                let mut dst = vec![0; pitch * (r.bottom - r.top) as usize];
                let mut last = 0;
                for k in 0..=50 {
                    let p = k as f32 / 50.;
                    shape.project(&src, &mut dst, p, k != 50, &mut outline);
                    let (s, e) = shape.range(p);
                    assert!(e - s >= last);
                    last = e - s;
                    if k == 0 {
                        assert!(dst.iter().all(|&v| v == 0));
                        assert_eq!(s, shape.tip[1]);
                    }
                    if k == 15 {
                        // The narrow end straddles the actual screen-space
                        // button center, including off-center and vertical bars.
                        let n = outline.len();
                        let i = if shape.reverse { n / 2 - 1 } else { 0 };
                        let (a, z) = (outline[i], outline[n - 1 - i]);
                        assert_eq!(r.left + (a.x + z.x) / 2, anchor.point.x);
                        assert_eq!(r.top + (a.y + z.y) / 2, anchor.point.y);
                        assert!(shape.line(p, 0.5) != shape.line(p, 0.1));
                    }
                }
                for y in 0..b.h {
                    let at = (b.at.y + y - r.top) as usize * pitch + (b.at.x - r.left) as usize;
                    assert_eq!(
                        &dst[at..at + b.w as usize],
                        &src[(y * b.w) as usize..((y + 1) * b.w) as usize]
                    );
                }
                assert_eq!(dst.iter().filter(|&&pixel| pixel != 0).count(), src.len());
                shape.project(&src, &mut dst, 0., false, &mut outline);
                assert!(dst.iter().all(|&v| v == 0) && outline.is_empty());
            }
        }
    }

    #[test]
    fn invalid_origin_skips_projection_and_interpolation_preserves_alpha() {
        let (b, mut a) = example(Edge::Bottom, 20);
        a.point.x = 9000;
        assert!(Shape::new(b, a).is_none());
        a.point = b.at;
        assert!(Shape::new(b, a).is_none());
        assert_eq!(mix(0x80402010, 0, 128), 0x40201008);
        for p in [0, 0x17553322, 0x7f7f7f7f, u32::MAX] {
            assert_eq!(mix(p, 0, 0), p);
            assert_eq!(mix(0, p, 256), p);
            assert_eq!(mix(p, p, 130), p);
        }
    }
}
