//! The tour illustrations are drawn at the monitor DPI, with the same app
//! icons and clock as the menu. No screenshots or browser engine are needed.
use super::*;
use crate::i18n::{
    apps::CALCULATOR,
    menus::{BG_BLUR, BG_TRANSPARENCY, GLASS},
    surface::ARKE,
};
use motion::Frame;

pub(super) const SKY: Rect = [411., 20., 465., 439.];
const CX: f32 = 643.5;
const WHITE: u32 = 0xffffffff;
const INK: u32 = 0xff172947;
const MUTED: u32 = 0xff485c7c;
const BLUE: u32 = 0xff215dc8;

// The animated portion sits entirely inside the opaque sky, away from the
// close button and the caption. Round outward at fractional DPI.
pub(super) fn damage(g: &Draft, scale: f32) -> RECT {
    let [l, t, r, b] = match (g.step, g.demo) {
        (Step::Intro, Demo::Search) => [486., 144., 801., 335.],
        (Step::Intro, Demo::Tiles) => [579., 197., 807., 358.],
        (Step::Intro, Demo::Effects) => [493., 126., 794., 353.],
        (Step::Intro, Demo::Genie) => [443., 100., 845., 376.],
        (Step::Launch, _) => [450., 101., 837., 342.],
    };
    RECT {
        left: (l * scale).floor() as i32,
        top: (t * scale).floor() as i32,
        right: (r * scale).ceil() as i32,
        bottom: (b * scale).ceil() as i32,
    }
}

fn alpha(color: u32, opacity: f32) -> u32 {
    (color & 0x00ffffff) | (((255. * opacity.clamp(0., 1.)).round() as u32) << 24)
}

pub(super) fn brand(d: &mut Draw) {
    d.grad([40., 30., 39., 39.], 11., 0xff189bf6, 0xff5144db);
    for (x, y, c) in [(48., 38., WHITE), (48., 51., 0xffbce6ff), (61., 51., WHITE)] {
        d.fill([x, y, 10., 10.], 2.7, c);
    }
    sparkle(d, 66., 43., 7.8, WHITE);
}

fn sparkle(d: &mut Draw, x: f32, y: f32, s: f32, c: u32) {
    let a = s * 0.23;
    d.polygon(
        &[
            [x, y - s],
            [x + a, y - a],
            [x + s, y],
            [x + a, y + a],
            [x, y + s],
            [x - a, y + a],
            [x - s, y],
            [x - a, y - a],
        ],
        c,
    );
}

fn landscape(d: &mut Draw, night: bool) {
    let [x, y, w, h] = SKY;
    let radius = 20.;
    let (top, bottom) = if night {
        (0xff172857, 0xff735baf)
    } else {
        (0xff406ac8, 0xffccdcff)
    };
    d.grad(SKY, radius, top, bottom);
    d.glow(
        SKY,
        radius,
        474.,
        122.,
        305.,
        if night { 0x80584fd1 } else { 0xc637adf6 },
        false,
    );
    d.glow(
        SKY,
        radius,
        791.,
        243.,
        303.,
        if night { 0xbbba6497 } else { 0xffffb0a2 },
        false,
    );
    d.glow(
        SKY,
        radius,
        714.,
        299.,
        185.,
        if night { 0x908e6eb3 } else { 0xffffdcaf },
        false,
    );
    d.glow(SKY, radius, 768., 108., 102., 0xb8fff1bc, false);
    d.fill([743., 83., 50., 50.], 25., 0xfffff4d6);
    for (a, b, s) in [
        (457., 75., 5.),
        (685., 49., 3.),
        (711., 98., 4.),
        (538., 63., 2.),
        (825., 159., 3.),
        (438., 215., 4.),
    ] {
        sparkle(d, a, b, s, 0xc4ffffff);
    }
    for n in 1..38 {
        let (a, b) = (
            435. + ((n * 97) % 397) as f32,
            40. + ((n * 73) % 166) as f32,
        );
        d.fill([a, b, 1.8, 1.8], 0.9, 0x77ffffff);
    }
    // Close the mountains along the same rounded lower edge as the sky.
    let mut ridge = |points: &[[f32; 2]], c| {
        let mut p = points.to_vec();
        for i in 0..=20 {
            let a = i as f32 * std::f32::consts::PI / 20.;
            let side = if i <= 10 { x + w - radius } else { x + radius };
            p.push([side + a.cos() * radius, y + h - radius + a.sin() * radius]);
        }
        d.polygon(&p, c);
    };
    ridge(
        &[
            [411., 251.],
            [450., 208.],
            [471., 226.],
            [506., 174.],
            [554., 222.],
            [605., 197.],
            [736., 254.],
            [832., 204.],
            [876., 239.],
        ],
        if night { 0xff5c559b } else { 0xff949ae0 },
    );
    ridge(
        &[
            [411., 269.],
            [488., 252.],
            [648., 323.],
            [774., 280.],
            [844., 260.],
            [876., 248.],
        ],
        if night { 0xff414383 } else { 0xff6378c8 },
    );
    ridge(
        &[
            [411., 313.],
            [477., 336.],
            [543., 341.],
            [699., 383.],
            [821., 355.],
            [876., 321.],
        ],
        if night { 0xff292d65 } else { 0xff3859a4 },
    );
    ridge(
        &[
            [411., 397.],
            [488., 420.],
            [551., 425.],
            [642., 415.],
            [734., 373.],
            [807., 348.],
            [876., 306.],
        ],
        if night { 0xff191f48 } else { 0xff203d81 },
    );
    let forest = if night { 0xff101936 } else { 0xff172f66 };
    ridge(
        &[
            [411., 340.],
            [455., 365.],
            [559., 399.],
            [683., 431.],
            [801., 423.],
            [876., 386.],
        ],
        forest,
    );
    if d.visible([410., 307., 120., 90.]) {
        for i in 0..22 {
            let t = i as f32 / 21.;
            let x = 420. + t * 100.;
            let y = 350. + t * 41.;
            let height = 12. + ((i * 37) % 29) as f32 * (1. - t * 0.8);
            for k in 0..3 {
                let b = y - k as f32 * height * 0.2;
                let width = height * (0.22 - k as f32 * 0.035);
                d.polygon(
                    &[[x - width, b], [x, b - height * 0.6], [x + width, b]],
                    forest,
                );
            }
        }
    }
    d.stroke(ui::inset(SKY, 0.5), radius, 0x35ffffff, 1.);
}

