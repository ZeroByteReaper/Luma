//! A single per-pixel-alpha Win32 window. Direct2D renders to a reusable
//! top-down bitmap, so the first frame can be presented before activation.
use super::*;
use std::mem::size_of;
use windows::Win32::{
    Graphics::{
        Gdi::*,
        Imaging::{IWICBitmap, WICRect},
    },
    System::Threading::*,
};

pub struct Surface {
    pub dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    data: *mut u8,
    pub w: i32,
    pub h: i32,
}
impl Surface {
    pub fn new(w: i32, h: i32) -> windows::core::Result<Self> {
        unsafe {
            let dc = CreateCompatibleDC(None);
            if dc.is_invalid() {
                return Err(windows::core::Error::from_win32());
            }
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as _,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut ptr = std::ptr::null_mut();
            let bm = match CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut ptr, None, 0) {
                Ok(bm) => bm,
                Err(e) => {
                    let _ = DeleteDC(dc);
                    return Err(e);
                }
            };
            let old = SelectObject(dc, bm.into());
            Ok(Self {
                dc,
                bitmap: bm,
                old,
                data: ptr.cast(),
                w,
                h,
            })
        }
    }
    pub(crate) fn pixels(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.data, self.w as usize * self.h as usize * 4) }
    }
    pub fn argb(&mut self) -> &mut [u32] {
        // 32-bit top-down DIB rows are DWORD aligned with no padding. The
        // exclusive borrow prevents a simultaneous GDI upload from this DC.
        unsafe {
            let _ = GdiFlush();
            std::slice::from_raw_parts_mut(self.data.cast(), self.w as usize * self.h as usize)
        }
    }
    pub fn copy_bitmap(
        &mut self,
        image: &IWICBitmap,
        damage: Option<RECT>,
    ) -> windows::core::Result<()> {
        let pitch = self.w as u32 * 4;
        let r = damage.unwrap_or(RECT {
            left: 0,
            top: 0,
            right: self.w,
            bottom: self.h,
        });
        if r.left < 0
            || r.top < 0
            || r.right > self.w
            || r.bottom > self.h
            || r.right <= r.left
            || r.bottom <= r.top
        {
            return Err(E_INVALIDARG.into());
        }
        // Keep the full destination stride even for a narrow rectangle. Pixels
        // outside it already contain their final alpha, including corner masks.
        let region = WICRect {
            X: r.left,
            Y: r.top,
            Width: r.right - r.left,
            Height: r.bottom - r.top,
        };
        let offset = r.top as usize * pitch as usize + r.left as usize * 4;
        unsafe {
            let _ = GdiFlush();
            image.CopyPixels(&region, pitch, &mut self.pixels()[offset..])
        }
    }
    pub fn present(
        &mut self,
        hwnd: HWND,
        p: POINT,
        mask_radius_px: f32,
        damage: Option<RECT>,
    ) -> windows::core::Result<()> {
        self.mask(mask_radius_px, damage);
        self.upload(hwnd, p, 255)
    }
    pub fn mask(&mut self, mask_radius_px: f32, damage: Option<RECT>) {
        unsafe {
            let _ = GdiFlush();
            let (w, h) = (self.w as usize, self.h as usize);
            let pixels = self.pixels();
            // In live mode the compositor clips the whole window including
            // its blur. A second, larger alpha mask would expose a gray rim.
            let r = mask_radius_px.min(w.min(h) as f32 / 2.);
            for y in 0..r.ceil() as usize {
                for x in 0..r.ceil() as usize {
                    let a = (r + 0.5
                        - ((r - x as f32 - 0.5).powi(2) + (r - y as f32 - 0.5).powi(2)).sqrt())
                    .clamp(0., 1.);
                    if a >= 1. {
                        continue;
                    }
                    for (i, j) in [
                        (x, y),
                        (w - x - 1, y),
                        (x, h - y - 1),
                        (w - 1 - x, h - 1 - y),
                    ] {
                        // Unchanged corners in the retained DIB already have the mask.
                        if damage.is_some_and(|q| {
                            (i as i32) < q.left
                                || i as i32 >= q.right
                                || (j as i32) < q.top
                                || j as i32 >= q.bottom
                        }) {
                            continue;
                        }
                        let k = (j * w + i) * 4;
                        for v in &mut pixels[k..k + 4] {
                            *v = (*v as f32 * a) as u8;
                        }
                    }
                }
            }
        }
    }
    pub fn upload(&self, hwnd: HWND, p: POINT, alpha: u8) -> windows::core::Result<()> {
        unsafe {
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as _,
                BlendFlags: 0,
                SourceConstantAlpha: alpha,
                AlphaFormat: AC_SRC_ALPHA as _,
            };
            // Keep the dirty clip in Direct2D, but present the complete retained
            // bitmap. A dirty-only indirect update can return success without
            // changing the visible layered window, leaving hover light frozen.
            UpdateLayeredWindow(
                hwnd,
                None,
                Some(&p),
                Some(&SIZE {
                    cx: self.w,
                    cy: self.h,
                }),
                Some(self.dc),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
        }
    }
    pub fn export(&mut self, path: PathBuf) -> AnyResult<()> {
        let (w, h) = (self.w as u32, self.h as u32);
        let mut rgba = self.pixels().to_vec();
        for p in rgba.as_chunks_mut::<4>().0 {
            p.swap(0, 2);
            let a = p[3] as u32;
            if a > 0 && a < 255 {
                for v in &mut p[0..3] {
                    *v = ((*v as u32 * 255) / a).min(255) as u8
                }
            }
        }
        let mut enc =
            png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path)?), w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()?.write_image_data(&rgba)?;
        Ok(())
    }
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            let _ = SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

