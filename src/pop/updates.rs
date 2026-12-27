//! Release information lives in the settings popup. The menu never opens
//! the release page until the user activates its explicit GitHub button.
use super::{hover, panel, rule, settings, widest};
use crate::{
    draw::Draw,
    i18n::updates as t,
    ui::{inset, Act, Light, Ui},
};

const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));

pub(super) fn footer(u: &mut Ui, d: &mut Draw, x: f32, y: f32, w: f32) {
    let available = !u.updates.checking && u.updates.available.is_some();
    let check_width = (widest(d, 12., &[t::CHECK, t::CHECKING]) + 39.).clamp(100., 180.);
    let width = if available { 30. } else { check_width };
    let check = [x + w - width - 9., y - 3., width, 28.];
    let mut left = check[0];
    if available {
        let width = (d.width(t::VIEW.get(), 12.5).ceil() + 37.).clamp(86., 144.);
        left -= width + 4.;
        let view = [left, y - 3., width, 28.];
        hover(u, d, view, Act::ShowUpdate);
        if u.updates.notify {
            d.fill([left + 8., y + 7.5, 7., 7.], 3.5, 0xffff494f);
        }
        d.fit_text(
            t::VIEW.get(),
            [left + 17., y, width - 34., 22.],
            12.5,
            u.blue(),
            true,
            true,
        );
        d.glyph('\u{e76c}', [left + width - 17., y, 14., 22.], 10., u.blue());
        d.line(
            check[0] - 2.,
            y + 4.,
            check[0] - 2.,
            y + 18.,
            u.line_color(),
            1.,
        );
    }
    d.fit_text(
        concat!("Luma v", env!("CARGO_PKG_VERSION")),
        [x + 18., y, left - x - 21., 22.],
        13.,
        u.fg(),
        true,
        false,
    );
    let (caption, ink) = if u.updates.checking {
        (t::CHECKING.get(), u.muted())
    } else {
        hover(u, d, check, Act::CheckUpdate);
        (t::CHECK.get(), u.blue())
    };
    let icon = if u.updates.checking {
        '\u{e917}'
    } else {
        '\u{e72c}'
    };
    if available {
        d.glyph(icon, check, 14., ink);
    } else {
        d.glyph(icon, [check[0] + 6., y, 19., 22.], 13., ink);
        d.fit_text(
            caption,
            [check[0] + 27., y, width - 33., 22.],
            12.,
            ink,
            false,
            true,
        );
    }
}

