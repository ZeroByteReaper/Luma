//! Popup content shares the panel's render target, pixel scale and hit testing.
use crate::{
    draw::{Color, Draw, Rect},
    guide,
    i18n::{menus as t, Text},
    layout,
    ui::*,
    Model, ACTIVE,
};
mod updates;

// Measure related captions together so toggles don't move the hit targets.
fn widest(d: &mut Draw, size: f32, labels: &[Text]) -> f32 {
    labels
        .iter()
        .map(|s| d.width(s.get(), size))
        .fold(0., f32::max)
        .ceil()
}

fn panel(u: &mut Ui, d: &mut Draw, x: f32, y: f32, w: f32, h: f32) -> Rect {
    let w = w.min(u.w - 16.);
    let h = h.min(u.h - 16.);
    let x = x.max(8.).min(u.w - 8. - w);
    let y = y.max(8.).min(u.h - 8. - h);
    let r = [x, y, w, h];
    u.pop_box = r;
    let radius = if u.glass { 20. } else { 12. };
    for (offset, weight, alpha) in [
        (5., 14., 0x08),
        (4., 9., 0x0a),
        (3., 5., 0x0e),
        (2., 2., 0x10),
    ] {
        d.stroke(
            [x, y + offset, w, h],
            radius,
            alpha << 24 | 0x00091c35,
            weight,
        );
    }
    if u.glass {
        u.popup_lens(d, r)
    } else {
        d.fill(r, radius, if u.dark { 0xff242d3a } else { 0xffffffff });
        d.stroke(r, radius, u.line_color(), 1.);
    }
    u.proximity(d, r, radius, Light::Panel);
    r
}

fn hover(u: &mut Ui, d: &mut Draw, r: Rect, a: Act) -> bool {
    let hot = u.add(r, a);
    if hot && u.glass {
        let (top, bottom, edge) = if u.dark {
            (0x25dcefff, 0x12b3dbff, 0x2cffffff)
        } else {
            (0xaaffffff, 0x60e5f3ff, 0xc0ffffff)
        };
        d.grad(r, 11., top, bottom);
        d.stroke(r, 11., edge, 1.);
    } else if hot {
        d.fill(r, 7., u.hover_color());
    }
    u.proximity(d, inset(r, 1.), if u.glass { 11. } else { 7. }, Light::Row);
    hot
}
fn rule(u: &Ui, d: &mut Draw, r: Rect, y: f32) {
    d.line(r[0] + 15., y, r[0] + r[2] - 15., y, u.line_color(), 1.);
}
fn danger(u: &Ui) -> Color {
    if u.dark {
        0xffffa29f
    } else {
        0xffba353b
    }
}
fn item(u: &mut Ui, d: &mut Draw, r: Rect, label: &str, icon: char, a: Act) {
    let [x, y, w, h] = r;
    let red = matches!(a,Act::DeleteGroup(_)|Act::PowerOp("off"|"restart") if matches!(u.popup, Pop::Confirm(_)|Pop::Name(_)));
    let hot = hover(u, d, r, a);
    let ink = if red { danger(u) } else { u.fg() };
    let glyph = if red {
        ink
    } else if hot {
        u.blue()
    } else {
        u.muted()
    };
    d.glyph(icon, [x + 8., y, 24., h], 16., glyph);
    let reserve = if matches!(a, Act::PickGroup(_)) {
        32.
    } else {
        8.
    };
    d.fit_text(
        label,
        [x + 40., y, w - 40. - reserve, h],
        13.5,
        ink,
        false,
        false,
    );
}