#[derive(Default, Clone, Copy)]
pub struct Bounds {
    pub at: POINT,
    pub w: i32,
    pub h: i32,
    pub scale: f32,
    pub anchor: Option<trigger::Anchor>,
}
pub unsafe fn bounds() -> Option<Bounds> {
    window_bounds(false)
}
pub unsafe fn guide_bounds() -> Option<Bounds> {
    window_bounds(true)
}
pub unsafe fn menu_anchor(b: Bounds) -> Option<trigger::Anchor> {
    // A launched app can change the centered group, or the pointer can
    // move to another display before dismissal. Stay on the menu's monitor.
    let center = POINT {
        x: b.at.x + b.w / 2,
        y: b.at.y + b.h / 2,
    };
    let mon = MonitorFromPoint(center, MONITOR_DEFAULTTONULL);
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as _,
        ..Default::default()
    };
    GetMonitorInfoW(mon, &mut info)
        .as_bool()
        .then(|| trigger::anchor(info.rcMonitor, info.rcWork))
}
unsafe fn window_bounds(guide: bool) -> Option<Bounds> {
    let mut pt = POINT::default();
    let _ = GetCursorPos(&mut pt);
    let mon = MonitorFromPoint(pt, MONITOR_DEFAULTTOPRIMARY);
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as _,
        ..Default::default()
    };
    if !GetMonitorInfoW(mon, &mut info).as_bool() {
        return None;
    }
    let r = info.rcWork;
    let (mut dpi, mut dy) = (96, 96);
    let _ = GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dpi, &mut dy);
    if guide {
        // Keep a single logical canvas even on small screens and high DPI.
        let scale = (dpi as f32 / 96.)
            .min((r.right - r.left) as f32 / 944.)
            .min((r.bottom - r.top) as f32 / 608.);
        let w = (896. * scale).round() as i32;
        let h = (560. * scale).round() as i32;
        return Some(Bounds {
            at: POINT {
                x: r.left + (r.right - r.left - w) / 2,
                y: r.top + (r.bottom - r.top - h) / 2,
            },
            w,
            h,
            scale,
            anchor: None,
        });
    }
    let anchor = trigger::anchor(info.rcMonitor, r);
    let r = trigger::available(anchor, r);
    let scale = (dpi as f32 / 96.)
        .min((r.right - r.left) as f32 / 720.)
        .min((r.bottom - r.top) as f32 / 528.)
        .max(0.5);
    let px = |v: f32| (v * scale).round() as i32;
    let gap = px(12.);
    let w = px(962.).min(r.right - r.left - 2 * gap);
    let h = px(674.).min(r.bottom - r.top - 2 * gap);
    if w <= 0 || h <= 0 {
        return None;
    }
    Some(Bounds {
        at: trigger::place(anchor, r, w, h, gap),
        w,
        h,
        scale,
        anchor: Some(anchor),
    })
}
pub unsafe fn activate(hwnd: HWND, search: bool) {
    let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    let foreground = GetForegroundWindow();
    let other = GetWindowThreadProcessId(foreground, None);
    let here = GetCurrentThreadId();
    let joined = other != here && other != 0 && AttachThreadInput(here, other, true).as_bool();
    let _ = BringWindowToTop(hwnd);
    let ok = SetForegroundWindow(hwnd).as_bool();
    let _ = SetActiveWindow(hwnd);
    if ok || GetForegroundWindow() == hwnd {
        if search {
            input::focus();
        } else {
            let _ = SetFocus(Some(hwnd));
        }
    }
    if joined {
        let _ = AttachThreadInput(here, other, false);
    }
    trace(&format!("activate request {ok} joined {joined}"));
}