pub(super) fn details(u: &mut Ui, d: &mut Draw) {
    let Some(release) = u.updates.available.clone() else {
        return settings(u, d);
    };
    let width = 434.;
    let height = 371.;
    let r = panel(u, d, u.w - width - 8., 74., width, height);
    let [x, y, w, h] = r;
    let back = [x + 11., y + 15., 36., 36.];
    hover(u, d, back, Act::Settings);
    d.glyph('\u{e72b}', back, 17., u.fg());
    let badge_w = (d.width(&release.tag, 14.) + 26.).clamp(80., 155.);
    let badge = [x + w - badge_w - 19., y + 20., badge_w, 30.];
    d.fill(badge, 10., if u.dark { 0x382e9cff } else { 0x18216fea });
    d.fit_text(&release.tag, inset(badge, 3.), 14., u.blue(), true, true);
    d.fit_text(
        t::NEW.get(),
        [x + 54., y + 11., w - 84. - badge_w, 26.],
        18.,
        u.fg(),
        true,
        false,
    );
    d.fit_text(
        &format!("{}  {VERSION}", t::CURRENT.get()),
        [x + 54., y + 37., w - 84. - badge_w, 20.],
        12.5,
        u.muted(),
        false,
        false,
    );
    rule(u, d, r, y + 69.);
    d.text(
        t::NOTES.get(),
        [x + 23., y + 78., w - 46., 23.],
        14.,
        u.fg(),
        true,
        false,
    );
    let view = [x + 23., y + 109., w - 51., h - 216.];
    let notes = release.notes.trim();
    let full = if notes.is_empty() {
        None
    } else {
        d.paragraph(notes, view, 13.5, u.fg(), u.pop_scroll).ok()
    };
    if let Some(full) = full {
        u.pop_max = (full - view[3]).max(0.);
        u.pop_scroll = u.pop_scroll.clamp(0., u.pop_max);
        if u.pop_max > 0. {
            let thumb = (view[3] * view[3] / full).max(20.);
            let pos = (view[3] - thumb) * u.pop_scroll / u.pop_max;
            d.fill([x + w - 12., view[1] + pos, 3., thumb], 1.5, 0x948091aa);
        }
    } else {
        d.fit_text(t::NO_NOTES.get(), view, 13., u.muted(), false, true);
    }
    let primary = [x + 17., y + h - 92., w - 34., 42.];
    let hot = u.add(primary, Act::OpenRelease);
    let (top, bottom) = if hot {
        (0xff2264e2, 0xff194bbd)
    } else {
        (0xff3476f4, 0xff2457d5)
    };
    let radius = if u.glass { 12. } else { 8. };
    d.grad(primary, radius, top, bottom);
    u.proximity(d, primary, radius, Light::Button);
    d.fit_text(
        t::OPEN.get(),
        inset(primary, 6.),
        14.,
        0xffffffff,
        true,
        true,
    );
    d.glyph(
        '\u{e8a7}',
        [x + w - 51., primary[1], 22., 42.],
        14.,
        0xffffffff,
    );

    let action_w = (w - 44.) * 0.5;
    let top = y + h - 42.;
    for (left, action, caption) in [
        (x + 17., Act::SkipVersion, t::SKIP.get()),
        (x + w * 0.5 + 5., Act::RemindLater, t::LATER.get()),
    ] {
        let action_rect = [left, top, action_w, 32.];
        hover(u, d, action_rect, action);
        d.fit_text(caption, action_rect, 13., u.muted(), false, true);
    }
    d.line(
        x + w * 0.5,
        top + 8.,
        x + w * 0.5,
        top + 24.,
        u.line_color(),
        1.,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{draw::Backend, panel::Surface, ui::Pop, update::Release};

    #[test]
    fn compact_settings_and_wrapped_release_notes() -> windows::core::Result<()> {
        // An offscreen DC needs no COM apartment, desktop window or network.
        let mut surface = Surface::new(696, 504)?;
        let mut draw = Draw::new(&surface, None, Backend::Dc)?;
        let mut u = Ui {
            w: 696.,
            h: 504.,
            scale: 1.,
            in_pop: true,
            glass: true,
            popup: Pop::Settings,
            ..Default::default()
        };
        let mut paint = |u: &mut Ui| {
            u.hits.clear();
            draw.begin(1., None);
            super::super::paint(u, &crate::Model::default(), &mut draw);
            draw.end(&mut surface)
        };
        let clickable = |u: &Ui, action| {
            u.hits
                .iter()
                .any(|&([x, y, w, h], a)| a == action && u.hit([x + w * 0.5, y + h * 0.5]) == a)
        };
        paint(&mut u)?;
        assert!(u.pop_box[1] >= 56.);
        assert!(clickable(&u, Act::CheckUpdate));
        u.updates.checking = true;
        paint(&mut u)?;
        assert!(!clickable(&u, Act::CheckUpdate));
        u.updates.checking = false;
        u.updates.available = Some(
            Release {
                tag: "v1.2.3".into(),
                notes: "A long update • 更新内容 🌙 ".repeat(48),
            }
            .into(),
        );
        paint(&mut u)?;
        assert!(clickable(&u, Act::ShowUpdate) && clickable(&u, Act::CheckUpdate));

        u.popup = Pop::Update;
        u.pop_scroll = f32::MAX;
        paint(&mut u)?;
        assert!(u.pop_max > 0.);
        assert_eq!(u.pop_scroll, u.pop_max);
        for action in [
            Act::Settings,
            Act::OpenRelease,
            Act::RemindLater,
            Act::SkipVersion,
        ] {
            assert!(clickable(&u, action), "{action:?}");
        }
        u.updates.available = Some(
            Release {
                tag: "v1.2.4".into(),
                notes: "Short".into(),
            }
            .into(),
        );
        paint(&mut u)?;
        assert_eq!((u.pop_scroll, u.pop_max), (0., 0.));
        Ok(())
    }
}