fn slider(u: &mut Ui, d: &mut Draw, [x, top, w, h]: Rect, compact: bool, action: Act) {
    // In the short layout, keep the caption, slider and value on one line.
    let cy = top + if compact { h * 0.5 } else { 35. };
    let label_y = if compact { cy } else { top + 10. };
    let caption = if compact {
        widest(d, 12.5, &[t::TRANSPARENCY, t::BLUR]).clamp(44., 98.)
    } else {
        w - 110.
    };
    let left = x + if compact { caption + 58. } else { 55. };
    let right = x + w - if compact { 71. } else { 27. };
    let span = (right - left).max(1.);
    // The usable endpoints are thumb centers, independent of the hit padding.
    let track = [left, cy - 2., span, 4.];
    let (label, value) = match action {
        Act::Transparency => {
            u.track = track;
            (
                if compact {
                    t::TRANSPARENCY.get()
                } else {
                    t::BG_TRANSPARENCY.get()
                },
                u.prefs.transparency,
            )
        }
        Act::Blur => {
            u.blur_track = track;
            (
                if compact {
                    t::BLUR.get()
                } else {
                    t::BG_BLUR.get()
                },
                u.prefs.blur,
            )
        }
        _ => return,
    };
    let progress = span * f32::from(value) / 100.;
    let cx = left + progress;
    let hit = [left - 12., cy - 15., span + 24., 30.];
    let hot = u.add(hit, action);
    let focused = hot && u.pop_index.is_some();
    let held = u.down.is_some_and(|(a, _)| a == action);
    let accent = u.blue();
    d.fit_text(
        label,
        [x + 46., label_y - 10., caption, 20.],
        12.5,
        u.fg(),
        false,
        false,
    );
    d.text(
        &format!("{value}%"),
        [x + w - 60., label_y - 10., 48., 20.],
        12.5,
        accent,
        true,
        true,
    );
    u.proximity(d, hit, 15., Light::Row);
    d.fill(track, 2., if u.dark { 0x50c9dcf7 } else { 0x42324c71 });
    if progress > 0. {
        d.fill([left, cy - 2., progress, 4.], 2., accent);
    }
    let circle = |r: f32| [cx - r, cy - r, r * 2., r * 2.];
    if held || hot {
        d.fill(circle(12.), 12., u.hover_color());
    }
    if focused {
        d.stroke(circle(11.5), 11.5, accent, 1.5);
    }
    d.fill([cx - 9., cy - 7.5, 18., 18.], 9., 0x28102542);
    d.fill(
        circle(8.5),
        8.5,
        if u.dark { 0xff243a54 } else { 0xffffffff },
    );
    d.stroke(
        circle(8.),
        8.,
        if u.dark { 0x80e4f3ff } else { 0x536080a0 },
        1.,
    );
    let dot = if held {
        3.5
    } else if hot {
        6.
    } else {
        5.
    };
    d.fill(circle(dot), dot, accent);
}

