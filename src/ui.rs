//! Hit testing and painting share the same device-independent geometry.
use crate::{
    draw::{Color, Draw, Rect},
    i18n::surface as t,
    layout::Group,
    *,
};
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub enum Pop {
    #[default]
    None,
    Settings,
    Update,
    Guide,
    Power,
    Confirm(&'static str),
    Letters,
    Context(usize),
    ToGroup(usize),
    Name(Option<usize>),
}
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub enum Act {
    #[default]
    Nothing,
    Close,
    Search,
    FileSearch,
    Clear,
    Row(usize),
    Tile(usize),
    Expand,
    Letters,
    Jump(char),
    Edit,
    Rename(usize),
    NewGroup,
    Settings,
    CheckUpdate,
    ShowUpdate,
    OpenRelease,
    RemindLater,
    SkipVersion,
    Guide(guide::Action),
    Power,
    PowerOp(&'static str),
    Link(&'static str),
    Effect(&'static str),
    Transparency,
    Blur,
    Refresh,
    Quit,
    Open(usize),
    Pin(usize),
    Resize(usize, u16, u16),
    PickGroup(usize),
    Place(usize, usize),
    SaveGroup,
    DeleteGroup(usize),
    NameInput,
}
pub fn inside(r: Rect, p: [f32; 2]) -> bool {
    p[0] >= r[0] && p[0] < r[0] + r[2] && p[1] >= r[1] && p[1] < r[1] + r[3]
}
pub fn inset([x, y, w, h]: Rect, n: f32) -> Rect {
    [x + n, y + n, w - 2. * n, h - 2. * n]
}
#[derive(Clone, Copy)]
pub enum Light {
    Rim,
    Panel,
    Button,
    Row,
}

fn near([x, y, w, h]: Rect, [mx, my]: [f32; 2], range: f32) -> bool {
    let dx = (x - mx).max(mx - x - w).max(0.);
    let dy = (y - my).max(my - y - h).max(0.);
    w > 2. && h > 2. && dx * dx + dy * dy < range * range
}

pub struct Drag {
    pub i: usize,
    pub dx: f32,
    pub dy: f32,
    pub size: (u16, u16),
    pub cell: Option<(usize, u16, u16)>,
    pub plan: Option<Vec<Group>>,
    pub target: Option<Rect>,
}
#[derive(Default)]
pub struct Ui {
    pub w: f32,
    pub h: f32,
    pub scale: f32,
    pub left: f32,
    pub dark: bool,
    pub glass: bool,
    pub prefs: effects::Effects,
    pub replace: bool,
    pub guide: guide::Draft,
    pub guide_preview: Option<guide::Preview>,
    pub updates: crate::update::View,
    pub track: Rect,
    pub blur_track: Rect,
    pub slider_origin: Option<u8>,
    pub bg: Option<panel::Glass>,
    pub can_hibernate: bool,
    pub user: String,
    pub mouse: [f32; 2],
    pub down: Option<(Act, [f32; 2])>,
    pub hits: Vec<(Rect, Act)>,
    pub popup: Pop,
    pub pop_box: Rect,
    pub anchor: [f32; 2],
    pub pop_scroll: f32,
    pub pop_max: f32,
    pub pop_index: Option<usize>,
    pub in_pop: bool,
    pub name: String,
    pub name_box: Rect,
    pub query: String,
    pub arke: arke::Access,
    pub query_box: Rect,
    pub text_offset: f32,
    pub list_sections: (usize, f32),
    pub list_scroll: f32,
    pub now: SYSTEMTIME,
    pub list_max: f32,
    pub expanded: bool,
    pub edit: bool,
    pub rows: Vec<usize>,
    pub row_pos: Vec<f32>,
    pub letters: Vec<(char, f32)>,
    pub selected: Option<usize>,
    pub board_scroll: f32,
    pub board_max: f32,
    pub grids: Vec<Rect>,
    pub drag: Option<Drag>,
    pub positions: HashMap<usize, Rect>,
    pub from: HashMap<usize, Rect>,
    pub motion: Option<Instant>,
    pub toast: Option<(String, Instant)>,
}
// A wider glow must expand the invalidation range as well.
const RIM_RANGE: f32 = 150.;

struct Rail {
    account: Rect,
    nav: Rect,
    links: [Rect; 5],
    power: Rect,
}

// Keep every shortcut clickable across its entire slot. Share the spare space
// between labels, shifting the rail left only if the power label needs room.
fn rail_layout(w: f32, y: f32, user: f32, power: f32, labels: [f32; 5]) -> Rail {
    let power_w = (power + 50.).ceil().clamp(86., 142.);
    let power_x = w - 16. - power_w;
    let text_w = labels.iter().sum::<f32>();
    let nav_w = (text_w + 5. * 42.).max(412.).min(power_x - 116.);
    let nav_x = ((w - nav_w) * 0.5).min(power_x - nav_w - 10.);
    let extra = (nav_w - text_w) / 5.;
    let mut x = nav_x;
    let links = labels.map(|label| {
        let width = label + extra;
        let r = [x, y, width, 38.];
        x += width;
        r
    });
    Rail {
        account: [16., y, (nav_x - 26.).min(158.).min(62. + user), 38.],
        nav: [nav_x, y, nav_w, 38.],
        links,
        power: [power_x, y, power_w, 38.],
    }
}

fn prefix_measure<'a>(d: &'a mut Draw, text: &str, font: f32) -> impl FnMut(usize) -> f32 + 'a {
    let units: Vec<_> = text.encode_utf16().collect();
    move |n| {
        d.width(
            &String::from_utf16_lossy(&units[..n.min(units.len())]),
            font,
        )
    }
}

impl Ui {
    pub fn enter_action(&self, ctrl: bool) -> Option<Act> {
        if ctrl {
            // An unavailable file search must never open the first app.
            return (!self.query.trim().is_empty()).then_some(Act::FileSearch);
        }
        self.selected
            .and_then(|j| self.rows.get(j))
            .copied()
            .map(Act::Row)
    }
    pub(crate) fn board_view(&self) -> Rect {
        [self.left + 6., 72., self.w - self.left - 10., self.h - 128.]
    }
    pub fn hover_only(&self) -> bool {
        self.drag.is_none()
            && self.motion.is_none()
            && self.down.is_none()
            && self.slider_origin.is_none()
            && self.toast.is_none()
            && self.pop_index.is_none()
    }
    /// Include every pixel whose appearance depends on the pointer, starting at
    /// the last *presented* position. Several mouse events may share a frame.
    pub fn hover_damage(&self, old: [f32; 2]) -> Option<RECT> {
        let new = self.mouse;
        if old == new {
            return None;
        }
        let mut area = [self.w, self.h, 0f32, 0f32];
        let mut include = |[x, y, w, h]: Rect| {
            if x > self.w || y > self.h || x + w < 0. || y + h < 0. {
                return;
            }
            area[0] = area[0].min(x);
            area[1] = area[1].min(y);
            area[2] = area[2].max(x + w);
            area[3] = area[3].max(y + h);
        };
        if self.prefs.light {
            for [x, y] in [old, new] {
                include(inset([x, y, 0., 0.], -RIM_RANGE));
            }
        }
        let changed = |r| inside(r, old) != inside(r, new);
        // Full hover fills may extend beyond the light, especially on wide
        // tiles, list rows and popup controls. The search field has no fill.
        for &(r, action) in &self.hits {
            if action != Act::Search && changed(r) {
                include(r);
            }
        }
        if !self.edit && self.popup == Pop::None {
            for &[x, y, w, _] in &self.grids {
                if changed([x, y - 46., w, 46.]) {
                    include([x + w - 31., y - 38., 30., 30.]);
                }
            }
        }
        if self.board_max > 0. && changed(self.board_view()) {
            include([self.w - 9., 72., 4., self.h - 128.]);
        }
        let [x, y, right, bottom] = area;
        if right <= x || bottom <= y {
            return None;
        }
        // Pixel-aligned bounds include the anti-aliased outlines.
        let k = self.scale;
        Some(RECT {
            left: ((x - 3.).max(0.) * k).floor() as i32,
            top: ((y - 3.).max(0.) * k).floor() as i32,
            right: (((right + 3.) * k).ceil() as i32).min((self.w * k).round() as i32),
            bottom: (((bottom + 3.) * k).ceil() as i32).min((self.h * k).round() as i32),
        })
    }

    pub fn slider(&self, action: Act) -> Option<(Rect, u8)> {
        match action {
            Act::Transparency => Some((self.track, self.prefs.transparency)),
            Act::Blur => Some((self.blur_track, self.prefs.blur)),
            Act::Guide(guide::Action::Speed) => Some((guide::SPEED_TRACK, self.prefs.genie_speed)),
            _ => None,
        }
    }
    pub fn live(&self) -> bool {
        self.glass && self.bg.as_ref().is_some_and(panel::Glass::is_live)
    }
    pub fn outer_radius(&self) -> f32 {
        if self.live() {
            8.
        } else {
            18.
        }
    }
    // Resolve the shape before drawing so the fill, focus ring, hover and
    // proximity light all follow the same corners, even without glass.
    pub fn control_radius(&self, glass_radius: f32) -> f32 {
        if self.glass {
            glass_radius
        } else {
            6.
        }
    }
    // At high transparency keep just the text-bearing surfaces readable
    // against a desk or window with the opposite theme.
    pub fn contrast_tint(&self) -> Option<Color> {
        if !self.glass {
            return None;
        }
        let t = self.prefs.transparency as f32 / 100.;
        let limit = if self.dark { 0.32 } else { 0.47 };
        if t <= limit {
            return None;
        }
        let alpha = (255. * (1. - limit / t)).round() as u32;
        Some((alpha << 24) | if self.dark { 0x091426 } else { 0xf6faff })
    }
    pub fn fg(&self) -> Color {
        if self.dark {
            0xfff4f8ff
        } else {
            0xff152238
        }
    }
    pub fn muted(&self) -> Color {
        if self.dark {
            0xffc0cde1
        } else {
            0xff475973
        }
    }
    pub fn blue(&self) -> Color {
        if self.dark {
            0xff9cd4ff
        } else {
            0xff115bc6
        }
    }
    pub fn hover_color(&self) -> Color {
        if self.dark {
            0x29ffffff
        } else {
            0x194176bf
        }
    }
    pub fn line_color(&self) -> Color {
        if self.dark {
            0x33ffffff
        } else {
            0x26416189
        }
    }
    pub fn add(&mut self, r: Rect, a: Act) -> bool {
        if self.in_pop != (self.popup != Pop::None) || self.drag.is_some() {
            return false;
        }
        let on = if self.slider_origin.is_some() {
            self.down.is_some_and(|(held, _)| held == a)
        } else if self.in_pop && self.pop_index.is_some() {
            self.pop_index == Some(self.hits.len())
        } else {
            inside(r, self.mouse)
        };
        self.hits.push((r, a));
        on
    }
    pub fn hit(&self, p: [f32; 2]) -> Act {
        self.hits
            .iter()
            .rev()
            .find(|(r, _)| inside(*r, p))
            .map(|h| h.1)
            .unwrap_or(Act::Nothing)
    }
    // Paint before the label and icon. Use distance to the rectangle rather
    // than a hit test so the glow can cross gaps and approach from either side.
    pub fn proximity(&self, d: &mut Draw, r: Rect, rad: f32, kind: Light) {
        if !self.prefs.light
            || !d.visible(r)
            || self.in_pop != (self.popup != Pop::None)
            || self.drag.is_some()
            || self.slider_origin.is_some()
            || (self.in_pop && self.pop_index.is_some())
        {
            return;
        }
        let (range, fill, edge) = match kind {
            Light::Rim => (
                RIM_RANGE,
                0,
                if self.dark { 0xdabdebff } else { 0xc12a8dff },
            ),
            Light::Panel => (
                138.,
                0x2476caff,
                if self.dark { 0xf8beebff } else { 0xef2185ed },
            ),
            Light::Button => (
                132.,
                if self.dark { 0x557bcfff } else { 0x4473c3ff },
                if self.dark { 0xf8beebff } else { 0xef2185ed },
            ),
            Light::Row => (
                88.,
                if self.dark { 0x477bcfff } else { 0x4273c3ff },
                if self.dark { 0xc6beebff } else { 0xbe2185ed },
            ),
        };
        if !near(r, self.mouse, range)
            || (matches!(kind, Light::Rim) && inside(inset(r, range + 2.), self.mouse))
        {
            return;
        }
        let [x, y] = self.mouse;
        // The list and search bar can be much larger than the lit area.
        let clip = r[2] > 2. * range || r[3] > 2. * range;
        if clip {
            d.clip([x - range, y - range, range * 2., range * 2.]);
        }
        let rad = rad.min(r[3] / 2.);
        if fill != 0 {
            d.glow(r, rad, x, y, range * 0.72, fill, false);
        }
        d.glow(inset(r, 1.), (rad - 1.).max(0.), x, y, range, edge, true);
        if clip {
            d.pop();
        }
    }
    pub fn lens(&self, d: &mut Draw, r: Rect, rad: f32) {
        if !d.visible(r) {
            return;
        }
        if !self.glass {
            d.fill(r, rad, if self.dark { 0xff303b4b } else { 0xfffefeff });
            return;
        }
        let [x, y, w, h] = r;
        d.fill(
            [x, y + 2., w, h],
            rad,
            if self.dark { 0x1605081c } else { 0x0a283e5a },
        );
        if !self.in_pop {
            if let Some(c) = self.contrast_tint() {
                d.fill(r, rad, c);
            }
        }
        d.grad(
            r,
            rad,
            if self.dark { 0x1af2faff } else { 0x63ffffff },
            if self.dark { 0x0bc3dbff } else { 0x32fdffff },
        );
        d.stroke(
            inset(r, 0.55),
            rad,
            if self.dark { 0x44f6ffff } else { 0x9affffff },
            1.,
        );
        d.glow(
            inset(r, 1.),
            rad,
            x + w * 0.19,
            y,
            h.max(w) * 0.52,
            if self.dark { 0x46ffffff } else { 0xabffffff },
            true,
        );
        d.line(
            x + rad,
            y + h - 1.6,
            x + w - rad,
            y + h - 1.6,
            if self.dark { 0x15e3faff } else { 0x40ffffff },
            0.8,
        );
    }
    pub fn popup_lens(&self, d: &mut Draw, r: Rect) {
        if !self.glass {
            self.lens(d, r, self.control_radius(19.));
            return;
        }
        if self.live() {
            // Keep the desktop blur, but remove the menu's text underneath.
            let t = self.prefs.transparency as f32 / 100.;
            let (tint, amount) = if self.dark {
                (0x0b192c, 0.30)
            } else {
                (0xf2f8ff, 0.46)
            };
            let alpha = (255. * (1. - t * amount)).round() as u32;
            d.replace_panel(r, 19., (alpha << 24) | tint);
            self.lens(d, r, 19.);
            return;
        }
        let [x, y, w, h] = r;
        let base = if self.dark { 0xff182535 } else { 0xfff0f6fc };
        let tint = |v: f32| {
            self.bg
                .as_ref()
                .map_or(base, |b| b.color((x + w * 0.5) / self.w, v / self.h))
        };
        d.grad(r, 19., tint(y), tint(y + h));
        d.fill(r, 19., if self.dark { 0x7009152a } else { 0x38ffffff });
        self.lens(d, r, 19.);
    }
    pub fn app_icon(&self, d: &mut Draw, a: &App, r: Rect) {
        if let Some(icon) = a.icon.as_ref() {
            d.icon(icon, r)
        } else {
            d.fill(r, 6., self.hover_color());
            if let Some(c) = a.name.chars().next() {
                d.text(&c.to_string(), r, r[2] * 0.53, self.blue(), true, true)
            }
        }
    }
    // The IME can ask for a position before the next paint. Use the current
    // preview and the same horizontal scrolling rule as text_input.
    pub fn ime_geometry(
        &self,
        d: &mut Draw,
        view: &input::Preview,
        index: usize,
        origin: POINT,
    ) -> Option<(POINT, u32, RECT)> {
        let (r, font) = match self.popup {
            Pop::None => (self.query_box, 15.),
            Pop::Name(_) => (self.name_box, 14.),
            _ => return None,
        };
        if index > view.underline.len() || r[2] <= 0. {
            return None;
        }
        let mut width = prefix_measure(d, &view.text, font);
        let requested = view.underline.start + index;
        let caret = width(view.caret);
        let x = if requested == view.caret {
            caret
        } else {
            width(requested)
        };
        let offset = (caret + 3. - r[2]).max(0.);
        let px = |v: f32| (v * self.scale).round() as i32;
        let rect = RECT {
            left: origin.x + px(r[0]),
            top: origin.y + px(r[1]),
            right: origin.x + px(r[0] + r[2]),
            bottom: origin.y + px(r[1] + r[3]),
        };
        let pt = POINT {
            x: origin.x + px(r[0] + (x - offset).clamp(0., r[2])),
            y: origin.y + px(r[1] + r[3] * 0.5 - 9.),
        };
        Some((pt, px(18.).max(1) as u32, rect))
    }
    pub fn text_input(&mut self, d: &mut Draw, r: Rect, name: bool) {
        let active = name || self.popup == Pop::None;
        let preview = if active { input::preview() } else { None };
        let (s, (start, end)) = if let Some(view) = &preview {
            (&view.text, (view.caret, view.caret))
        } else {
            (
                if name { &self.name } else { &self.query },
                input::selection(),
            )
        };
        let font = if name { 14. } else { 15. };
        let mut pos = prefix_measure(d, s, font);
        let x0 = pos(start);
        let x1 = if start == end { x0 } else { pos(end) };
        let underline = preview
            .as_ref()
            .map(|v| (pos(v.underline.start), pos(v.underline.end)));
        drop(pos);
        let offset = if active { (x1 + 3. - r[2]).max(0.) } else { 0. };
        if active {
            self.text_offset = offset;
            // Keep the candidate list anchored to the beginning of the preedit
            // rather than moving it with each newly typed letter.
            let anchor = underline.map_or(x1, |(left, _)| left);
            input::position(
                ((r[0] + (anchor - offset).max(0.)) * self.scale) as i32,
                ((r[1] + r[3] * 0.5 - 9.) * self.scale) as i32,
            )
        }
        d.clip(r);
        if active && end != start {
            d.fill(
                [r[0] + x0 - offset, r[1] + (r[3] - 20.) / 2., x1 - x0, 20.],
                3.,
                0x624989ee,
            )
        }
        if s.is_empty() {
            d.fit_text(
                if name {
                    t::GROUP_NAME.get()
                } else if matches!(self.arke, arke::Access::Ready(_)) {
                    t::SEARCH_WITH_ARKE.get()
                } else {
                    t::SEARCH_APPS.get()
                },
                [r[0] + 2., r[1], r[2] - 2., r[3]],
                font,
                self.muted(),
                false,
                false,
            )
        } else {
            d.text(
                s,
                [r[0] - offset, r[1], 4000., r[3]],
                font,
                self.fg(),
                false,
                false,
            )
        }
        if let Some((left, right)) = underline {
            let y = r[1] + r[3] * 0.5 + 11.;
            d.line(
                r[0] + left - offset,
                y,
                r[0] + right - offset,
                y,
                self.blue(),
                1.,
            );
        }
        if active && end == start {
            let x = r[0] + x1 - offset + 0.6;
            let y = r[1] + r[3] * 0.5;
            d.line(x, y - 9., x, y + 9., self.blue(), 1.35)
        }
        d.pop()
    }
    fn file_button(&mut self, d: &mut Draw, r: Rect) {
        let [x, y, w, h] = r;
        let rad = self.control_radius(h * 0.5);
        let hover = self.add(r, Act::FileSearch);
        d.fill(
            r,
            rad,
            if hover {
                self.hover_color()
            } else if self.dark {
                0x189cd4ff
            } else {
                0x10115bc6
            },
        );
        self.proximity(d, r, rad, Light::Row);
        d.glyph('\u{e8b7}', [x + 8., y, 22., h], 15., self.blue());
        let divider = x + w - 77.;
        d.fit_text(
            t::ARKE.get(),
            [x + 32., y, w - 114., h],
            13.,
            self.blue(),
            true,
            false,
        );
        d.line(divider, y + 8., divider, y + h - 8., self.line_color(), 1.);
        d.text(
            "Ctrl + Enter",
            [divider + 2., y, 71., h],
            11.,
            self.muted(),
            false,
            true,
        );
    }
    pub fn shell(&mut self, d: &mut Draw) {
        let (w, h) = (self.w, self.h);
        // Align the flat search field with the two adjacent buttons. Both
        // modes keep the text, icons and IME anchor on the same centerline.
        let search_h = if self.glass { 44. } else { 40. };
        // Keep the search field stable when switching in and out of edit mode.
        let edit_w = (d.width(t::EDIT_TILES.get(), 13.) + 46.)
            .ceil()
            .clamp(103., 166.);
        let mut r = [16., 36. - search_h * 0.5, w - 95. - edit_w, search_h];
        let search_rad = self.control_radius(search_h * 0.5);
        self.lens(d, r, search_rad);
        self.add(r, Act::Search);
        // Keep the one-DIP outline inside the solid fill. Glass already has
        // an inner highlight and keeps its original outside focus ring.
        let edge = if self.glass { 0. } else { 0.5 };
        d.stroke(
            inset(r, edge),
            search_rad - edge,
            if self.dark { 0x919fcaff } else { 0x8c3d83f5 },
            1.,
        );
        self.proximity(d, r, search_rad, Light::Button);
        d.glyph('\u{e721}', [r[0] + 9., r[1], 32., r[3]], 18., self.blue());
        let tip = [r[0] + r[2] - 58., r[1] + (r[3] - 22.) * 0.5, 46., 22.];
        self.query_box = [r[0] + 47., r[1], r[2] - 116., r[3]];
        if matches!(self.arke, arke::Access::Ready(_)) && !self.query.trim().is_empty() {
            let width = (d.width(t::ARKE.get(), 13.) + 121.)
                .ceil()
                .clamp(186., 245.);
            self.query_box[2] -= width;
            self.file_button(d, [tip[0] - width, 21., width, 30.]);
        }
        if d.visible(self.query_box) {
            self.text_input(d, self.query_box, false);
        }
        if self.query.is_empty() {
            d.stroke(tip, 7., self.line_color(), 1.);
            d.text("Ctrl K", tip, 11., self.muted(), false, true)
        } else {
            self.add(tip, Act::Clear);
            self.proximity(d, tip, 7., Light::Row);
            d.glyph('\u{e711}', tip, 15., self.fg())
        }
        r = [w - 68. - edit_w, 16., edit_w, 40.];
        let button_rad = self.control_radius(20.);
        self.lens(d, r, button_rad);
        if self.add(r, Act::Edit) || self.edit {
            d.fill(r, button_rad, self.hover_color())
        }
        self.proximity(d, r, button_rad, Light::Button);
        d.glyph(
            if self.edit { '\u{e73e}' } else { '\u{e70f}' },
            [r[0] + 10., 16., 22., 40.],
            15.,
            self.fg(),
        );
        d.fit_text(
            if self.edit {
                t::DONE.get()
            } else {
                t::EDIT_TILES.get()
            },
            [r[0] + 32., 16., edit_w - 41., 40.],
            13.,
            self.fg(),
            false,
            true,
        );
        r = [w - 57., 16., 40., 40.];
        self.lens(d, r, button_rad);
        if self.add(r, Act::Settings) || matches!(self.popup, Pop::Settings | Pop::Update) {
            d.fill(r, button_rad, self.hover_color())
        }
        self.proximity(d, r, button_rad, Light::Button);
        d.glyph('\u{e713}', r, 20., self.fg());
        if self.updates.notify {
            let dot = [r[0] + 27., r[1] + 5., 9., 9.];
            d.fill(dot, 4.5, 0xffff494f);
            d.stroke(
                dot,
                4.5,
                if self.dark { 0xff303b4b } else { 0xffffffff },
                1.4,
            );
        }
        // The bottom rail shares the same sampled field as the search and app panels.
        let y = h - 47.;
        let rail_rad = self.control_radius(19.);
        let links = [
            ('\u{e770}', t::THIS_PC.get(), "pc"),
            ('\u{e7f4}', t::DESKTOP.get(), "desktop"),
            ('\u{e896}', t::DOWNLOADS.get(), "downloads"),
            ('\u{e8a5}', t::DOCUMENTS.get(), "documents"),
            ('\u{eb9f}', t::PICTURES.get(), "pictures"),
        ];
        let widths = links.map(|(_, text, _)| d.width(text, 13.).ceil());
        let rail = rail_layout(
            w,
            y,
            d.width(&self.user, 14.),
            d.width(t::POWER.get(), 14.),
            widths,
        );
        r = rail.account;
        self.lens(d, r, rail_rad);
        if self.add(r, Act::Link("user")) {
            d.fill(r, rail_rad, self.hover_color())
        }
        self.proximity(d, r, rail_rad, Light::Button);
        let a = [r[0] + 4., y + 4., 30., 30.];
        d.grad(a, 15., 0xff5689f3, 0xff5949ca);
        d.text(
            &self.user.chars().take(2).collect::<String>().to_uppercase(),
            a,
            12.,
            0xffffffff,
            true,
            true,
        );
        d.fit_text(
            &self.user,
            [r[0] + 42., y, r[2] - 48., 38.],
            14.,
            self.fg(),
            true,
            false,
        );
        self.lens(d, rail.nav, rail_rad);
        self.proximity(d, rail.nav, rail_rad, Light::Panel);
        for (i, (glyph, text, key)) in links.into_iter().enumerate() {
            r = rail.links[i];
            if self.add(r, Act::Link(key)) {
                d.fill(inset(r, 3.), rail_rad - 3., self.hover_color())
            }
            self.proximity(d, inset(r, 3.), rail_rad - 3., Light::Row);
            let pad = ((r[2] - 22. - widths[i]) * 0.5).max(4.);
            let start = r[0] + pad;
            d.glyph(glyph, [start, y, 17., 38.], 15., self.blue());
            d.fit_text(
                text,
                [start + 22., y, r[2] - pad - 25., 38.],
                13.,
                self.fg(),
                false,
                false,
            );
        }
        r = rail.power;
        self.lens(d, r, rail_rad);
        if self.add(r, Act::Power) {
            d.fill(r, rail_rad, 0x22df4255)
        }
        self.proximity(d, r, rail_rad, Light::Button);
        d.glyph('\u{e7e8}', [r[0] + 12., y, 21., 38.], 17., self.fg());
        d.fit_text(
            t::POWER.get(),
            [r[0] + 40., y, r[2] - 46., 38.],
            14.,
            self.fg(),
            false,
            false,
        );
    }
    pub fn paint(&mut self, d: &mut Draw, m: &Model) {
        self.hits.clear();
        self.in_pop = false;
        let r = [0., 0., self.w, self.h];
        if self.popup == Pop::Guide {
            self.in_pop = true;
            self.pop_box = r;
            guide::paint(self, d, m);
            self.in_pop = false;
            self.paint_toast(d);
            return;
        }
        let outer = self.outer_radius();
        d.clear(if self.glass && self.bg.is_some() {
            0
        } else if self.dark {
            0xff202937
        } else {
            0xffeaf1fb
        });
        if self.glass {
            if let Some(b) = &self.bg {
                b.paint(d, r)
            }
            // Let the base reach the requested maximum even at the lit corner.
            let highlight = (100 - self.prefs.transparency) as u32;
            let shine = if self.dark {
                (highlight / 4) << 24 | 0x56bfff
            } else {
                (highlight * 3 / 4) << 24 | 0xffffff
            };
            d.glow(r, outer, self.w * 0.02, 0., self.w * 0.65, shine, false);
            d.stroke(
                inset(r, 0.5),
                outer - 0.5,
                if self.dark { 0x52e1efff } else { 0x95ffffff },
                1.,
            )
        }
        self.proximity(d, r, outer, Light::Rim);
        self.shell(d);
        list::paint(self, m, d);
        self.board(m, d);
        if let Some(ref drag) = self.drag {
            let [x, y] = self.mouse;
            let iconbox = [x - 29., y - 29., 58., 58.];
            self.popup_lens(d, iconbox);
            if let Some(a) = m.apps.get(drag.i) {
                self.app_icon(d, a, inset(iconbox, 10.))
            }
        }
        if self.popup != Pop::None {
            self.in_pop = true;
            pop::paint(self, m, d);
            self.in_pop = false
        }
        self.paint_toast(d);
    }
    fn paint_toast(&self, d: &mut Draw) {
        if let Some((msg, until)) = &self.toast {
            if *until > Instant::now() {
                let width = (d.width(msg, 13.) + 36.).min(self.w - 40.);
                let r = [(self.w - width) * 0.5, self.h - 106., width, 38.];
                self.popup_lens(d, r);
                d.fit_text(msg, inset(r, 4.), 13., self.fg(), false, true)
            }
        }
    }
    pub fn note(&mut self, s: impl Into<String>) {
        self.toast = Some((s.into(), Instant::now() + Duration::from_millis(1900)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn translated_shortcuts_do_not_overlap_on_small_or_wide_monitors() {
        for width in [696., 768., 962.] {
            for labels in [[39., 26., 26., 26., 26.], [38., 47., 118., 79., 43.]] {
                let rail = rail_layout(width, 627., 300., 86., labels);
                let right = |r: Rect| r[0] + r[2];
                assert!(right(rail.account) <= rail.nav[0] - 9.);
                assert!(right(rail.nav) <= rail.power[0] - 9.);
                assert_eq!(right(rail.power), width - 16.);
                assert_eq!(rail.links[0][0], rail.nav[0]);
                assert!((right(rail.links[4]) - right(rail.nav)).abs() < 0.01);
                for pair in rail.links.windows(2) {
                    assert_eq!(right(pair[0]), pair[1][0]);
                }
            }
        }
    }
    #[test]
    fn file_shortcut_never_falls_through_to_app_or_pin() {
        let mut ui = Ui {
            query: "文件".into(),
            rows: vec![7],
            selected: Some(0),
            ..Ui::default()
        };
        assert_eq!(ui.enter_action(false), Some(Act::Row(7)));
        assert_eq!(ui.enter_action(true), Some(Act::FileSearch));
        ui.rows.clear();
        assert_eq!(ui.enter_action(false), None);
        assert_eq!(ui.enter_action(true), Some(Act::FileSearch));
        ui.query = "  ".into();
        assert_eq!(ui.enter_action(true), None);
    }

    fn menu() -> Ui {
        Ui {
            w: 962.,
            h: 674.,
            scale: 1.25,
            left: 264.,
            mouse: [630., 400.],
            ..Ui::default()
        }
    }

    #[test]
    fn damage_covers_both_glows_and_clears_the_last_one_on_leave() {
        let mut u = menu();
        let r = u.hover_damage([480., 360.]).unwrap();
        assert!(r.left <= 412 && r.right >= 975 && r.top <= 262 && r.bottom >= 688);
        assert!(r.left > 0 && r.right < 1203 && r.bottom < 843);
        u.mouse = [-500., -500.];
        let corner = u.hover_damage([961., 673.]).unwrap();
        assert_eq!((corner.right, corner.bottom), (1203, 843));
        assert!(corner.left > 900 && corner.top > 600);
        assert!(u.hover_damage(u.mouse).is_none());
    }

    #[test]
    fn no_light_skips_motion_but_invalidates_each_duplicate_app_row() {
        let mut u = menu();
        u.prefs.light = false;
        u.hits = vec![
            ([17., 118., 234., 40.], Act::Row(4)),
            ([17., 400., 234., 41.], Act::Row(4)),
        ];
        u.mouse = [20., 411.];
        assert!(u.hover_damage([245., 422.]).is_none());
        let r = u.hover_damage([248., 122.]).unwrap();
        assert!(r.top <= 147 && r.bottom >= 552 && r.left <= 21 && r.right >= 314);
    }

    #[test]
    fn distant_rename_icon_and_scroll_thumb_follow_hover() {
        let mut u = menu();
        u.grids.push([282., 118., 319., 211.]);
        u.mouse = [284., 90.];
        let icon = u.hover_damage([284., 124.]).unwrap();
        assert!(icon.right >= 750);
        u.board_max = 100.;
        let thumb = u.hover_damage([260., 90.]).unwrap();
        assert!(thumb.right >= 1196 && thumb.bottom >= 773);
    }

    #[test]
    fn non_pointer_transitions_require_a_full_frame() {
        let mut u = menu();
        assert!(u.hover_only());
        u.motion = Some(Instant::now());
        assert!(!u.hover_only());
        u.motion = None;
        u.pop_index = Some(0);
        assert!(!u.hover_only());
        u.pop_index = None;
        u.slider_origin = Some(40);
        assert!(!u.hover_only());
    }

    #[test]
    fn dragging_across_the_other_slider_keeps_the_original_thumb_active() {
        let mut u = Ui {
            popup: Pop::Settings,
            in_pop: true,
            track: [50., 75., 143., 4.],
            blur_track: [50., 109., 143., 4.],
            mouse: [70., 75.],
            down: Some((Act::Blur, [70., 109.])),
            slider_origin: Some(40),
            ..Ui::default()
        };
        assert_eq!(u.slider(Act::Transparency), Some((u.track, 36)));
        assert_eq!(u.slider(Act::Blur), Some((u.blur_track, 40)));
        assert!(u.slider(Act::Power).is_none());
        assert!(!u.add(u.track, Act::Transparency));
        assert!(u.add(u.blur_track, Act::Blur));
    }

    #[test]
    fn glow_reaches_list_and_toolbar_before_pointer_enters() {
        let list = [12., 72., 252., 546.];
        let toolbar = [275., 627., 412., 38.];
        for (rect, p) in [(list, [278., 228.]), (toolbar, [490., 601.])] {
            assert!(!inside(rect, p));
            assert!(near(rect, p, 83.));
            assert!(!near(rect, [-500., -500.], 83.));
        }
        assert!(!near(toolbar, [204., 556.], 83.));
    }
}
