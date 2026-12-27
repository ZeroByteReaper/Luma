//! Native Start menu list. Keep scroll offsets in DIPs so the same coordinates
//! work for keyboard navigation, the A–Z picker and pointer hit tests.
use crate::{draw, i18n::surface as t, recent, search, ui::*, Model};

const LEFT: f32 = 12.;
const TOP: f32 = 72.;
const HEADER: f32 = 46.;
const LETTER: f32 = 26.;
const RECENT_ROW: f32 = 40.;
const APP_ROW: f32 = 41.;
const NEW_ROW: f32 = 49.;

fn layout_rows(u: &mut Ui, m: &Model, filtered: bool, height: f32) -> (usize, f32) {
    u.rows.clear();
    u.row_pos.clear();
    u.letters.clear();
    if !filtered {
        let limit = if u.expanded { m.recent.len() } else { 3 };
        u.rows.extend(
            m.recent
                .iter()
                .copied()
                .take(limit)
                .filter(|&i| i < m.apps.len()),
        );
    }
    let recent_count = u.rows.len();
    for i in 0..recent_count {
        u.row_pos.push(HEADER + i as f32 * RECENT_ROW);
    }
    let header = if recent_count == 0 {
        0.
    } else {
        HEADER + recent_count as f32 * RECENT_ROW + 10.
    };
    if filtered {
        u.rows.extend(search::find(&m.apps, &u.query, &m.pins));
    } else {
        u.rows.extend(0..m.apps.len());
    }
    let mut y = header + HEADER;
    for &i in &u.rows[recent_count..] {
        if !filtered {
            let ch = m.apps[i]
                .py
                .chars()
                .next()
                .filter(char::is_ascii_alphabetic)
                .map(|c| c.to_ascii_uppercase())
                .unwrap_or('#');
            if u.letters.last().map(|&(letter, _)| letter) != Some(ch) {
                u.letters.push((ch, y - HEADER));
                y += LETTER;
            }
        }
        u.row_pos.push(y);
        y += if !filtered && m.recent.contains(&i) {
            NEW_ROW
        } else {
            APP_ROW
        };
    }
    u.list_max = (y + 12. - height).max(0.);
    u.list_scroll = u.list_scroll.clamp(0., u.list_max);
    (recent_count, header)
}

fn clipped([x, y, w, h]: draw::Rect, top: f32, bottom: f32) -> Option<draw::Rect> {
    let start = y.max(top);
    let end = (y + h).min(bottom);
    (end > start && w > 0.).then_some([x, start, w, end - start])
}

fn row(
    u: &mut Ui,
    m: &Model,
    d: &mut draw::Draw,
    index: usize,
    rect: draw::Rect,
    hit: draw::Rect,
    recent_row: bool,
) {
    let id = u.rows[index];
    let app = &m.apps[id];
    let [x, y, w, h] = rect;
    let hovered = u.add(hit, Act::Row(id));
    if !d.visible(rect) {
        return;
    }
    let selected = u.selected == Some(index);
    let radius = if u.glass { 11. } else { 7. };
    if selected {
        let bg = if u.dark { 0xaa305781 } else { 0x997bb9ff };
        d.fill(rect, radius, bg);
        d.fill([x + 2., y + (h - 18.) / 2., 3., 18.], 1.5, u.blue());
    } else if hovered {
        d.fill(rect, radius, u.hover_color());
    }
    u.proximity(d, inset(rect, 1.), radius, Light::Row);
    let pad = if w > 200. { 11. } else { 7. };
    u.app_icon(d, app, [x + pad, y + (h - 27.) / 2., 27., 27.]);
    let name_x = x + pad + if w > 200. { 40. } else { 34. };
    let mut end = x + w - pad;
    if u.edit {
        let pinned = m.pins.contains(&app.id);
        d.glyph(
            if pinned { '\u{e73e}' } else { '\u{e710}' },
            [end - 16., y, 16., h],
            13.,
            u.blue(),
        );
        end -= 22.;
    } else if recent_row && w >= 211. {
        let date = recent::date_label(app.added);
        let width = (d.width(&date, 11.) + 4.).ceil().min(76.);
        d.fit_text(
            &date,
            [end - width, y, width, h],
            11.,
            u.muted(),
            false,
            true,
        );
        end -= width + 5.;
    }
    let name_w = (end - name_x).max(0.);
    let name = if h == NEW_ROW {
        d.fit_text(
            t::RECENT.get(),
            [name_x, y + 26., name_w, 17.],
            11.,
            u.muted(),
            false,
            false,
        );
        [name_x, y + 5., name_w, 22.]
    } else {
        [name_x, y, name_w, h]
    };
    d.text(&app.name, name, 14., u.fg(), selected, false);
}