fn settings(u: &mut Ui, d: &mut Draw) {
    let footer = 46.;
    let fixed = 44. + 20. + footer + 8.;
    // Reserve room for the expanded panel before toggling, so the switches
    // don't jump between compact and regular layouts under the pointer.
    let full_height = |row, action, slider| fixed + 4. * row + 4. * action + 2. * slider;
    let compact = u.h < 74. + full_height(48., 36., 50.) + 8.;
    let (row, action, slider_h) = if compact {
        (36., 29., 30.)
    } else {
        (48., 36., 50.)
    };
    let expanded = full_height(row, action, slider_h);
    let height = if u.glass {
        expanded
    } else {
        expanded - 2. * slider_h
    };
    let hint_width = widest(
        d,
        12.,
        &[
            t::GLOW_HINT,
            t::ELASTIC_HINT,
            t::GENIE_HINT,
            t::SOLID,
            t::RAISE_TRANSPARENCY,
            t::CLEAR,
            t::LIVE,
            t::STATIC,
            t::ADAPT,
        ],
    );
    let width = (hint_width + 111.).clamp(316., 368.);
    let boxx = panel(u, d, u.w, 74_f32.min(u.h - expanded - 8.), width, height);
    let [x, y, w, _] = boxx;
    let p = u.prefs;
    let all = if p.any() {
        t::ALL_OFF.get()
    } else {
        t::ALL_ON.get()
    };
    let toggle_width = (widest(d, 12.5, &[t::ALL_OFF, t::ALL_ON]) + 24.).clamp(74., 128.);
    d.fit_text(
        t::EFFECTS.get(),
        [x + 18., y + 5., w - toggle_width - 34., 35.],
        15.,
        u.fg(),
        true,
        false,
    );
    let button = [x + w - toggle_width - 10., y + 8., toggle_width, 30.];
    hover(u, d, button, Act::Effect("all"));
    d.fit_text(all, button, 12.5, u.blue(), false, true);
    let glass = if p.acrylic && !u.glass {
        t::SOLID.get()
    } else if u.glass && p.transparency == 0 {
        t::RAISE_TRANSPARENCY.get()
    } else if u.glass && p.blur == 0 {
        t::CLEAR.get()
    } else if u.bg.as_ref().is_some_and(|g| g.is_live()) {
        t::LIVE.get()
    } else if u.glass {
        t::STATIC.get()
    } else {
        t::ADAPT.get()
    };
    let mut top = y + 44.;
    for (key, on, ch, label, desc) in [
        ("acrylic", p.acrylic, '\u{e790}', t::GLASS.get(), glass),
        (
            "light",
            p.light,
            '\u{e706}',
            t::GLOW.get(),
            t::GLOW_HINT.get(),
        ),
        (
            "elastic",
            p.elastic,
            '\u{e7c2}',
            t::ELASTIC.get(),
            t::ELASTIC_HINT.get(),
        ),
        (
            "genie",
            p.genie,
            '\u{e740}',
            t::GENIE.get(),
            t::GENIE_HINT.get(),
        ),
    ] {
        let cy = top + row / 2.;
        hover(u, d, [x + 7., top, w - 14., row], Act::Effect(key));
        d.glyph(ch, [x + 14., top, 25., row], 17., u.blue());
        d.fit_text(
            label,
            [x + 46., cy - 18., w - 111., 18.],
            13.5,
            u.fg(),
            false,
            false,
        );
        d.fit_text(
            desc,
            [x + 46., cy, w - 111., 18.],
            12.,
            u.muted(),
            false,
            false,
        );
        let left = x + w - 54.;
        let r = [left, cy - 10., 36., 20.];
        if on {
            d.fill(r, 10., u.blue());
            if u.glass {
                d.grad(r, 10., 0x33ffffff, 0x01ffffff)
            }
        } else {
            d.stroke(r, 10., u.muted(), 1.);
        }
        let knob = if !on {
            u.muted()
        } else if u.dark {
            0xff132a43
        } else {
            0xffffffff
        };
        d.fill(
            [left + if on { 19.5 } else { 3.5 }, cy - 6.5, 13., 13.],
            6.5,
            knob,
        );
        top += row;
        if key == "acrylic" && u.glass {
            for action in [Act::Transparency, Act::Blur] {
                slider(u, d, [x, top, w, slider_h], compact, action);
                top += slider_h;
            }
        }
    }
    rule(u, d, boxx, top + 5.);
    top += 10.;
    for (label, icon, a) in [
        (t::GUIDE.get(), '\u{e774}', Act::Guide(guide::Action::Open)),
        (t::WINDOWS.get(), '\u{e713}', Act::Link("settings")),
        (t::REFRESH.get(), '\u{e72c}', Act::Refresh),
        (t::QUIT.get(), '\u{e8bb}', Act::Quit),
    ] {
        item(u, d, [x + 7., top, w - 14., action], label, icon, a);
        top += action;
    }
    rule(u, d, boxx, top + 5.);
    top += 13.;
    let mode = if !ACTIVE.get() {
        t::NO_SHORTCUT.get()
    } else if u.replace {
        t::START.get()
    } else {
        t::CTRL_WIN.get()
    };
    updates::footer(u, d, x, top, w);
    d.fit_text(
        mode,
        [x + 18., top + 23., w - 36., 19.],
        12.,
        u.muted(),
        false,
        false,
    );
}

