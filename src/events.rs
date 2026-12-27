use crate::{layout::Group, ui::*, *};
const GENIE_SPEED: Act = Act::Guide(guide::Action::Speed);

fn slider_range(action: Act) -> (u8, u8) {
    if action == GENIE_SPEED {
        (effects::SPEED_MIN, effects::SPEED_MAX)
    } else {
        (0, 100)
    }
}

fn slider_value_at(action: Act, x: f32, track: draw::Rect) -> u8 {
    let (min, max) = slider_range(action);
    let fraction = ((x - track[0]) / track[2].max(1.)).clamp(0., 1.);
    min + (fraction * f32::from(max - min)).round() as u8
}

impl Host {
    pub fn slider_focused(&self) -> bool {
        self.focused_slider().is_some()
    }
    fn focused_slider(&self) -> Option<(Act, u8)> {
        let u = &self.ui;
        if u.popup != Pop::Guide && (u.popup != Pop::Settings || !u.glass) {
            return None;
        }
        let action = u.hits.get(u.pop_index?)?.1;
        let (_, value) = u.slider(action)?;
        Some((action, value))
    }
    fn preview_slider(&mut self, action: Act, value: u8) {
        match action {
            GENIE_SPEED => self.ui.prefs.genie_speed = value,
            Act::Transparency if self.ui.prefs.transparency != value => {
                self.ui.prefs.transparency = value;
                if let Some(bg) = self.ui.bg.as_mut() {
                    bg.retint(self.ui.dark, value);
                }
            }
            Act::Blur if self.ui.prefs.blur != value => {
                self.ui.prefs.blur = value;
                self.update_blur();
            }
            _ => (),
        }
    }
    pub(super) fn save_slider(&mut self, action: Act, value: u8) {
        let Some((_, current)) = self.ui.slider(action) else {
            return;
        };
        let before = self.ui.slider_origin.take().unwrap_or(current);
        self.preview_slider(action, value);
        if action == GENIE_SPEED {
            // Drag updates the current illustration in place. Start a full
            // open/close cycle once on release, or on each keyboard step.
            self.ui.guide.replay();
        }
        if before != value && !self.preview && effects::save(self.ui.prefs).is_err() {
            self.preview_slider(action, before);
            self.ui.note(if action == GENIE_SPEED {
                msg::EFFECTS_FAILED.get()
            } else {
                msg::GLASS_FAILED.get()
            });
        }
    }
    pub fn cancel_slider(&mut self) {
        if let Some(before) = self.ui.slider_origin.take() {
            if let Some((action, _)) = self.ui.down.take() {
                self.preview_slider(action, before);
            }
            unsafe {
                let _ = ReleaseCapture();
            }
        }
    }
    pub fn popup(&mut self, next: Pop) {
        self.cancel_slider();
        let u = &mut self.ui;
        let leaving_update = u.popup == Pop::Update && next != Pop::Update;
        if matches!(u.popup, Pop::Name(_)) {
            input::set(&u.query, false)
        }
        if let Pop::Name(idx) = next {
            u.name = idx
                .and_then(|n| self.model.groups.get(n))
                .map(|g| g.display_name().to_owned())
                .unwrap_or_default();
            input::set(&u.name, true)
        }
        if next == Pop::Power {
            u.can_hibernate = power::can_hibernate()
        }
        u.popup = next;
        u.pop_index = None;
        u.pop_scroll = 0.;
        u.pop_max = 0.;
        u.down = None;
        if leaving_update {
            self.reset_update_view();
        }
    }
    pub fn typing(&mut self) {
        if matches!(self.ui.popup, Pop::Name(_)) {
            self.ui.name = input::get();
            return;
        }
        self.popup(Pop::None);
        let u = &mut self.ui;
        let query = input::get();
        // Leave Win-to-first-frame and subsequent keystrokes free of Arke I/O.
        if !query.trim().is_empty() && u.query.trim().is_empty() {
            u.arke = arke::Access::detect();
        }
        u.query = query;
        u.list_scroll = 0.;
        u.selected = if u.query.trim().is_empty() {
            None
        } else {
            Some(0)
        };
    }
    pub fn cancel(&mut self) {
        self.cancel_slider();
        let u = &mut self.ui;
        u.down = None;
        if u.drag.take().is_some() {
            u.animate()
        }
    }
    fn commit(&mut self, groups: Option<Vec<Group>>) {
        let Some(g) = groups else {
            self.ui.note(msg::DRAG_HINT.get());
            return;
        };
        if self.model.save(g) {
            self.ui.animate()
        } else {
            self.ui.note(msg::LAYOUT_FAILED.get())
        }
    }
    pub unsafe fn action(&mut self, a: Act) {
        let pop = self.ui.popup;
        let app_id = |i| self.model.apps.get(i).map(|a: &App| a.id.clone());
        let mut changes = None;
        match a {
            Act::Nothing | Act::Transparency | Act::Blur => return,
            Act::Close => {}
            Act::Search | Act::NameInput => {
                let Some(draw) = self.draw.as_mut() else {
                    return;
                };
                let u = &self.ui;
                let (r, s, size) = if a == Act::Search {
                    (u.query_box, &u.query, 15.)
                } else {
                    (u.name_box, &u.name, 14.)
                };
                let mut pos = 0;
                let mut previous = 0.;
                for (i, ch) in s.char_indices() {
                    let w = draw.width(&s[..i + ch.len_utf8()], size);
                    if u.mouse[0] - r[0] + u.text_offset < (previous + w) * 0.5 {
                        break;
                    }
                    previous = w;
                    pos += ch.len_utf16()
                }
                input::focus();
                input::select(pos, pos);
                return;
            }
            Act::Clear => {
                input::set("", false);
                self.typing();
                return;
            }
            Act::FileSearch => {
                match self.ui.arke.open(&self.ui.query) {
                    Ok(()) => self.hide(),
                    Err(reason) => self.ui.note(reason),
                }
                return;
            }
            Act::Settings => return self.popup(Pop::Settings),
            Act::CheckUpdate => return self.check_updates(true),
            Act::ShowUpdate => {
                if self.ui.updates.available.is_some() {
                    self.popup(Pop::Update);
                }
                return;
            }
            Act::OpenRelease => return self.open_release(),
            Act::RemindLater | Act::SkipVersion => {
                return self.dismiss_release(a == Act::SkipVersion)
            }
            Act::Guide(action) => return self.guide_action(action),
            Act::Letters => return self.popup(Pop::Letters),
            Act::Jump(c) => {
                if let Some((_, y)) = self.ui.letters.iter().find(|e| e.0 == c) {
                    self.ui.list_scroll = *y;
                    self.ui.selected = None
                }
            }
            Act::Expand => {
                self.ui.expanded = !self.ui.expanded;
                self.ui.selected = None;
                self.ui.list_scroll = 0.
            }
            Act::Edit => {
                self.ui.edit = !self.ui.edit;
                if self.ui.edit {
                    self.ui.note(msg::EDIT_HINT.get())
                }
            }
            Act::Power => return self.popup(Pop::Power),
            Act::PowerOp(key) => {
                if pop == Pop::Power && key != "lock" {
                    return self.popup(Pop::Confirm(key));
                }
                if ((key == "lock" && pop == Pop::Power) || pop == Pop::Confirm(key))
                    && IsWindowVisible(self.hwnd).as_bool()
                    && GetForegroundWindow() == self.hwnd
                {
                    match power::request(key) {
                        Ok(()) => self.hide(),
                        Err(e) => self.ui.note(format!("{} · {e}", msg::POWER_FAILED.get())),
                    }
                }
            }
            Act::Quit => PostQuitMessage(0),
            Act::Link(key) => {
                if catalog::shortcut(key) {
                    self.hide()
                } else {
                    self.ui.note(msg::LOCATION_FAILED.get())
                }
            }
            Act::Refresh => {
                self.model.scan(self.hwnd, Scan::Manual);
                self.ui.note(msg::REFRESHING.get())
            }
            Act::Effect(key) => {
                if let Some(next) = self.ui.prefs.toggled(key) {
                    if effects::save(next).is_err() {
                        self.ui.note(msg::EFFECTS_FAILED.get());
                        return;
                    }
                    self.ui.prefs = next;
                    if key == "all" || key == "acrylic" {
                        let (_, transparent) = effects::theme();
                        self.configure_glass(
                            self.bounds,
                            self.ui.dark,
                            transparent && next.acrylic,
                        );
                    }
                    if !next.elastic {
                        self.ui.from.clear();
                        self.ui.motion = None
                    }
                }
                return;
            }
            Act::Row(i) | Act::Tile(i) if self.ui.edit => return self.action(Act::Pin(i)),
            Act::Row(i) | Act::Tile(i) | Act::Open(i) => {
                if let Some(app) = self.model.apps.get(i) {
                    if catalog::open_app(app).is_ok() {
                        self.hide()
                    } else {
                        self.ui.note(msg::APP_FAILED.get())
                    }
                }
            }
            Act::Pin(i) => {
                let Some(id) = app_id(i) else { return };
                changes = Some(if layout::tile(&self.model.groups, &id).is_some() {
                    Some(layout::remove(&self.model.groups, &id))
                } else {
                    layout::place(&self.model.groups, &id, 0)
                });
            }
            Act::PickGroup(i) => return self.popup(Pop::ToGroup(i)),
            Act::Resize(i, w, h) => {
                if let Some(id) = app_id(i) {
                    changes = Some(layout::resize(&self.model.groups, &id, w, h))
                }
            }
            Act::Place(i, n) => {
                if let Some(id) = app_id(i) {
                    changes = Some(layout::place(&self.model.groups, &id, n))
                }
            }
            Act::Rename(n) => return self.popup(Pop::Name(Some(n))),
            Act::NewGroup => return self.popup(Pop::Name(None)),
            Act::SaveGroup => {
                let Pop::Name(idx) = pop else { return };
                let name = self.ui.name.trim().to_string();
                if name.is_empty() || name.chars().count() > 36 {
                    self.ui.note(msg::GROUP_LENGTH.get());
                    return;
                }
                let mut g = self.model.groups.clone();
                if let Some(i) = idx {
                    if let Some(v) = g.get_mut(i) {
                        v.rename(name)
                    }
                } else {
                    g.push(Group::named(name));
                    self.ui.board_scroll = 1e6
                }
                changes = Some(Some(g))
            }
            Act::DeleteGroup(n) => {
                let mut g = self.model.groups.clone();
                if g.len() > 1 && g.get(n).is_some_and(|v| v.tiles.is_empty()) {
                    g.remove(n);
                    changes = Some(Some(g))
                }
            }
        }
        if let Some(next) = changes {
            self.commit(next)
        }
        self.popup(Pop::None)
    }
    pub unsafe fn keyboard(&mut self, v: VIRTUAL_KEY) {
        if self.ui.slider_origin.is_some() {
            if v == VK_ESCAPE {
                self.cancel_slider();
            }
            return;
        }
        if let Some((action, old)) = self.focused_slider() {
            let (min, max) = slider_range(action);
            let value = match v {
                VK_LEFT => Some(old.saturating_sub(1).max(min)),
                VK_RIGHT => Some((old + 1).min(max)),
                VK_HOME => Some(min),
                VK_END => Some(max),
                _ => None,
            };
            if let Some(value) = value {
                self.save_slider(action, value);
                return;
            }
        }
        if self.ui.popup == Pop::Guide {
            return self.guide_key(v);
        }
        if self.ui.popup == Pop::Update {
            let u = &mut self.ui;
            match v {
                VK_ESCAPE => return self.popup(Pop::Settings),
                VK_HOME => {
                    u.pop_scroll = 0.;
                    return;
                }
                VK_END => {
                    u.pop_scroll = u.pop_max;
                    return;
                }
                VK_PRIOR | VK_NEXT => {
                    let dy = if v == VK_PRIOR { -112. } else { 112. };
                    u.pop_scroll = (u.pop_scroll + dy).clamp(0., u.pop_max);
                    return;
                }
                _ => (),
            }
        }
        if v == VK_ESCAPE {
            if self.ui.down.is_some() {
                self.cancel();
                let _ = ReleaseCapture();
            } else if self.ui.popup != Pop::None {
                self.popup(Pop::None)
            } else if !self.ui.query.is_empty() {
                self.action(Act::Clear)
            } else if self.ui.edit {
                self.ui.edit = false
            } else {
                self.hide()
            }
            return;
        }
        if v == VK_K || v == VK_F || v == VK_A {
            if v != VK_A {
                self.popup(Pop::None)
            }
            input::focus();
            input::select(0, usize::MAX);
            return;
        }
        let u = &mut self.ui;
        if v == VK_RETURN {
            if u.popup == Pop::None {
                if let Some(action) = u.enter_action(GetKeyState(VK_CONTROL.0 as i32) < 0) {
                    self.action(action)
                }
            } else if let Some(&(_, a)) = u.pop_index.and_then(|j| u.hits.get(j)) {
                self.action(a)
            } else if matches!(u.popup, Pop::Name(_)) {
                self.action(Act::SaveGroup)
            }
            return;
        }
        let prev = v == VK_UP || (v == VK_TAB && GetKeyState(VK_SHIFT.0 as i32) < 0);
        let step = |curr: Option<usize>, n: usize| match curr {
            Some(i) => {
                if prev {
                    (i + n - 1) % n
                } else {
                    (i + 1) % n
                }
            }
            None => {
                if prev {
                    n - 1
                } else {
                    0
                }
            }
        };
        if u.popup != Pop::None {
            if !u.hits.is_empty() {
                u.pop_index = Some(step(u.pop_index, u.hits.len()))
            }
        } else if !u.rows.is_empty() {
            let next = step(u.selected, u.rows.len());
            u.selected = Some(next);
            let pos = u.row_pos[next];
            let top = pos - u.list_scroll;
            if top < 46. {
                u.list_scroll = (pos - 46.).max(0.)
            } else if top + 49. > u.h - 128. {
                u.list_scroll = (pos + 49. - (u.h - 128.)).min(u.list_max)
            }
        }
    }
    pub unsafe fn pointer(&mut self, msg: u32, p: [f32; 2]) {
        self.ui.mouse = p;
        self.ui.pop_index = None;
        // Bind drag and release to the pressed track, even if the cursor
        // crosses the other slider or leaves the settings panel.
        if let Some((action, _)) = self.ui.down {
            if let Some((track, _)) = self.ui.slider(action) {
                let value = slider_value_at(action, p[0], track);
                match msg {
                    WM_MOUSEMOVE => self.preview_slider(action, value),
                    WM_LBUTTONUP => {
                        self.ui.down = None;
                        self.save_slider(action, value);
                        self.ui.pop_index = self.ui.hits.iter().position(|h| h.1 == action);
                        let _ = ReleaseCapture();
                    }
                    WM_RBUTTONUP => self.cancel_slider(),
                    _ => (),
                }
                return;
            }
        }
        let act = self.ui.hit(p);
        match msg {
            WM_MOUSEMOVE => self.ui.drag_move(&self.model),
            WM_RBUTTONUP => {
                self.cancel();
                if self.ui.popup == Pop::Guide {
                    return;
                }
                self.ui.anchor = p;
                if self.ui.popup != Pop::None {
                    self.popup(Pop::None);
                    return;
                }
                if let Act::Tile(i) | Act::Row(i) = act {
                    self.popup(Pop::Context(i))
                } else if let Some(i) = self
                    .ui
                    .grids
                    .iter()
                    .position(|r| inside([r[0], r[1] - 46., r[2], 46.], p))
                {
                    self.popup(Pop::Name(Some(i)))
                }
            }
            WM_LBUTTONDOWN => {
                if self.ui.popup != Pop::Guide {
                    input::focus();
                }
                if self.ui.popup != Pop::None && !inside(self.ui.pop_box, p) {
                    self.popup(Pop::None);
                    return;
                }
                self.ui.down = Some((act, p));
                let _ = SetCapture(self.hwnd);
                if let Some((track, current)) = self.ui.slider(act) {
                    self.ui.slider_origin = Some(current);
                    self.preview_slider(act, slider_value_at(act, p[0], track));
                }
            }
            WM_LBUTTONUP => {
                let down = self.ui.down.take();
                if let Some(drag) = self.ui.drag.take() {
                    if let Some(g) = drag.plan {
                        self.ui
                            .positions
                            .insert(drag.i, [p[0] - 28., p[1] - 28., 56., 56.]);
                        self.commit(Some(g))
                    } else {
                        self.ui.animate()
                    }
                } else if down.is_some_and(|v| v.0 == act) {
                    if self.ui.popup == Pop::None {
                        self.ui.anchor = p
                    }
                    self.action(act)
                }
                let _ = ReleaseCapture();
            }
            _ => {}
        }
    }
    pub fn wheel(&mut self, p: [f32; 2], delta: f32) {
        if self.ui.slider_origin.is_some() {
            return;
        }
        let action = self.ui.hit(p);
        if let Some((_, current)) = self.ui.slider(action) {
            let ticks = (delta / 96.).round() as i32;
            let step = if ticks == 0 {
                delta.signum() as i32
            } else {
                ticks
            };
            let (min, max) = slider_range(action);
            let increment = if action == GENIE_SPEED { 1 } else { 5 };
            let next =
                (i32::from(current) + step * increment).clamp(i32::from(min), i32::from(max));
            self.save_slider(action, next as u8);
            return;
        }
        let u = &mut self.ui;
        if u.popup != Pop::None {
            u.pop_scroll = (u.pop_scroll - delta).clamp(0., u.pop_max)
        } else if p[0] < u.left {
            u.list_scroll = (u.list_scroll - delta).clamp(0., u.list_max)
        } else {
            u.board_scroll = (u.board_scroll - delta).clamp(0., u.board_max)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thumb_center_stays_on_track_even_when_dragging_outside() {
        for width in [143., 234.] {
            let r = [17., 2., width, 4.];
            for (offset, value) in [
                (-20., 0),
                (0., 0),
                (width / 2., 50),
                (width, 100),
                (width + 8., 100),
            ] {
                assert_eq!(slider_value_at(Act::Blur, 17. + offset, r), value);
            }
        }
    }
}