fn header_button(
    u: &mut Ui,
    d: &mut draw::Draw,
    y: f32,
    bottom: f32,
    label: &str,
    ch: char,
    action: Act,
) -> f32 {
    let width = (d.width(label, 13.) + 32.).ceil().max(64.);
    let r = [u.left - 11. - width, y + 7., width, 32.];
    let Some(hit) = clipped(r, TOP, bottom) else {
        return r[0];
    };
    if u.add(hit, action) {
        d.fill(r, 9., u.hover_color());
    }
    u.proximity(d, r, 9., Light::Row);
    d.text(
        label,
        [r[0] + 2., r[1], width - 24., r[3]],
        13.,
        u.blue(),
        false,
        true,
    );
    d.glyph(ch, [r[0] + width - 21., r[1], 14., r[3]], 11., u.blue());
    r[0]
}

// The list column is narrow. Keep long instructions readable by breaking at
// a word boundary before reducing the font size.
fn hint(u: &Ui, d: &mut draw::Draw, text: &str, r: draw::Rect, size: f32) {
    let [x, y, w, h] = r;
    if d.width(text, size) > w {
        let middle = text.len() / 2;
        if let Some((at, _)) = text
            .match_indices(char::is_whitespace)
            .min_by_key(|&(i, _)| middle.abs_diff(i))
        {
            let (first, second) = text.split_at(at);
            d.fit_text(first, [x, y, w, h * 0.5], size, u.muted(), false, true);
            d.fit_text(
                second.trim_start(),
                [x, y + h * 0.5, w, h * 0.5],
                size,
                u.muted(),
                false,
                true,
            );
            return;
        }
    }
    d.fit_text(text, r, size, u.muted(), false, true);
}