fn power(u: &mut Ui, d: &mut Draw) {
    let h = 182.;
    let status = if u.can_hibernate {
        0.
    } else {
        (d.width(t::UNAVAILABLE.get(), 12.).ceil() + 12.).clamp(48., 100.)
    };
    let width = (d.width(t::HIBERNATE.get(), 13.5).ceil() + status + 70.).clamp(192., 280.);
    let boxx = panel(u, d, u.w - width - 17., u.h - 54. - h, width, h);
    let [x, y, w, _] = boxx;
    let mut top = y + 8.;
    for (key, icon, label) in [
        ("lock", '\u{e72e}', t::LOCK.get()),
        ("hibernate", '\u{e708}', t::HIBERNATE.get()),
        ("off", '\u{e7e8}', t::OFF.get()),
        ("restart", '\u{e72c}', t::RESTART.get()),
    ] {
        if key == "off" {
            rule(u, d, boxx, top + 5.);
            top += 10.
        }
        let r = [x + 7., top, w - 14., 39.];
        if key == "hibernate" && !u.can_hibernate {
            let ink = 0x99000000 | (u.muted() & 0xffffff);
            d.glyph(icon, [x + 15., top, 24., 39.], 16., ink);
            d.fit_text(
                label,
                [x + 47., top, w - status - 67., 39.],
                13.5,
                ink,
                false,
                false,
            );
            d.fit_text(
                t::UNAVAILABLE.get(),
                [x + w - 12. - status, top, status, 39.],
                12.,
                ink,
                false,
                true,
            );
        } else {
            item(u, d, r, label, icon, Act::PowerOp(key));
        }
        top += 39.;
    }
}
fn confirm(u: &mut Ui, d: &mut Draw, key: &'static str) {
    let (question, confirm) = match key {
        "off" => (t::ASK_OFF.get(), t::CONFIRM_OFF.get()),
        "restart" => (t::ASK_RESTART.get(), t::CONFIRM_RESTART.get()),
        "hibernate" => (t::ASK_HIBERNATE.get(), t::CONFIRM_HIBERNATE.get()),
        _ => return,
    };
    let note = if key == "hibernate" {
        t::RESUME.get()
    } else {
        t::SAVE_FILES.get()
    };
    let text_width = d.width(question, 15.).max(d.width(note, 12.));
    let width = (text_width.ceil() + 48.).clamp(286., 332.);
    let boxx = panel(u, d, u.w - width - 17., u.h - 210., width, 156.);
    let [x, y, w, _] = boxx;
    d.fit_text(
        question,
        [x + 18., y + 10., w - 36., 25.],
        15.,
        u.fg(),
        true,
        false,
    );
    d.fit_text(
        note,
        [x + 18., y + 34., w - 36., 21.],
        12.,
        u.muted(),
        false,
        false,
    );
    rule(u, d, boxx, y + 62.);
    item(
        u,
        d,
        [x + 7., y + 68., w - 14., 39.],
        t::CANCEL.get(),
        '\u{e711}',
        Act::Close,
    );
    item(
        u,
        d,
        [x + 7., y + 108., w - 14., 39.],
        confirm,
        '\u{e73e}',
        Act::PowerOp(key),
    );
}

fn letters(u: &mut Ui, d: &mut Draw) {
    let [x, y, _, _] = panel(u, d, 18., u.anchor[1] + 5., 240., 204.);
    for (n, ch) in ('A'..='Z').chain(['#']).enumerate() {
        let r = [
            x + 12. + (n % 6) as f32 * 36.,
            y + 12. + (n / 6) as f32 * 36.,
            34.,
            34.,
        ];
        let enabled = u.letters.iter().any(|&(letter, _)| letter == ch);
        let ink = if enabled {
            hover(u, d, r, Act::Jump(ch));
            u.blue()
        } else {
            0x69000000 | (u.muted() & 0xffffff)
        };
        d.text(&ch.to_string(), r, 15., ink, enabled, true);
    }
}