// Only the fallback samples the covered rectangle before the panel is visible.
// Diagnostic exports always composite the tint with a synthetic background.
const COLS: usize = 40;
const ROWS: usize = 28;
pub struct Glass {
    // None means DWM supplies the live background underneath the tint.
    blurred: Option<Vec<[f32; 3]>>,
    original: Vec<[f32; 3]>,
    fixture: bool,
    scene_mix: f32,
    field: Vec<u8>,
}
impl Glass {
    pub fn live(dark: bool, transparency: u8) -> Self {
        let mut g = Self {
            blurred: None,
            original: Vec::new(),
            fixture: false,
            scene_mix: 0.,
            field: Vec::with_capacity(4 * ROWS * COLS),
        };
        g.retint(dark, transparency);
        g
    }
    pub fn is_live(&self) -> bool {
        self.blurred.is_none()
    }
    pub fn new(b: Bounds, dark: bool, fixture: bool, transparency: u8, blur: u8) -> Self {
        let sample = if fixture {
            None
        } else {
            unsafe { Self::sample(b) }
        };
        let colors = sample.unwrap_or_else(|| {
            let warm = std::env::args().any(|a| a == "--warm");
            (0..ROWS * COLS)
                .map(|n| {
                    let x = (n % COLS) as f32 / COLS as f32;
                    let y = (n / COLS) as f32 / ROWS as f32;
                    if warm {
                        [43. + x * 61., 94. + y * 109., 230.]
                    } else {
                        [213. + 40. * x, 178. + 61. * x - 80. * y, 96. + 100. * x * y]
                    }
                })
                .collect()
        });
        let mut glass = Self {
            original: colors,
            blurred: Some(Vec::with_capacity(COLS * ROWS)),
            fixture,
            scene_mix: 1.,
            field: Vec::with_capacity(4 * ROWS * COLS),
        };
        glass.set_blur(blur, dark, transparency);
        glass
    }
    // Filter from the original tiny grid each time. Moving the slider back
    // must restore the same image, not blur a previous pass again.
    pub fn set_blur(&mut self, blur: u8, dark: bool, transparency: u8) {
        let Some(colors) = self.blurred.as_mut() else {
            return;
        };
        // Crossfade the fallback grid with the real scene for small values.
        // Exports always have a complete, synthetic background.
        self.scene_mix = if self.fixture {
            1.
        } else {
            (f32::from(blur) / 40.).min(1.)
        };
        colors.clone_from(&self.original);
        let strength = (blur.min(100) as f32 / 20.).powi(2);
        let mut tmp = Vec::with_capacity(colors.len());
        for step in 0..strength.ceil() as usize {
            tmp.clone_from(colors);
            let weight = (strength - step as f32).min(1.);
            for i in 0..colors.len() {
                let x = i % COLS;
                let y = i / COLS;
                for c in 0..3 {
                    let filtered = (tmp[i][c] * 2.
                        + tmp[i - x.min(1)][c]
                        + tmp[i + (x < COLS - 1) as usize][c]
                        + tmp[i - y.min(1) * COLS][c]
                        + tmp[i + ((y < ROWS - 1) as usize) * COLS][c])
                        / 6.;
                    colors[i][c] += (filtered - tmp[i][c]) * weight;
                }
            }
        }
        self.retint(dark, transparency);
    }
    pub fn retint(&mut self, dark: bool, transparency: u8) {
        self.field.clear();
        // One alpha step at the maximum keeps otherwise empty regions of
        // a layered window hit-testable. No background read during a drag.
        let a = (1. - transparency.min(100) as f32 / 100.).max(1. / 255.);
        let mix = (1. - a) * self.scene_mix;
        let alpha = (255. * (a + mix)).round() as u8;
        for i in 0..COLS * ROWS {
            let x = (i % COLS) as f32 / (COLS - 1) as f32;
            let y = (i / COLS) as f32 / (ROWS - 1) as f32;
            let tint = if dark {
                [32. + 15. * y, 21. + 12. * (1. - y), 11. + 17. * x * y]
            } else {
                [255., 251. - 17. * y, 230. + 20. * x * y]
            };
            // Direct2D requires premultiplied BGRA. Keep text and icons out
            // of this operation so only the glass lets the scene through.
            for (c, t) in tint.into_iter().enumerate() {
                let scene = self.blurred.as_ref().map_or(0., |v| v[i][c]);
                self.field
                    .push(((t * a + scene * mix).round() as u8).min(alpha));
            }
            self.field.push(alpha);
        }
    }
    unsafe fn sample(b: Bounds) -> Option<Vec<[f32; 3]>> {
        let mut grid = Surface::new(COLS as _, ROWS as _).ok()?;
        let src = GetDC(None);
        if src.is_invalid() {
            return None;
        }
        SetStretchBltMode(grid.dc, HALFTONE);
        let _ = SetBrushOrgEx(grid.dc, 0, 0, None);
        let ok = StretchBlt(
            grid.dc,
            0,
            0,
            COLS as _,
            ROWS as _,
            Some(src),
            b.at.x,
            b.at.y,
            b.w,
            b.h,
            SRCCOPY,
        )
        .as_bool();
        let _ = ReleaseDC(None, src);
        let _ = GdiFlush();
        ok.then(|| {
            let (pixels, _) = grid.pixels().as_chunks::<4>();
            pixels
                .iter()
                .map(|p| [p[0] as f32, p[1] as f32, p[2] as f32])
                .collect()
        })
    }
    pub fn color(&self, x: f32, y: f32) -> u32 {
        let col = (x.clamp(0., 1.) * (COLS - 1) as f32).round() as usize;
        let row = (y.clamp(0., 1.) * (ROWS - 1) as f32).round() as usize;
        let k = (row * COLS + col) * 4;
        // Popup gradients are solid masks for the labels under the popup.
        let [b, g, r, a]: [u8; 4] = self.field[k..k + 4].try_into().unwrap();
        let unpremultiply = |v: u8| (v as u16 * 255 / a.max(1) as u16) as u8;
        u32::from_le_bytes([unpremultiply(b), unpremultiply(g), unpremultiply(r), 255])
    }
    pub fn paint(&self, d: &mut draw::Draw, r: draw::Rect) {
        d.image(&self.field, COLS as _, ROWS as _, r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_menu_reclaims_in_stages_and_ignores_stale_timers() -> windows::core::Result<()> {
        use std::time::Duration;
        let _com = TestCom::init()?;
        unsafe {
            // A private, never-shown window keeps the timers local to this test.
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("STATIC"),
                w!(""),
                WS_POPUP,
                0,
                0,
                80,
                64,
                None,
                None,
                None,
                None,
            )?;
            let mut host = Host::new(hwnd).unwrap();
            assert!(host.draw.is_none() && host.surface.is_none());
            let surface = Surface::new(80, 64)?;
            host.draw = Some(draw::Draw::new(&surface, None, host.backend)?);
            host.surface = Some(surface);
            host.painted = Some([10., 12.]);
            // A queued timer after a reopen, then one from an earlier hide.
            host.timer(RELEASE);
            assert!(host.draw.is_some());
            host.hidden_since = Some(Instant::now());
            host.timer(RELEASE);
            assert!(host.draw.is_some() && host.surface.is_some());
            host.hidden_since = Some(Instant::now() - Duration::from_secs(3));
            host.timer(RELEASE);
            assert!(host.draw.is_none() && host.surface.is_none() && host.painted.is_none());
            assert!(host.text_cache.is_some());
            host.hidden_since = Some(Instant::now() - Duration::from_secs(15));
            host.timer(RELEASE);
            assert!(host.text_cache.is_none() && host.hidden_since.is_none());
            DestroyWindow(hwnd)?;
        }
        Ok(())
    }

    struct TestCom;
    impl TestCom {
        fn init() -> windows::core::Result<Self> {
            unsafe {
                CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
            }
            Ok(Self)
        }
    }
    impl Drop for TestCom {
        fn drop(&mut self) {
            unsafe {
                CoUninitialize();
            }
        }
    }

    #[test]
    fn partial_copy_reaches_bottom_right_and_preserves_outside_pixels() -> windows::core::Result<()>
    {
        let _com = TestCom::init()?;
        for backend in [draw::Backend::Bitmap, draw::Backend::Dc] {
            let mut surface = Surface::new(125, 95)?;
            let mut d = draw::Draw::new(&surface, None, backend)?;
            d.begin(1.25, None);
            d.clear(0xff202937);
            d.end(&mut surface)?;
            unsafe {
                let _ = GdiFlush();
            }
            if backend == draw::Backend::Bitmap {
                // Simulate the post-render alpha mask at the opposite corner.
                surface.pixels()[..4].fill(0);
            }
            let damage = RECT {
                left: 53,
                top: 62,
                right: 125,
                bottom: 95,
            };
            d.begin(1.25, Some(damage));
            d.clear(0xff3d6794);
            d.end(&mut surface)?;
            unsafe {
                let _ = GdiFlush();
            }
            let (pixels, _) = surface.pixels().as_chunks::<4>();
            for (i, p) in pixels.iter().enumerate() {
                let color: u32 = if i == 0 && backend == draw::Backend::Bitmap {
                    0
                } else if i % 125 >= 53 && i / 125 >= 62 {
                    0xff3d6794
                } else {
                    0xff202937
                };
                assert_eq!(*p, color.to_le_bytes(), "backend {backend:?}, pixel {i}");
            }
        }
        Ok(())
    }

    #[test]
    fn ime_position_follows_the_search_box_across_monitors_and_scroll() -> windows::core::Result<()>
    {
        let _com = TestCom::init()?;
        let surface = Surface::new(962, 96)?;
        let mut draw = draw::Draw::new(&surface, None, draw::Backend::Bitmap)?;
        for (x, scale) in [(12, 1.), (-1800, 1.5), (120, 2.)] {
            let origin = POINT { x, y: 346 };
            let u = Ui {
                query_box: [63., 14., 170., 44.],
                scale,
                ..Ui::default()
            };
            for prefix in [String::new(), "测试文件夹".repeat(12)] {
                let start = prefix.encode_utf16().count();
                let view = input::Preview {
                    text: format!("{prefix}e'e'e'e"),
                    underline: start..start + 7,
                    caret: start + 7,
                };
                let (a, height, rect) = u.ime_geometry(&mut draw, &view, 0, origin).unwrap();
                let (b, _, _) = u.ime_geometry(&mut draw, &view, 7, origin).unwrap();
                assert!(rect.left <= a.x && a.x < b.x && b.x < rect.right);
                assert_eq!(b.y, origin.y + (27. * scale).round() as i32);
                assert!(b.y >= rect.top && b.y + height as i32 <= rect.bottom);
                assert!(u.ime_geometry(&mut draw, &view, 8, origin).is_none());
            }
        }
        Ok(())
    }

    #[test]
    fn flat_toolbar_has_aligned_edges_and_matching_corners() -> windows::core::Result<()> {
        use ui::Act;
        let _com = TestCom::init()?;
        let mut surface = Surface::new(962, 96)?;
        let mut d = draw::Draw::new(&surface, None, draw::Backend::Bitmap)?;
        for dark in [false, true] {
            let mut u = Ui {
                w: 962.,
                h: 674.,
                scale: 1.,
                dark,
                mouse: [813., 31.],
                ..Ui::default()
            };
            u.prefs.light = false;
            d.begin(1., None);
            d.clear(0xff000000);
            u.shell(&mut d);
            d.end(&mut surface)?;
            unsafe {
                let _ = GdiFlush();
            }

            let bounds = |action| u.hits.iter().find(|(_, a)| *a == action).unwrap().0;
            let [x, y, w, h] = bounds(Act::Search).map(|v| v as usize);
            for action in [Act::Edit, Act::Settings] {
                let r = bounds(action);
                assert_eq!([r[1], r[3]], [y as f32, h as f32]);
            }
            let data = surface.pixels();
            let pixel = |x: usize, y: usize| {
                let i = (y * 962 + x) * 4;
                &data[i..i + 4]
            };
            // A pill outline over a rectangular fill leaves bare patches
            // near the ends of the top and bottom edges.
            for edge in [y, y + h - 1] {
                let center = pixel(x + w / 2, edge);
                assert_ne!(center, pixel(x + w / 2, y + 3));
                assert_eq!(pixel(x + 8, edge), center);
                assert_eq!(pixel(x + w - 9, edge), center);
            }
            let [bx, by, _, _] = bounds(Act::Edit).map(|v| v as usize);
            assert_eq!(pixel(bx + 2, by + 6), pixel(bx + 8, by + 6));
        }
        Ok(())
    }

    // The DIB can contain the correct glow while the layered window still
    // shows the old frame. Exercise the actual desktop compositor on demand.
    #[test]
    #[ignore = "briefly shows an 80x64 test window on an interactive Windows desktop"]
    fn hover_reaches_display() -> windows::core::Result<()> {
        use windows::Win32::Graphics::Dwm::DwmFlush;
        let _com = TestCom::init()?;
        unsafe {
            let at = bounds().unwrap().at;
            let mut surface = Surface::new(80, 64)?;
            let mut d = draw::Draw::new(&surface, None, draw::Backend::Bitmap)?;
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                w!("STATIC"),
                w!(""),
                WS_POPUP,
                at.x,
                at.y,
                80,
                64,
                None,
                None,
                None,
                None,
            )?;
            let result = (|| -> windows::core::Result<_> {
                let mut samples = Vec::new();
                let area = RECT {
                    left: 4,
                    top: 4,
                    right: 76,
                    bottom: 60,
                };
                for (i, mouse) in [[-500., -500.], [40., 12.], [-500., -500.]]
                    .into_iter()
                    .enumerate()
                {
                    let damage = (i > 0).then_some(area);
                    d.begin(1., damage);
                    d.clear(0xff202937);
                    let u = Ui {
                        mouse,
                        ..Ui::default()
                    };
                    u.proximity(&mut d, [8., 12., 64., 40.], 10., ui::Light::Button);
                    d.end(&mut surface)?;
                    surface.present(hwnd, at, 0., damage)?;
                    if i == 0 {
                        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                    }
                    DwmFlush()?;
                    DwmFlush()?;
                    let dc = GetDC(None);
                    samples.push(GetPixel(dc, at.x + 40, at.y + 13).0);
                    ReleaseDC(None, dc);
                }
                Ok(samples)
            })();
            DestroyWindow(hwnd)?;
            let samples = result?;
            assert_ne!(samples[0], samples[1], "hover did not reach the display");
            assert_eq!(samples[0], samples[2], "glow remained after pointer exit");
            Ok(())
        }
    }