fn frosted(d: &mut Draw, r: Rect) {
    for (dy, a) in [(13., 0x12), (7., 0x18), (3., 0x18)] {
        d.fill([r[0], r[1] + dy, r[2], r[3]], 22., a << 24 | 0x142652);
    }
    d.grad(r, 22., 0xf7ffffff, 0xe1e8f1ff);
    d.stroke(ui::inset(r, 0.75), 21.5, 0xddffffff, 1.5);
}

pub(super) fn icon(u: &Ui, d: &mut Draw, m: &Model, name: &str, r: Rect, ch: char) {
    if let Some(app) = m.apps.iter().find(|a| a.is_named(name) && a.icon.is_some()) {
        u.app_icon(d, app, r);
    } else {
        d.glyph(ch, r, r[2] * 0.83, BLUE);
    }
}

fn search(
    u: &Ui,
    d: &mut Draw,
    m: &Model,
    query: &str,
    file: bool,
    caret: bool,
    (reveal, press): (f32, f32),
) {
    frosted(d, [477., 133., 333., 208.]);
    let bar = [492., 149., 303., 44.];
    d.fill(bar, 13., WHITE);
    d.stroke(bar, 13., 0xff73a2fb, 1.4);
    d.glyph('\u{e721}', [503., 149., 23., 44.], 16., BLUE);
    d.text(query, [536., 149., 167., 44.], 16., INK, false, false);
    if caret {
        let cursor = 537. + d.width(query, 16.);
        d.line(cursor, 162., cursor, 180., BLUE, 1.2);
    }
    d.text("Ctrl + K", [711., 149., 73., 44.], 12., MUTED, false, true);
    if reveal > 0. {
        let y = 204. + 9. * (1. - reveal);
        let row = [492., y, 303., 65.];
        d.fill(row, 12., alpha(0xffd9e9ff, reveal));
        d.stroke(row, 12., alpha(0xff669efe, press), 1.3);
        if file {
            d.glyph('\u{e8a5}', [506., y, 35., 65.], 27., alpha(BLUE, reveal));
        } else {
            // Bound the number of cached icon sizes, including fallback glyphs.
            let side = 27. + (8. * reveal).round();
            icon(
                u,
                d,
                m,
                "计算器",
                [523.5 - side * 0.5, y + 32.5 - side * 0.5, side, side],
                '\u{e8ef}',
            );
            if reveal < 1. {
                d.fill(
                    [501., y + 10., 45., 45.],
                    12.,
                    alpha(0xffeaf2ff, 1. - reveal),
                );
            }
        }
        let (title, hint) = if file {
            (t::SEARCH_FILES.get(), t::VIEW_ARKE.get())
        } else {
            (CALCULATOR.get(), t::ENTER.get())
        };
        d.fit_text(
            title,
            [555., y + 8., 192., 26.],
            15.,
            alpha(INK, reveal),
            true,
            false,
        );
        d.fit_text(
            hint,
            [555., y + 31., 190., 21.],
            12.,
            alpha(MUTED, reveal),
            false,
            false,
        );
        if !file {
            let key = [749., y + 15. + press * 2., 33., 32.];
            d.fill(key, 9., alpha(BLUE, press));
            d.glyph(
                '\u{e751}',
                key,
                16.,
                alpha(if press > 0.5 { WHITE } else { BLUE }, reveal),
            );
        }
    } else {
        d.fit_text(
            t::QUERY.get(),
            [492., 204., 303., 65.],
            14.,
            MUTED,
            false,
            true,
        );
    }
    d.glyph('\u{e8b7}', [505., 273., 27., 58.], 18., BLUE);
    d.fit_text(ARKE.get(), [542., 273., 135., 58.], 14., BLUE, true, false);
    let highlight = if file { press } else { 0. };
    let shortcut = [684., 287. + highlight * 2., 95., 30.];
    d.fill(shortcut, 9., alpha(BLUE, highlight));
    d.text(
        "Ctrl + Enter",
        shortcut,
        12.,
        if highlight > 0.5 { WHITE } else { MUTED },
        false,
        true,
    );
}