fn context(u: &mut Ui, m: &Model, d: &mut Draw, index: usize) {
    let Some(app) = m.apps.get(index) else { return };
    let tile = layout::tile(&m.groups, &app.id).map(|(_, t)| t);
    let can_move = tile.is_none() || m.groups.len() > 1;
    let h = 130. + if can_move { 38. } else { 0. } + if tile.is_some() { 75. } else { 0. };
    let resize_width = widest(d, 13., &[t::SMALL, t::MEDIUM, t::WIDE, t::LARGE]);
    let width = (24. + 4. * (resize_width + 14.)).clamp(224., 296.);
    let boxx = panel(u, d, u.anchor[0], u.anchor[1], width, h);
    let [x, y, w, _] = boxx;
    d.text(
        &app.name,
        [x + 17., y + 7., w - 34., 30.],
        13.,
        u.fg(),
        true,
        false,
    );
    rule(u, d, boxx, y + 40.);
    let mut top = y + 45.;
    item(
        u,
        d,
        [x + 7., top, w - 14., 38.],
        t::OPEN.get(),
        '\u{e8a7}',
        Act::Open(index),
    );
    top += 38.;
    let (pin, glyph) = if tile.is_some() {
        (t::UNPIN.get(), '\u{e77a}')
    } else {
        (t::PIN.get(), '\u{e718}')
    };
    item(
        u,
        d,
        [x + 7., top, w - 14., 38.],
        pin,
        glyph,
        Act::Pin(index),
    );
    top += 38.;
    if let Some(current) = tile {
        rule(u, d, boxx, top + 5.);
        d.text(
            t::RESIZE.get(),
            [x + 17., top + 8., w - 34., 24.],
            12.,
            u.muted(),
            false,
            false,
        );
        let stride = (w - 24.) / 4.;
        for (k, (tw, th, label)) in [
            (1, 1, t::SMALL.get()),
            (2, 2, t::MEDIUM.get()),
            (4, 2, t::WIDE.get()),
            (4, 4, t::LARGE.get()),
        ]
        .into_iter()
        .enumerate()
        {
            let r = [x + 13. + k as f32 * stride, top + 34., stride - 2., 33.];
            hover(u, d, r, Act::Resize(index, tw, th));
            let chosen = current.w == tw && current.h == th;
            if chosen {
                d.fill(r, 9., 0x292d8cff)
            }
            d.fit_text(
                label,
                r,
                13.,
                if chosen { u.blue() } else { u.fg() },
                chosen,
                true,
            );
        }
        top += 75.;
    }
    if can_move {
        let label = if tile.is_some() {
            t::MOVE_TO_GROUP.get()
        } else {
            t::PIN_TO_GROUP.get()
        };
        item(
            u,
            d,
            [x + 7., top, w - 14., 38.],
            label,
            '\u{e8b7}',
            Act::PickGroup(index),
        );
        d.glyph('\u{e76c}', [x + w - 36., top, 19., 38.], 11., u.muted());
    }
}

fn groups(u: &mut Ui, m: &Model, d: &mut Draw, index: usize) {
    let Some(app) = m.apps.get(index) else { return };
    let current = layout::tile(&m.groups, &app.id).map(|(i, _)| i);
    let rows = m
        .groups
        .len()
        .saturating_sub(usize::from(current.is_some()));
    let full = rows as f32 * 38.;
    let h = (full + 53.).min(396.);
    let boxx = panel(u, d, u.anchor[0], u.anchor[1], 244., h);
    let [x, y, w, h] = boxx;
    d.text(
        &app.name,
        [x + 17., y + 7., w - 34., 30.],
        13.,
        u.fg(),
        true,
        false,
    );
    rule(u, d, boxx, y + 40.);
    let start = y + 45.;
    let bottom = y + h - 8.;
    let view = bottom - start;
    u.pop_max = (full - view).max(0.);
    u.pop_scroll = u.pop_scroll.clamp(0., u.pop_max);
    d.clip([x, start, w, view]);
    let mut top = start - u.pop_scroll;
    for (i, group) in m.groups.iter().enumerate() {
        if current == Some(i) {
            continue;
        }
        if top + 38. > start && top < bottom {
            let a = top.max(start);
            let b = (top + 38.).min(bottom);
            hover(u, d, [x + 7., a, w - 14., b - a], Act::Place(index, i));
            d.glyph('\u{e8b7}', [x + 15., top, 24., 38.], 16., u.muted());
            d.text(
                group.display_name(),
                [x + 47., top, w - 65., 38.],
                13.5,
                u.fg(),
                false,
                false,
            );
        }
        top += 38.;
    }
    if u.pop_max > 0. {
        let thumb = (view * view / full).max(20.);
        let pos = (view - thumb) * u.pop_scroll / u.pop_max;
        d.fill([x + w - 6., start + pos, 3., thumb], 1.5, 0x708091aa);
    }
    d.pop();
}

