//! The Genie tour draws a small, illustrative menu once and reuses the real
//! projection for both alignments. No personal tile layout or profile is read.
use super::*;
use crate::panel::Surface;

const W: f32 = 294.;
const H: f32 = 208.;
const TOP: f32 = 108.;
const BUTTON_Y: f32 = 351.;
const WHITE: u32 = 0xffffffff;
const INK: u32 = 0xff264271;

pub struct Preview {
    menu: Surface,
    frame: Surface,
    scale: f32,
    minute: u16,
    language: Language,
    apps: usize,
}

impl Preview {
    fn new(u: &Ui, m: &Model, scale: f32) -> windows::core::Result<Self> {
        let px = |v: f32| (v * scale).round() as i32;
        let mut menu = Surface::new(px(W), px(H))?;
        let mut d = Draw::new(&menu, None, draw::Backend::Dc)?;
        d.begin(scale, None);
        d.clear(0);
        miniature(u, &mut d, m);
        d.end(&mut menu)?;
        Ok(Self {
            menu,
            frame: Surface::new(px(W), px(BUTTON_Y - TOP))?,
            scale,
            minute: u.now.wMinute,
            language: i18n::current(),
            apps: m.apps.len(),
        })
    }
}

fn miniature(u: &Ui, d: &mut Draw, m: &Model) {
    let panel = [0., 0., W, H];
    d.grad(panel, 13., 0xf2caedff, 0xf2d3d3ff);
    d.glow(panel, 13., 269., 65., 173., 0x99fce3fc, false);
    d.stroke(ui::inset(panel, 0.7), 12.5, 0xdcffffff, 1.4);
    d.fill([9., 9., 246., 25.], 13., 0xbaffffff);
    d.glyph('\u{e721}', [12., 9., 25., 25.], 12., 0xff306cde);
    d.text("Luma", [38., 9., 76., 25.], 12., INK, true, false);
    d.text("Ctrl K", [206., 9., 45., 25.], 9., INK, false, true);
    d.fill([260., 9., 25., 25.], 13., 0xbbffffff);
    d.glyph('\u{e713}', [260., 9., 25., 25.], 14., INK);

    d.fill([9., 41., 82., 130.], 9., 0x91ffffff);
    for (i, (name, glyph, width)) in [
        ("文件资源管理器", '\u{e8b7}', 39.),
        ("记事本", '\u{e70b}', 32.),
        ("计算器", '\u{e8ef}', 43.),
        ("画图", '\u{e790}', 28.),
        ("设置", '\u{e713}', 36.),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 50. + i as f32 * 24.;
        art::icon(u, d, m, name, [17., y, 16., 16.], glyph);
        d.fill([39., y + 6., width, 4.], 2., 0x70456089);
    }
    clock::paint(d, [98., 41., 123., 62.], 9., &u.now);
    for (x, y, name, ch) in [
        (226., 41., "计算器", '\u{e8ef}'),
        (98., 108., "记事本", '\u{e70b}'),
        (162., 108., "文件资源管理器", '\u{e8b7}'),
        (226., 108., "画图", '\u{e790}'),
    ] {
        let tile = [x, y, 59., 62.];
        d.fill(tile, 9., 0x99ffffff);
        d.stroke(tile, 9., WHITE, 1.);
        art::icon(u, d, m, name, [x + 14., y + 15., 32., 32.], ch);
    }
    d.grad([10., 178., 21., 21.], 11., 0xff409cff, 0xff4d4adb);
    d.glyph('\u{e77b}', [10., 178., 21., 21.], 11., WHITE);
    d.fill([94., 178., 106., 21.], 11., 0x95ffffff);
    for (i, ch) in ['\u{e7f4}', '\u{e896}', '\u{e8a5}', '\u{eb9f}']
        .into_iter()
        .enumerate()
    {
        d.glyph(ch, [99. + i as f32 * 24., 178., 24., 21.], 11., INK);
    }
    d.glyph('\u{e7e8}', [260., 176., 25., 25.], 13., INK);
}

pub(super) fn paint(u: &mut Ui, d: &mut Draw, m: &Model, progress: f32, align: f32, press: f32) {
    let button = 475. + 114. * align;
    let bar = [449., 331., 389., 40.];
    d.grad(bar, 13., 0xf5f6faff, 0xedd4e1ff);
    d.stroke(bar, 13., 0xbbffffff, 1.);
    for (i, (name, glyph)) in [
        ("文件资源管理器", '\u{e8b7}'),
        ("记事本", '\u{e70b}'),
        ("设置", '\u{e713}'),
    ]
    .into_iter()
    .enumerate()
    {
        art::icon(
            u,
            d,
            m,
            name,
            [button + 25. + i as f32 * 36., 340., 22., 22.],
            glyph,
        );
    }
    d.glyph('\u{e701}', [773., 331., 25., 40.], 14., INK);
    d.glyph('\u{e767}', [798., 331., 25., 40.], 14., INK);
    if progress > 0. {
        let left = 452. + 45. * align;
        let scale = u.scale.clamp(1., 2.);
        if u.guide_preview.as_ref().is_none_or(|v| {
            v.scale != scale
                || v.minute != u.now.wMinute
                || v.language != i18n::current()
                || v.apps != m.apps.len()
        }) {
            u.guide_preview = Preview::new(u, m, scale).ok();
        }
        if let Some(v) = &mut u.guide_preview {
            let x = ((button - left) * scale).round() as i32;
            if genie::preview(&mut v.menu, &mut v.frame, x, progress) {
                let (w, h) = (v.frame.w as u32, v.frame.h as u32);
                d.update_image(v.frame.pixels(), w, h, [left, TOP, W, BUTTON_Y - TOP]);
            }
        }
    }
    // Keep Start on top of the narrowing neck, as on the real taskbar.
    let key = [button - 16., BUTTON_Y - 16., 32., 32.];
    d.fill(key, 9., 0xbdffffff);
    d.glow(key, 9., button, BUTTON_Y, 28. * press, 0xbb80bcff, false);
    let side = 9.5 - 1.5 * press;
    for x in [button - side - 0.8, button + 0.8] {
        for y in [BUTTON_Y - side - 0.8, BUTTON_Y + 0.8] {
            d.grad([x, y, side, side], 0.6, 0xff219dfb, 0xff1164dc);
        }
    }
}