pub fn paint(u: &mut Ui, m: &Model, d: &mut draw::Draw) {
    let bottom = u.h - 56.;
    let height = bottom - TOP;
    let w = u.left - LEFT;
    if height <= 0. || w <= 0. {
        return;
    }
    let filtered = !u.query.trim().is_empty();
    // Neither search results nor list offsets depend on the mouse.
    if !d.partial() {
        u.list_sections = layout_rows(u, m, filtered, height);
    }
    let (recent_count, header_offset) = u.list_sections;
    let start = TOP - u.list_scroll;
    let header = (start + header_offset).max(TOP);
    let title_x = LEFT + if w > 200. { 15. } else { 9. };
    let x = LEFT + 5.;
    let width = w - 13.;
    let panel = [LEFT, TOP, w, height];
    let panel_radius = u.control_radius(20.);
    u.lens(d, panel, panel_radius);
    u.proximity(d, panel, panel_radius, Light::Panel);
    // Clip the list below its sticky header rather than painting an opaque
    // cover. The sampled desktop gradient stays visible through the panel.
    d.clip([LEFT, TOP, w, height - 3.]);
    if recent_count > 0 && start + HEADER > TOP {
        let end = if m.recent.len() > 3 {
            let (text, icon) = if u.expanded {
                (t::LESS.get(), '\u{e70e}')
            } else {
                (t::MORE.get(), '\u{e70d}')
            };
            header_button(u, d, start, bottom, text, icon, Act::Expand)
        } else {
            u.left - 11.
        };
        d.fit_text(
            t::RECENT.get(),
            [title_x, start, end - title_x - 4., HEADER],
            15.,
            u.fg(),
            true,
            false,
        );
    }
    if header > TOP + 1. {
        d.line(
            title_x,
            header - 0.5,
            u.left - 15.,
            header - 0.5,
            u.line_color(),
            1.,
        );
    }
    for i in 0..recent_count {
        let r = [x, start + u.row_pos[i], width, RECENT_ROW];
        if let Some(hit) = clipped(r, TOP, bottom - 3.) {
            row(u, m, d, i, r, hit, true);
        }
    }
    let first = header + HEADER;
    let count = u.rows.len() - recent_count;
    if first < bottom {
        d.clip([LEFT, first, w, bottom - first]);
        for &(ch, off) in &u.letters {
            let y = start + off + HEADER;
            if y >= bottom {
                break;
            }
            if y + LETTER > first {
                d.text(
                    &ch.to_string(),
                    [title_x + 2., y, 42., LETTER],
                    13.,
                    u.blue(),
                    true,
                    false,
                );
            }
        }
        // Skip all off-screen tiles before touching their labels or icons.
        let visible = u
            .row_pos
            .partition_point(|&off| start + off + NEW_ROW <= first);
        for i in recent_count.max(visible)..u.rows.len() {
            let y = start + u.row_pos[i];
            if y >= bottom {
                break;
            }
            let new = !filtered && m.recent.contains(&u.rows[i]);
            let r = [x, y, width, if new { NEW_ROW } else { APP_ROW }];
            if let Some(hit) = clipped(r, first, bottom - 3.) {
                row(u, m, d, i, r, hit, false);
            }
        }
        if count == 0 {
            let label = if m.rx.is_some() {
                t::LOADING.get()
            } else if filtered {
                t::NO_MATCHES.get()
            } else {
                t::REFRESH_HINT.get()
            };
            hint(u, d, label, [x, first + 15., width, 42.], 13.);
            if filtered && m.rx.is_none() {
                if let Some(message) = u.arke.hint() {
                    d.fit_text(
                        t::FILES_HINT.get(),
                        [x, first + 69., width, 21.],
                        12.,
                        u.muted(),
                        false,
                        true,
                    );
                    hint(u, d, message, [x, first + 90., width, 39.], 12.);
                }
            }
        }
        d.pop();
    }
    if header < bottom {
        let (title, end) = if filtered {
            (t::RESULTS.get(), u.left - 11.)
        } else {
            (
                t::ALL_APPS.get(),
                header_button(u, d, header, bottom, "A – Z", '\u{e70d}', Act::Letters),
            )
        };
        let count = count.to_string();
        let show_count = w > 204. && (m.rx.is_none() || !m.apps.is_empty());
        let reserved = if show_count {
            d.width(&count, 12.) + 12.
        } else {
            0.
        };
        let title_w = (d.width(title, 15.) + 5.)
            .ceil()
            .min(end - title_x - reserved);
        d.fit_text(
            title,
            [title_x, header, title_w, HEADER],
            15.,
            u.fg(),
            true,
            false,
        );
        if show_count {
            d.text(
                &count,
                [title_x + title_w + 5., header, reserved - 5., HEADER],
                12.,
                u.muted(),
                false,
                false,
            );
        }
    }
    if u.list_scroll > 0. && height > 90. {
        let track = height - 40.;
        let thumb = (track * height / (u.list_max + height)).max(24.);
        let y = TOP + 20. + (track - thumb) * u.list_scroll / u.list_max;
        d.fill(
            [u.left - 5., y, 3., thumb],
            1.5,
            if u.dark { 0x5ac3d0e3 } else { 0x4a405b76 },
        );
    }
    d.pop();
}
