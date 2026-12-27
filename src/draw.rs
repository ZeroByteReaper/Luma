//! Draw in DIPs into a premultiplied BGRA bitmap. Only changed pixels are
//! copied to the retained Win32 surface, including the old glow on mouse leave.
use crate::{catalog::Icon, panel::Surface};
use std::{
    collections::HashMap,
    sync::{Arc, Weak},
};
use windows::{
    core::{w, Interface, Result},
    Win32::{
        Foundation::RECT,
        Graphics::{
            Direct2D::{Common::*, *},
            DirectWrite::*,
            Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM,
            Imaging::*,
        },
        System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER},
    },
};
use windows_numerics::Vector2;

pub type Color = u32; // 0xAARRGGBB (straight alpha)
pub type Rect = [f32; 4]; // x, y, width, height

const PIXEL_FORMAT: D2D1_PIXEL_FORMAT = D2D1_PIXEL_FORMAT {
    format: DXGI_FORMAT_B8G8R8A8_UNORM,
    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
};

fn color(c: Color) -> D2D1_COLOR_F {
    let [a, r, g, b] = c.to_be_bytes().map(|v| v as f32 / 255.);
    D2D1_COLOR_F { r, g, b, a }
}
fn rect([x, y, w, h]: Rect) -> D2D_RECT_F {
    D2D_RECT_F {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}
fn round(r: Rect, radius: f32) -> D2D1_ROUNDED_RECT {
    let radius = radius.min(r[2].min(r[3]) * 0.5).max(0.);
    D2D1_ROUNDED_RECT {
        rect: rect(r),
        radiusX: radius,
        radiusY: radius,
    }
}
fn point(x: f32, y: f32) -> Vector2 {
    Vector2 { X: x, Y: y }
}

#[derive(Clone, Copy, Eq, PartialEq, Hash)]
struct Font {
    size: u32,
    bold: bool,
    center: bool,
    symbol: bool,
}

type IconKey = (*const Icon, u32, u32);

struct Paragraph {
    text: String,
    width: f32,
    size: f32,
    layout: IDWriteTextLayout,
    height: f32,
}

// Text layouts are device independent. They can survive a short hide without
// keeping either large bitmap or any render-target-dependent object alive.
pub struct TextCache {
    write: IDWriteFactory,
    fonts: HashMap<Font, IDWriteTextFormat>,
    layouts: HashMap<(Font, String, u32, u32), IDWriteTextLayout>,
    widths: HashMap<(Font, String), f32>,
    language: crate::i18n::Language,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Backend {
    #[default]
    Bitmap,
    Dc,
}

pub struct Draw {
    factory: ID2D1Factory,
    text_cache: TextCache,
    // Keep only the current wrapped paragraph. It expires with the bitmap.
    paragraph: Option<Paragraph>,
    target: ID2D1RenderTarget,
    bitmap: Option<IWICBitmap>,
    brush: ID2D1SolidColorBrush,
    gradients: HashMap<(Color, Color), ID2D1LinearGradientBrush>,
    glows: HashMap<Color, ID2D1RadialGradientBrush>,
    // A weak reference prevents address reuse while letting the catalog drop
    // its pixel buffer as soon as an app disappears.
    icons: HashMap<IconKey, (Weak<Icon>, ID2D1Bitmap)>,
    damage: Option<(RECT, Rect)>,
    scale: f32,
    image_buffer: Option<ID2D1Bitmap>,
}
impl Draw {
    pub fn new(surface: &Surface, cached: Option<TextCache>, backend: Backend) -> Result<Self> {
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                pixelFormat: PIXEL_FORMAT,
                ..Default::default()
            };
            let (target, bitmap) = match backend {
                Backend::Bitmap => {
                    let images: IWICImagingFactory =
                        CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
                    let image = images.CreateBitmap(
                        surface.w as _,
                        surface.h as _,
                        &GUID_WICPixelFormat32bppPBGRA,
                        WICBitmapCacheOnLoad,
                    )?;
                    (
                        factory.CreateWicBitmapRenderTarget(&image, &props)?,
                        Some(image),
                    )
                }
                Backend::Dc => {
                    // Compatibility path if WIC is unavailable or a copy fails.
                    let dc = factory.CreateDCRenderTarget(&props)?;
                    dc.BindDC(
                        surface.dc,
                        &RECT {
                            left: 0,
                            top: 0,
                            right: surface.w,
                            bottom: surface.h,
                        },
                    )?;
                    (dc.cast::<ID2D1RenderTarget>()?, None)
                }
            };
            let text_cache = match cached {
                Some(cache) => cache,
                None => TextCache {
                    write: DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?,
                    fonts: HashMap::new(),
                    layouts: HashMap::new(),
                    widths: HashMap::new(),
                    language: crate::i18n::current(),
                },
            };
            target.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let brush = target.CreateSolidColorBrush(&color(0), None)?;
            Ok(Self {
                factory,
                text_cache,
                paragraph: None,
                target,
                bitmap,
                brush,
                gradients: HashMap::new(),
                glows: HashMap::new(),
                icons: HashMap::new(),
                damage: None,
                scale: 1.,
                image_buffer: None,
            })
        }
    }
    pub fn into_text_cache(self) -> TextCache {
        self.text_cache
    }
    pub fn begin(&mut self, scale: f32, dirty: Option<RECT>) {
        let language = crate::i18n::current();
        if self.text_cache.language != language {
            self.text_cache.language = language;
            self.text_cache.fonts.clear();
            self.text_cache.layouts.clear();
            self.text_cache.widths.clear();
            self.paragraph = None;
        }
        unsafe {
            if dirty.is_none() {
                self.target.SetDpi(96. * scale, 96. * scale);
                self.scale = scale;
            }
            self.target.BeginDraw();
        }
        self.damage = dirty.map(|r| {
            (
                r,
                [
                    r.left as f32 / scale,
                    r.top as f32 / scale,
                    (r.right - r.left) as f32 / scale,
                    (r.bottom - r.top) as f32 / scale,
                ],
            )
        });
        if let Some((_, r)) = self.damage {
            self.clip(r);
        }
    }
    pub fn partial(&self) -> bool {
        self.damage.is_some()
    }
    pub fn visible(&self, [x, y, w, h]: Rect) -> bool {
        self.damage.is_none_or(|(_, [l, t, width, height])| {
            x + w + 3. >= l && y + h + 3. >= t && x - 3. <= l + width && y - 3. <= t + height
        })
    }
    pub fn end(&mut self, surface: &mut Surface) -> Result<()> {
        let damage = self.damage.take();
        if damage.is_some() {
            self.pop();
        }
        unsafe {
            self.target.EndDraw(None, None)?;
        }
        if let Some(bitmap) = &self.bitmap {
            surface.copy_bitmap(bitmap, damage.map(|(pixels, _)| pixels))?;
        }
        Ok(())
    }
    pub fn clear(&mut self, c: Color) {
        unsafe { self.target.Clear(Some(&color(c))) }
    }
    /// Clear through the previously drawn menu, not through the desktop.
    /// Clear respects axis-aligned clips. Narrow bands form just the two
    /// rounded caps, leaving the central portion a single rectangular clear.
    pub fn replace_panel(&mut self, [x, y, w, h]: Rect, radius: f32, c: Color) {
        let radius = radius.min(w * 0.5).min(h * 0.5);
        if h > 2. * radius {
            self.clip([x, y + radius, w, h - 2. * radius]);
            self.clear(c);
            self.pop();
        }
        let steps = radius.ceil() as usize;
        for i in 0..steps {
            let v = radius * i as f32 / steps as f32;
            let delta = radius / steps as f32;
            let dy = radius - v - 0.5 * delta;
            let dx = radius - (radius * radius - dy * dy).sqrt();
            for top in [y + v, y + h - v - delta] {
                self.clip([x + dx, top, w - dx * 2., delta]);
                self.clear(c);
                self.pop();
            }
        }
    }
    pub fn clip(&self, r: Rect) {
        unsafe {
            self.target
                .PushAxisAlignedClip(&rect(r), D2D1_ANTIALIAS_MODE_ALIASED)
        }
    }
    pub fn pop(&self) {
        unsafe { self.target.PopAxisAlignedClip() }
    }
    pub fn fill(&mut self, r: Rect, radius: f32, c: Color) {
        unsafe {
            self.brush.SetColor(&color(c));
            self.target
                .FillRoundedRectangle(&round(r, radius), &self.brush);
        }
    }
    pub fn stroke(&mut self, r: Rect, radius: f32, c: Color, thick: f32) {
        unsafe {
            self.brush.SetColor(&color(c));
            self.target
                .DrawRoundedRectangle(&round(r, radius), &self.brush, thick, None);
        }
    }
    pub fn line(&mut self, x: f32, y: f32, xx: f32, yy: f32, c: Color, thick: f32) {
        unsafe {
            self.brush.SetColor(&color(c));
            self.target
                .DrawLine(point(x, y), point(xx, yy), &self.brush, thick, None);
        }
    }
    pub fn polygon(&mut self, points: &[[f32; 2]], c: Color) {
        if points.len() < 3 {
            return;
        }
        unsafe {
            let Ok(path) = self.factory.CreatePathGeometry() else {
                return;
            };
            let Ok(sink) = path.Open() else { return };
            sink.BeginFigure(point(points[0][0], points[0][1]), D2D1_FIGURE_BEGIN_FILLED);
            for &[x, y] in &points[1..] {
                sink.AddLine(point(x, y))
            }
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            if sink.Close().is_ok() {
                self.brush.SetColor(&color(c));
                self.target.FillGeometry(&path, &self.brush, None);
            }
        }
    }
    fn stops(&self, a: Color, b: Color) -> Result<ID2D1GradientStopCollection> {
        unsafe {
            self.target.CreateGradientStopCollection(
                &[
                    D2D1_GRADIENT_STOP {
                        position: 0.,
                        color: color(a),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 1.,
                        color: color(b),
                    },
                ],
                D2D1_GAMMA_2_2,
                D2D1_EXTEND_MODE_CLAMP,
            )
        }
    }
    pub fn grad(&mut self, r: Rect, radius: f32, top: Color, bottom: Color) {
        let start = point(r[0], r[1]);
        let end = point(r[0], r[1] + r[3]);
        unsafe {
            let key = (top, bottom);
            let brush = if let Some(b) = self.gradients.get(&key) {
                b.SetStartPoint(start);
                b.SetEndPoint(end);
                b
            } else {
                let Ok(stops) = self.stops(top, bottom) else {
                    return;
                };
                let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                    startPoint: start,
                    endPoint: end,
                };
                let Ok(b) = self.target.CreateLinearGradientBrush(&props, None, &stops) else {
                    return;
                };
                if self.gradients.len() >= 48 {
                    self.gradients.clear()
                }
                self.gradients.entry(key).or_insert(b)
            };
            self.target.FillRoundedRectangle(&round(r, radius), brush);
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn glow(
        &mut self,
        r: Rect,
        radius: f32,
        x: f32,
        y: f32,
        range: f32,
        c: Color,
        stroke: bool,
    ) {
        if range <= 0. {
            return;
        }
        let center = point(x, y);
        unsafe {
            let brush = if let Some(b) = self.glows.get(&c) {
                b.SetCenter(center);
                b.SetRadiusX(range);
                b.SetRadiusY(range);
                b
            } else {
                let Ok(stops) = self.stops(c, c & 0x00ffffff) else {
                    return;
                };
                let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                    center,
                    radiusX: range,
                    radiusY: range,
                    ..Default::default()
                };
                let Ok(b) = self.target.CreateRadialGradientBrush(&props, None, &stops) else {
                    return;
                };
                if self.glows.len() >= 24 {
                    self.glows.clear()
                }
                self.glows.entry(c).or_insert(b)
            };
            if stroke {
                self.target
                    .DrawRoundedRectangle(&round(r, radius), brush, 2., None);
            } else {
                self.target.FillRoundedRectangle(&round(r, radius), brush);
            }
        }
    }
    fn font(&mut self, key: Font) -> Result<&IDWriteTextFormat> {
        use std::collections::hash_map::Entry;
        if self.text_cache.fonts.len() >= 64 {
            self.text_cache.fonts.clear()
        }
        match self.text_cache.fonts.entry(key) {
            Entry::Occupied(e) => Ok(e.into_mut()),
            Entry::Vacant(e) => unsafe {
                let name = if key.symbol {
                    w!("Segoe Fluent Icons")
                } else {
                    w!("Segoe UI")
                };
                let weight = if key.bold {
                    DWRITE_FONT_WEIGHT_SEMI_BOLD
                } else {
                    DWRITE_FONT_WEIGHT_NORMAL
                };
                let f = self.text_cache.write.CreateTextFormat(
                    name,
                    None,
                    weight,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    f32::from_bits(key.size),
                    &windows::core::HSTRING::from(self.text_cache.language.tag()),
                )?;
                f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                if key.center {
                    f.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?;
                }
                f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                if !key.symbol {
                    let trim = DWRITE_TRIMMING {
                        granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                        ..Default::default()
                    };
                    let sign = self.text_cache.write.CreateEllipsisTrimmingSign(&f)?;
                    f.SetTrimming(&trim, &sign)?;
                }
                Ok(e.insert(f))
            },
        }
    }
    /// Keep trailing whitespace in caret measurements.
    pub fn width(&mut self, s: &str, size: f32) -> f32 {
        self.measure(s, size, false)
    }
    fn measure(&mut self, s: &str, size: f32, bold: bool) -> f32 {
        if s.is_empty() {
            return 0.;
        }
        let key = Font {
            size: size.to_bits(),
            bold,
            center: false,
            symbol: false,
        };
        // Short labels recur on every hover. Keep the cache bounded, including
        // when the user pastes a long search query or moves the text caret.
        let id = (s.len() <= 160).then(|| (key, s.to_owned()));
        if let Some(w) = id.as_ref().and_then(|k| self.text_cache.widths.get(k)) {
            return *w;
        }
        let Ok(font) = self.font(key).cloned() else {
            return 0.;
        };
        let utf16: Vec<_> = s.encode_utf16().collect();
        unsafe {
            let Ok(layout) =
                self.text_cache
                    .write
                    .CreateTextLayout(&utf16, &font, 100_000., size * 3.)
            else {
                return 0.;
            };
            let mut metrics = DWRITE_TEXT_METRICS::default();
            let _ = layout.GetMetrics(&mut metrics);
            if let Some(id) = id {
                if self.text_cache.widths.len() >= 128 {
                    self.text_cache.widths.clear();
                }
                self.text_cache
                    .widths
                    .insert(id, metrics.widthIncludingTrailingWhitespace);
            }
            metrics.widthIncludingTrailingWhitespace
        }
    }
    /// Keep translated control captions readable in a single line. Use the same
    /// DirectWrite weight as the final text, and retain ellipsis for outliers.
    pub fn fit_text(&mut self, s: &str, r: Rect, size: f32, c: Color, bold: bool, center: bool) {
        if !self.visible(r) || r[2] <= 0. {
            return;
        }
        let width = self.measure(s, size, bold);
        let size = if width > r[2] {
            let fitted = (size * (r[2] - 1.) / width * 2.).floor() * 0.5;
            fitted.max(10.5).min(size)
        } else {
            size
        };
        self.text(s, r, size, c, bold, center);
    }
    /// Wrap at Unicode line breaks and return the total scrollable text height.
    /// Only the viewport changes on scroll, so reuse the native layout.
    pub fn paragraph(
        &mut self,
        s: &str,
        view: Rect,
        size: f32,
        c: Color,
        scroll: f32,
    ) -> Result<f32> {
        let [x, y, width, height] = view;
        if self
            .paragraph
            .as_ref()
            .is_none_or(|p| p.width != width || p.size != size || p.text != s)
        {
            let font = self
                .font(Font {
                    size: size.to_bits(),
                    bold: false,
                    center: false,
                    symbol: false,
                })?
                .clone();
            let utf16: Vec<_> = s.encode_utf16().collect();
            let mut metrics = DWRITE_TEXT_METRICS::default();
            // DirectWrite copies the UTF-16 input and formatting into the layout.
            // Change only the new layout, leaving the shared label font untouched.
            let layout = unsafe {
                let layout = self
                    .text_cache
                    .write
                    .CreateTextLayout(&utf16, &font, width, 1_000_000.)?;
                layout.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR)?;
                layout.SetTrimming(&DWRITE_TRIMMING::default(), None)?;
                layout.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP)?;
                layout.SetLineSpacing(
                    DWRITE_LINE_SPACING_METHOD_UNIFORM,
                    size * 1.6,
                    size * 1.2,
                )?;
                layout.GetMetrics(&mut metrics)?;
                layout
            };
            self.paragraph = Some(Paragraph {
                text: s.to_owned(),
                width,
                size,
                layout,
                height: metrics.height.ceil(),
            });
        }
        let paragraph = self.paragraph.as_ref().unwrap();
        let full = paragraph.height;
        if self.visible(view) {
            let offset = scroll.clamp(0., (full - height).max(0.));
            self.clip(view);
            unsafe {
                self.brush.SetColor(&color(c));
                self.target.DrawTextLayout(
                    point(x, y - offset),
                    &paragraph.layout,
                    &self.brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                );
            }
            self.pop();
        }
        Ok(full)
    }
    fn label(&mut self, s: &str, r: Rect, c: Color, key: Font) {
        if s.is_empty() || r[2] <= 0. || r[3] <= 0. || !self.visible(r) {
            return;
        }
        let id = (key, s.to_owned(), r[2].to_bits(), r[3].to_bits());
        unsafe {
            let layout = if let Some(l) = self.text_cache.layouts.get(&id) {
                l
            } else {
                let Ok(font) = self.font(key).cloned() else {
                    return;
                };
                let utf16: Vec<_> = s.encode_utf16().collect();
                let Ok(l) = self
                    .text_cache
                    .write
                    .CreateTextLayout(&utf16, &font, r[2], r[3])
                else {
                    return;
                };
                if self.text_cache.layouts.len() >= 256 {
                    self.text_cache.layouts.clear()
                }
                self.text_cache.layouts.entry(id).or_insert(l)
            };
            self.brush.SetColor(&color(c));
            self.target.DrawTextLayout(
                point(r[0], r[1]),
                layout,
                &self.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
            );
        }
    }
    pub fn text(&mut self, s: &str, r: Rect, size: f32, c: Color, bold: bool, center: bool) {
        self.label(
            s,
            r,
            c,
            Font {
                size: size.to_bits(),
                bold,
                center,
                symbol: false,
            },
        );
    }
    pub fn glyph(&mut self, ch: char, r: Rect, size: f32, c: Color) {
        self.label(
            ch.encode_utf8(&mut [0; 4]),
            r,
            c,
            Font {
                size: size.to_bits(),
                bold: false,
                center: true,
                symbol: true,
            },
        );
    }
    fn bitmap(&self, pixels: &[u8], w: u32, h: u32) -> Option<ID2D1Bitmap> {
        let pitch = w.checked_mul(4)?;
        if w == 0 || h == 0 || pixels.len() != (pitch as usize).checked_mul(h as usize)? {
            return None;
        }
        unsafe {
            self.target
                .CreateBitmap(
                    D2D_SIZE_U {
                        width: w,
                        height: h,
                    },
                    Some(pixels.as_ptr().cast()),
                    pitch,
                    &D2D1_BITMAP_PROPERTIES {
                        pixelFormat: PIXEL_FORMAT,
                        dpiX: 96.,
                        dpiY: 96.,
                    },
                )
                .ok()
        }
    }
    fn paint_bitmap(&self, b: &ID2D1Bitmap, r: Rect) {
        unsafe {
            self.target.DrawBitmap(
                b,
                Some(&rect(r)),
                1.,
                D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                None,
            );
        }
    }
    pub fn icon(&mut self, icon: &Arc<Icon>, [x, y, w, h]: Rect) {
        // Align both edges to physical pixels. Otherwise a half-pixel tile
        // origin makes Direct2D filter the already downsampled icon again.
        let scale = self.scale;
        let width = (w * scale).round();
        let height = (h * scale).round();
        if width < 1. || height < 1. || icon.w == 0 || icon.h == 0 {
            return;
        }
        let r = [
            (x * scale).round() / scale,
            (y * scale).round() / scale,
            width / scale,
            height / scale,
        ];
        let w = (width as u32).min(icon.w);
        let h = (height as u32).min(icon.h);
        let key = (Arc::as_ptr(icon), w, h);
        if let Some((_, b)) = self.icons.get(&key) {
            self.paint_bitmap(b, r);
            return;
        }
        let resized;
        let pixels = if w == icon.w && h == icon.h {
            &icon.pixels
        } else {
            resized = icon.downsample(w, h);
            &resized
        };
        let Some(b) = self.bitmap(pixels, w, h) else {
            return;
        };
        self.paint_bitmap(&b, r);
        if self.icons.len() >= 128 {
            self.icons.retain(|_, (weak, _)| weak.strong_count() > 0);
        }
        if self.icons.len() >= 128 {
            self.icons.clear()
        }
        self.icons.insert(key, (Arc::downgrade(icon), b));
    }
    pub fn image(&mut self, pixels: &[u8], w: u32, h: u32, r: Rect) {
        if let Some(b) = &self.image_buffer {
            // The tint field only changes on a full frame. Avoid a synchronous
            // CopyFromMemory while compositing a pointer highlight.
            if self.partial() {
                self.paint_bitmap(b, r);
                return;
            }
        }
        self.update_image(pixels, w, h, r);
    }
    // Unlike the glass tint, a guide illustration changes on partial paints.
    pub fn update_image(&mut self, pixels: &[u8], w: u32, h: u32, r: Rect) {
        if let Some(b) = &self.image_buffer {
            unsafe {
                let size = b.GetPixelSize();
                if size.width == w
                    && size.height == h
                    && (w as usize)
                        .checked_mul(h as usize)
                        .and_then(|v| v.checked_mul(4))
                        == Some(pixels.len())
                    && b.CopyFromMemory(None, pixels.as_ptr().cast(), w * 4)
                        .is_ok()
                {
                    self.paint_bitmap(b, r);
                    return;
                }
            }
        }
        if let Some(b) = self.bitmap(pixels, w, h) {
            self.paint_bitmap(&b, r);
            self.image_buffer = Some(b);
        }
    }
}