fn tiles(u: &Ui, d: &mut Draw, m: &Model, drag: f32, shift: f32, lift: f32) {
    frosted(d, [490., 108., 307., 249.]);
    d.fit_text(
        t::FAVORITES.get(),
        [509., 114., 222., 43.],
        14.,
        INK,
        true,
        false,
    );
    d.glyph('\u{e70f}', [746., 114., 33., 43.], 14., BLUE);
    let clock = [507., 160., 179., 83.];
    if d.visible(clock) {
        clock::paint(d, clock, 12., &u.now);
    }
    for (x, y, name, ch) in [
        (694., 160., "计算器", '\u{e8ef}'),
        (507., 251., "记事本", '\u{e70b}'),
        (694. - 93. * shift, 251., "设置", '\u{e713}'),
    ] {
        let r = [x, y, 85., 83.];
        d.fill(r, 12., 0xaaffffff);
        d.stroke(r, 12., WHITE, 1.);
        icon(u, d, m, name, [x + 24., y + 23., 37., 37.], ch);
    }

    let x = 601. + 93. * drag;
    let y = 251. - 17. * lift - 14. * (drag * std::f32::consts::PI).sin();
    let tile = ui::inset([x, y, 85., 83.], -3. * lift);
    for (dy, opacity) in [(12., 0.09), (7., 0.11), (3., 0.14)] {
        let [a, b, w, h] = tile;
        d.fill([a, b + dy, w, h], 13., alpha(0x00163279, lift * opacity));
    }
    d.grad(tile, 13., WHITE, 0xffe4efff);
    d.stroke(tile, 13., 0xff559ffc, 2.);
    icon(
        u,
        d,
        m,
        "文件资源管理器",
        [x + 24., y + 23., 37., 37.],
        '\u{e8b7}',
    );
    let handle = [x + 63., y + 59., 31., 31.];
    d.fill(ui::inset(handle, -1.5), 17., WHITE);
    d.fill(handle, 16., BLUE);
    d.glyph('\u{e7c2}', handle, 18., WHITE);
}

fn effects(d: &mut Draw, transparency: f32, blur: f32, active: f32) {
    // Keep this example independent of the compositor and of real preferences.
    // Layer a softened sky over the crisp ridge as the blur handle moves.
    let card = [498., 131., 291., 215.];
    let haze = blur * 0.01;
    d.grad(card, 22., 0x77bdedff, 0x77ffcbdc);
    d.fill(card, 22., alpha(0xffdfe7ff, 0.91 * haze));
    d.glow(card, 22., 741., 199., 85. + haze * 113., 0x9bffdbb2, false);
    d.glow(card, 22., 571., 238., 110. + haze * 70., 0x8db5edff, false);
    d.fill(card, 22., alpha(WHITE, 1. - 0.009 * transparency));
    d.stroke(ui::inset(card, 0.75), 21.5, 0xeaffffff, 1.5);
    d.glyph('\u{e790}', [512., 138., 35., 55.], 18., BLUE);
    d.fit_text(GLASS.get(), [554., 138., 166., 55.], 16., INK, true, false);
    d.fill([728., 156., 40., 21.], 11., 0xff3974e9);
    d.fill([750., 159., 15., 15.], 8., WHITE);
    for (y, title, value, power) in [
        (202., BG_TRANSPARENCY.get(), transparency, 1. - active),
        (271., BG_BLUR.get(), blur, active),
    ] {
        d.fit_text(title, [520., y, 194., 26.], 13., INK, false, false);
        d.text(
            &format!("{:.0}%", value),
            [721., y, 52., 26.],
            13.,
            BLUE,
            true,
            true,
        );
        let w = 246. * value / 100.;
        let x = 521. + w;
        let cy = y + 43.5;
        d.glow(card, 22., x, cy, 56. * power, 0xb6ffffff, false);
        d.fill([521., cy - 2.5, 246., 5.], 2.5, 0xa289a3ca);
        d.fill([521., cy - 2.5, w, 5.], 2.5, 0xff387cf6);
        d.fill(
            [x - 17., cy - 17., 34., 34.],
            17.,
            alpha(BLUE, 0.19 * power),
        );
        d.fill([x - 10., cy - 10., 20., 20.], 10., WHITE);
        d.fill([x - 6., cy - 6., 12., 12.], 6., 0xff387cf6);
    }
}