fn name(u: &mut Ui, m: &Model, d: &mut Draw, index: Option<usize>) {
    let delete = index
        .filter(|&i| m.groups.len() > 1 && m.groups.get(i).is_some_and(|g| g.tiles.is_empty()));
    let h = if delete.is_some() { 174. } else { 135. };
    let [x, y, w, _] = panel(u, d, u.anchor[0], u.anchor[1], 260., h);
    let title = if index.is_some() {
        t::RENAME_GROUP.get()
    } else {
        t::NEW_GROUP.get()
    };
    d.fit_text(
        title,
        [x + 17., y + 7., w - 34., 29.],
        14.,
        u.fg(),
        true,
        false,
    );
    let field = [x + 12., y + 41., w - 24., 37.];
    d.fill(field, 10., if u.dark { 0x77091725 } else { 0xaaffffff });
    d.stroke(field, 10., u.blue(), 1.4);
    u.proximity(d, field, 10., Light::Row);
    u.add(field, Act::NameInput);
    u.name_box = [field[0] + 9., field[1], field[2] - 18., field[3]];
    u.text_input(d, u.name_box, true);
    item(
        u,
        d,
        [x + 7., y + 86., w - 14., 39.],
        t::SAVE.get(),
        '\u{e73e}',
        Act::SaveGroup,
    );
    if let Some(i) = delete {
        item(
            u,
            d,
            [x + 7., y + 125., w - 14., 39.],
            t::DELETE_GROUP.get(),
            '\u{e74d}',
            Act::DeleteGroup(i),
        );
    }
}

pub fn paint(u: &mut Ui, m: &Model, d: &mut Draw) {
    u.pop_box = [0.; 4];
    u.track = [0.; 4];
    u.blur_track = [0.; 4];
    u.pop_max = 0.;
    match u.popup {
        Pop::None | Pop::Guide => (),
        Pop::Settings => settings(u, d),
        Pop::Update => updates::details(u, d),
        Pop::Power => power(u, d),
        Pop::Confirm(key) => confirm(u, d, key),
        Pop::Letters => letters(u, d),
        Pop::Context(index) => context(u, m, d, index),
        Pop::ToGroup(index) => groups(u, m, d, index),
        Pop::Name(index) => name(u, m, d, index),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{draw::Backend, i18n, panel::Surface};

    #[test]
    fn genie_row_fits_all_languages_and_both_settings_layouts() -> windows::core::Result<()> {
        let mut surface = Surface::new(962, 674)?;
        let mut d = Draw::new(&surface, None, Backend::Dc)?;
        for language in i18n::Language::ALL {
            i18n::set_for_test(language);
            for (w, h, glass) in [(696., 504., true), (962., 674., false)] {
                let mut u = Ui {
                    w,
                    h,
                    scale: 1.,
                    in_pop: true,
                    glass,
                    popup: Pop::Settings,
                    ..Default::default()
                };
                d.begin(1., None);
                settings(&mut u, &mut d);
                d.end(&mut surface)?;
                let [_, y, width, height] = u.pop_box;
                assert!(y >= 56. && y + height <= h - 8.);
                for text in [t::GENIE, t::GENIE_HINT] {
                    assert!(d.width(text.get(), 10.5) <= width - 111., "{language:?}");
                }
                for action in [Act::Effect("genie"), Act::Quit, Act::CheckUpdate] {
                    let [x, top, w, h] = u.hits.iter().find(|(_, a)| *a == action).unwrap().0;
                    assert!(top >= y && top + h <= y + height);
                    assert_eq!(u.hit([x + 0.5 * w, top + 0.5 * h]), action);
                }
            }
        }
        Ok(())
    }
}