    #[test]
    fn uniform_white_keeps_a_gradient_and_theme_changes_are_reversible() {
        let mut g = Glass {
            blurred: Some(vec![[255.; 3]; COLS * ROWS]),
            original: Vec::new(),
            fixture: true,
            scene_mix: 1.,
            field: Vec::new(),
        };
        g.retint(false, 36);
        let light = g.color(0., 0.);
        assert_ne!(light, g.color(1., 1.));
        g.retint(true, 36);
        assert_ne!(light, g.color(0., 0.));
        g.retint(false, 36);
        assert_eq!(light, g.color(0., 0.));
        assert_eq!(g.field.len(), COLS * ROWS * 4);
    }
    #[test]
    fn background_hue_reaches_both_sides_of_the_menu() {
        let mut g = Glass {
            blurred: Some(vec![[210., 150., 60.]; COLS * ROWS]),
            original: Vec::new(),
            fixture: true,
            scene_mix: 1.,
            field: Vec::new(),
        };
        for y in 0..ROWS {
            g.blurred.as_mut().unwrap()[y * COLS + COLS / 2..(y + 1) * COLS]
                .fill([60., 150., 210.]);
        }
        for dark in [true, false] {
            g.retint(dark, 36);
            for y in [0., 0.5, 1.] {
                let [b, _, r, _] = g.color(0.1, y).to_le_bytes();
                assert!(b > r);
                let [b, _, r, _] = g.color(0.9, y).to_le_bytes();
                assert!(b < r);
            }
        }
    }
    #[test]
    fn live_material_is_translucent_and_premultiplied() {
        for dark in [true, false] {
            let g = Glass::live(dark, 36);
            assert!(g.is_live());
            for pixel in g.field.as_chunks::<4>().0 {
                assert!(pixel[..3].iter().all(|v| *v <= pixel[3]));
                assert!((135..=195).contains(&pixel[3]));
            }
        }
    }
    #[test]
    fn fallback_blur_is_reversible_and_zero_reveals_the_actual_background() {
        let mut g = Glass::new(Bounds::default(), false, true, 65, 40);
        g.fixture = false;
        for (i, color) in g.original.iter_mut().enumerate() {
            *color = if i % COLS < COLS / 2 {
                [0.; 3]
            } else {
                [255.; 3]
            };
        }
        g.set_blur(0, false, 65);
        assert_eq!(g.field, Glass::live(false, 65).field);
        g.set_blur(40, false, 65);
        let medium = g.field.clone();
        let delta = |bytes: &[u8]| bytes[COLS * 2] - bytes[COLS * 2 - 4];
        g.set_blur(100, false, 65);
        assert!(delta(&medium) > delta(&g.field));
        g.set_blur(40, false, 65);
        assert_eq!(g.field, medium);
    }
    #[test]
    fn base_alpha_tracks_the_full_slider_without_click_through() {
        let mut g = Glass::live(false, 0);
        for (t, expected) in [(0, 255), (25, 191), (50, 128), (75, 64), (100, 1)] {
            g.retint(true, t);
            let (pixels, _) = g.field.as_chunks::<4>();
            assert!(pixels
                .iter()
                .all(|p| p[3] == expected && p[..3].iter().all(|&v| v <= p[3])));
        }
    }
}