fn keycap(d: &mut Draw, cx: f32, win: bool, pressed: f32) {
    let dy = 7. * pressed;
    let r = [cx - 52., 175. + dy, 104., 85.];
    d.fill([cx - 52., 188., 104., 85.], 18., 0x38213877);
    d.grad([cx - 52., 182., 104., 85.], 18., 0xffdfebff, 0xffa1bce9);
    d.grad(r, 18., WHITE, 0xffe4efff);
    d.fill(r, 18., alpha(0xff8fbfff, 0.53 * pressed));
    d.stroke(r, 18., 0xefffffff, 1.5);
    if win {
        for x in [cx - 17., cx + 1.] {
            for y in [201., 219.] {
                d.fill([x, y + dy, 16., 16.], 0.7, 0xff306ce2);
            }
        }
    } else {
        d.text("Ctrl", r, 25., INK, true, true);
    }
}

fn keyboard(d: &mut Draw, replace: bool, ctrl: f32, win: f32, ripple: f32) {
    let x = if replace { CX } else { CX + 83. };
    let key = [x - 52., 175., 104., 85.];
    if ripple > 0. && ripple < 1. {
        let wave = ui::inset(key, -4. - 39. * ripple);
        d.stroke(
            wave,
            22. + 39. * ripple,
            alpha(WHITE, 0.82 * (1. - ripple)),
            2.2,
        );
        for (dx, dy, size) in [(-55., -53., 7.), (63., -34., 10.), (54., 53., 6.)] {
            let k = 1. + ripple * 0.51;
            sparkle(
                d,
                x + dx * k,
                218. + dy * k,
                size * (std::f32::consts::PI * ripple).sin(),
                WHITE,
            );
        }
    }
    if !replace {
        keycap(d, CX - 83., false, ctrl);
        d.text("+", [CX - 22., 177., 44., 85.], 31., WHITE, true, true);
    }
    keycap(d, x, true, win);
    let text = if replace {
        t::PRESS_WIN.get()
    } else {
        t::PRESS_CTRL_WIN.get()
    };
    d.glow(SKY, 20., CX, 324., 202., 0x6324418c, false);
    d.fit_text(text, [420., 301., 447., 46.], 22., WHITE, true, true);
}

pub(super) fn paint(u: &mut Ui, d: &mut Draw, m: &Model) {
    landscape(d, u.dark);
    let caption = match u.guide.frame(u.prefs.genie_speed) {
        Frame::Search {
            query,
            file,
            caret,
            reveal,
            press,
        } => {
            search(u, d, m, query, file, caret, (reveal, press));
            t::ARKE_CAPTION.get()
        }
        Frame::Tiles { drag, shift, lift } => {
            tiles(u, d, m, drag, shift, lift);
            t::TILES_CAPTION.get()
        }
        Frame::Glass {
            transparency,
            blur,
            active,
        } => {
            effects(d, transparency, blur, active);
            t::GLASS_CAPTION.get()
        }
        Frame::Genie {
            progress,
            align,
            press,
        } => {
            preview::paint(u, d, m, progress, align, press);
            // The interactive speed control is painted with the other hit
            // targets, outside the area repainted on each animation tick.
            return;
        }
        Frame::Keys { ctrl, win, ripple } => {
            keyboard(d, u.guide.replace, ctrl, win, ripple);
            if u.guide.replace {
                t::REPLACE_CAPTION.get()
            } else {
                t::KEEP_CAPTION.get()
            }
        }
    };
    d.fit_text(caption, [420., 393., 447., 34.], 13.5, WHITE, false, true);
}
