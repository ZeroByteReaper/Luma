//! First-run tour and launch preferences. The guide uses the menu's own
//! Direct2D surface. Only an explicit Apply can change a login item.
use crate::{
    draw::{Draw, Rect},
    i18n::{tour as t, update_status, Language},
    ui::{Act, Light},
    *,
};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};
mod art;
mod motion;
mod preview;
pub use preview::Preview;

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub enum Step {
    #[default]
    Intro,
    Launch,
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub enum Demo {
    #[default]
    Search,
    Tiles,
    Effects,
    Genie,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Open,
    Languages,
    SelectLanguage(Option<Language>),
    Page(Step),
    Demo(Demo),
    Speed,
    ResetSpeed,
    Replace(bool),
    Login,
    AutoUpdates,
    Apply,
    Dismiss,
}

#[derive(Default, Clone, Copy)]
pub struct Draft {
    step: Step,
    languages: bool,
    demo: Demo,
    replace: bool,
    login: bool,
    auto_updates: bool,
    original_login: bool,
    login_unavailable: bool,
    motion: motion::Motion,
}
impl Draft {
    pub(super) fn replay(&mut self) {
        self.motion.restart();
    }

    fn genie_demo(self) -> bool {
        self.step == Step::Intro && self.demo == Demo::Genie
    }

    pub fn new(step: Step, replace: bool, auto_updates: bool) -> Self {
        let state = startup::enabled();
        let login = state.unwrap_or(false);
        Self {
            step,
            replace,
            login,
            auto_updates,
            original_login: login,
            login_unavailable: state.is_err(),
            ..Self::default()
        }
    }

    fn primary(self) -> Action {
        match self.step {
            Step::Intro => Action::Page(Step::Launch),
            Step::Launch => Action::Apply,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Launch {
    replace_start: bool,
    #[serde(default = "default_updates")]
    auto_updates: bool,
}
fn default_updates() -> bool {
    true
}
const FILE: &str = "launch-v1.json";

// Replacement, automatic updates, and whether to open the first-run guide.
pub fn load(dir: &Path) -> (bool, bool, bool) {
    match fs::read(dir.join(FILE)) {
        Ok(bytes) => match serde_json::from_slice::<Launch>(&bytes) {
            Ok(launch) => (launch.replace_start, launch.auto_updates, false),
            Err(_) => (false, true, true),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            // Before 0.14 every running installation owned the Start gesture.
            let upgrading = ["layout-v2.json", "effects-v1.json", "added-v1.json"]
                .iter()
                .any(|file| dir.join(file).is_file());
            (upgrading, true, true)
        }
        Err(_) => (false, true, true),
    }
}

pub fn save(dir: &Path, replace_start: bool, auto_updates: bool) -> std::io::Result<()> {
    let path = dir.join(FILE);
    let temp = path.with_extension("tmp");
    fs::write(
        &temp,
        serde_json::to_vec(&Launch {
            replace_start,
            auto_updates,
        })?,
    )?;
    fs::rename(temp, path)
}

impl Host {
    pub(super) unsafe fn play_guide(&mut self, enabled: bool) {
        let interval = if self.ui.guide.genie_demo() { 15 } else { 33 };
        let play = enabled
            && !self.export
            && self.ui.popup == Pop::Guide
            && !(self.ui.guide.genie_demo() && self.ui.guide.motion.still_genie)
            && !self.hwnd.is_invalid()
            && SetTimer(Some(self.hwnd), GUIDE_FRAME, interval, None) != 0;
        if !play {
            let _ = KillTimer(Some(self.hwnd), GUIDE_FRAME);
            self.ui.guide_preview = None;
        }
        self.ui.guide.motion.play(play);
    }

    pub(super) unsafe fn tick_guide(&mut self) {
        if self.ui.popup != Pop::Guide || !IsWindowVisible(self.hwnd).as_bool() {
            self.play_guide(false);
            return;
        }
        if !self
            .ui
            .guide
            .advance(Instant::now(), self.ui.prefs.genie_speed)
        {
            return;
        }
        if let Err(err) = self.paint_demo() {
            trace(&format!("guide animation failed {err}"));
            self.play_guide(false);
            self.repaint();
        }
    }

    // Only the interior of the illustration changes. Leave the hit list,
    // pending pointer damage, focus ring and toast timer intact.
    fn paint_demo(&mut self) -> windows::core::Result<()> {
        let (Some(draw), Some(target)) = (&mut self.draw, &mut self.surface) else {
            return self.render();
        };
        let b = self.bounds;
        let damage = Some(art::damage(&self.ui.guide, b.scale));
        draw.begin(b.scale, damage);
        art::paint(&mut self.ui, draw, &self.model);
        draw.end(target)?;
        target.present(self.hwnd, b.at, 0., damage)
    }

    fn apply_launch(&mut self) -> Result<(), &'static str> {
        let draft = self.ui.guide;
        if !self.preview {
            let changed = draft.login != draft.original_login;
            if changed {
                startup::set(draft.login)?;
            }
            if save(&data(), draft.replace, draft.auto_updates).is_err() {
                if changed && startup::set(draft.original_login).is_err() {
                    self.ui.guide = Draft::new(Step::Launch, self.ui.replace, self.ui.updates.auto);
                    self.ui.guide.motion = draft.motion;
                    return Err(t::SAVE_FAILED.get());
                }
                return Err(t::RETRY.get());
            }
            trigger::set_replacement(draft.replace);
            self.ui.replace = draft.replace;
            self.change_update_mode(draft.auto_updates);
        }
        Ok(())
    }

    pub(super) unsafe fn guide_action(&mut self, action: Action) {
        if action == Action::Open {
            if self.show_view(Some(Step::Launch)).is_err() {
                let _ = self.show();
                self.ui.note(t::OPEN_FAILED.get());
            }
            return;
        }
        if self.ui.popup != Pop::Guide {
            return;
        }
        match action {
            Action::Open => (),
            Action::Languages | Action::SelectLanguage(_) => {
                let open = action == Action::Languages && !self.ui.guide.languages;
                self.ui.guide.languages = open;
                self.ui.toast = None;
                // The first hit is the globe button. In the popup, focus the
                // saved choice, including the separate Windows default row.
                self.ui.pop_index = self.ui.pop_index.map(|_| {
                    if open {
                        languages()
                            .position(|lang| lang == i18n::preference())
                            .unwrap_or(0)
                            + 1
                    } else {
                        0
                    }
                });
                if let Action::SelectLanguage(language) = action {
                    self.select_language(language);
                }
            }
            Action::Page(step) => {
                self.ui.guide.step = step;
                self.play_guide(true);
                self.ui.guide_preview = None;
                self.ui.pop_index = None;
                self.ui.toast = None;
            }
            Action::Demo(demo) => {
                self.ui.guide.demo = demo;
                self.ui.guide.motion.still_genie = demo == Demo::Genie && !genie::enabled();
                self.play_guide(true);
                self.ui.guide_preview = None;
            }
            Action::Speed => self.ui.guide.replay(),
            Action::ResetSpeed => {
                self.save_slider(Act::Guide(Action::Speed), effects::SPEED_DEFAULT);
            }
            Action::Replace(value) => {
                self.ui.guide.replace = value;
                self.ui.guide.motion.restart();
            }
            Action::AutoUpdates => self.ui.guide.auto_updates = !self.ui.guide.auto_updates,
            Action::Login => {
                if self.ui.guide.login_unavailable {
                    // The user may have fixed the startup item or changed
                    // languages since opening the guide. Avoid a stale error.
                    match startup::enabled() {
                        Ok(login) => {
                            self.ui.guide.login_unavailable = false;
                            self.ui.guide.login = login;
                            self.ui.guide.original_login = login;
                        }
                        Err(error) => self.ui.note(error),
                    }
                } else {
                    self.ui.guide.login = !self.ui.guide.login;
                }
            }
            Action::Apply | Action::Dismiss => {
                if action == Action::Apply {
                    if let Err(error) = self.apply_launch() {
                        self.ui.note(error);
                        return;
                    }
                }
                if self.show().is_err() {
                    self.hide();
                } else if action == Action::Apply {
                    self.ui.note(if self.preview {
                        t::PREVIEW.get()
                    } else if !ACTIVE.get() {
                        t::RESTART.get()
                    } else if self.ui.replace {
                        t::PRESS_WIN_OR_CLICK.get()
                    } else {
                        t::PRESS_CTRL_WIN.get()
                    });
                }
            }
        }
    }

    pub(super) unsafe fn guide_key(&mut self, key: VIRTUAL_KEY) {
        let count = self.ui.hits.len();
        let picker = self.ui.guide.languages;
        let action = match key {
            VK_ESCAPE if picker => Action::Languages,
            VK_HOME | VK_END if picker && count > 1 => {
                self.ui.pop_index = Some(if key == VK_HOME { 1 } else { count - 1 });
                return;
            }
            VK_LEFT | VK_RIGHT if picker => return,
            VK_ESCAPE => Action::Dismiss,
            VK_LEFT => Action::Page(Step::Intro),
            VK_RIGHT => Action::Page(Step::Launch),
            VK_TAB | VK_UP | VK_DOWN if count > usize::from(picker) => {
                let back = key == VK_UP || (key == VK_TAB && GetKeyState(VK_SHIFT.0 as i32) < 0);
                let first = usize::from(picker);
                self.ui.pop_index = Some(match self.ui.pop_index {
                    Some(i) if back && i > first => i - 1,
                    Some(i) if !back && i + 1 < count => i + 1,
                    _ if back => count - 1,
                    _ => first,
                });
                return;
            }
            VK_RETURN | VK_SPACE => match self.ui.pop_index.and_then(|i| self.ui.hits.get(i)) {
                Some((_, Act::Guide(a))) => *a,
                _ if key == VK_RETURN && !picker => self.ui.guide.primary(),
                _ => return,
            },
            _ => return,
        };
        self.guide_action(action);
    }
}

fn target(u: &mut Ui, d: &mut Draw, r: Rect, action: Action, radius: f32) -> bool {
    let hot = u.add(r, Act::Guide(action));
    if hot && u.pop_index.is_some() {
        d.stroke(ui::inset(r, -2.), radius + 2., u.blue(), 1.5);
    }
    hot
}

fn languages() -> impl Iterator<Item = Option<Language>> {
    std::iter::once(None).chain(Language::ALL.into_iter().map(Some))
}

// Keep the entire picker in the left pane, clear of the illustration's
// partial repaints. Autonyms remain readable even in an unfamiliar locale.
fn language_picker(u: &mut Ui, d: &mut Draw) {
    let open = u.guide.languages;
    let r = [161., 31., 221., 37.];
    let hot = if open {
        // First hit catches clicks outside the rows, including the globe.
        // The keyboard only traverses the rows while the list is open.
        u.add([0., 0., u.w, u.h], Act::Guide(Action::Languages));
        true
    } else {
        target(u, d, r, Action::Languages, 11.)
    };
    if hot {
        d.fill(r, 11., u.hover_color());
    }
    d.stroke(r, 11., if open { u.blue() } else { u.line_color() }, 1.);
    d.glyph('\u{e774}', [169., 31., 29., 37.], 16., u.blue());
    let automatic = i18n::preference().is_none();
    d.fit_text(
        i18n::current().name(),
        [201., 31., if automatic { 98. } else { 144. }, 37.],
        13.5,
        u.fg(),
        false,
        false,
    );
    if automatic {
        let badge = [303., 39., 42., 21.];
        d.fill(badge, 6., if u.dark { 0xff20385a } else { 0xffe5eeff });
        d.fit_text(t::AUTO.get(), badge, 11., u.blue(), true, true);
    }
    d.glyph(
        if open { '\u{e70e}' } else { '\u{e70d}' },
        [347., 31., 27., 37.],
        11.,
        u.muted(),
    );
    if !open {
        return;
    }
    let panel = [32., 78., 350., 383.];
    d.fill(panel, 14., if u.dark { 0xff1d293b } else { 0xffffffff });
    d.stroke(panel, 14., u.line_color(), 1.);
    d.line(48., 120., 366., 120., u.line_color(), 1.);
    for (i, language) in languages().enumerate() {
        let active = language == i18n::preference();
        let y = if i == 0 { 83. } else { 91. + 33. * i as f32 };
        let row = [38., y, 338., 32.];
        let hover = target(u, d, row, Action::SelectLanguage(language), 8.);
        if hover || active {
            d.fill(
                row,
                8.,
                if hover {
                    u.hover_color()
                } else if u.dark {
                    0xff20385a
                } else {
                    0xffecf3ff
                },
            );
        }
        u.proximity(d, row, 8., Light::Row);
        if active {
            d.glyph('\u{e73e}', [47., y, 23., 32.], 13., u.blue());
        }
        let label = match language {
            None => t::SYSTEM.get(),
            Some(language) => language.name(),
        };
        d.fit_text(
            label,
            [78., y, 284., 32.],
            13.5,
            if active { u.blue() } else { u.fg() },
            active,
            false,
        );
    }
}

fn option(u: &mut Ui, d: &mut Draw, y: f32, action: Action, icon: char, label: &str, hint: &str) {
    let state = u.guide;
    let active = match action {
        Action::Demo(demo) => state.demo == demo,
        Action::Replace(on) => state.replace == on,
        _ => false,
    };
    let height = if matches!(action, Action::Demo(_)) {
        68.
    } else {
        76.
    };
    let r = [32., y, 350., height];
    let y = y + (height - 76.) * 0.5;
    let hot = target(u, d, r, action, 14.);
    if active {
        d.fill(r, 14., if u.dark { 0xff20385a } else { 0xffecf3ff });
        d.stroke(
            ui::inset(r, 0.5),
            14.,
            if u.dark { 0xff5488bf } else { 0xffbdd4fa },
            1.,
        );
    } else if hot {
        d.fill(r, 14., u.hover_color());
    }
    u.proximity(d, r, 14., Light::Row);
    let badge = [46., y + 19., 38., 38.];
    if active {
        d.grad(badge, 11., 0xff438ffb, 0xff345be8);
    } else {
        d.fill(badge, 11., if u.dark { 0xff27374c } else { 0xffedf1f8 });
    }
    d.glyph(
        icon,
        badge,
        18.,
        if active { 0xffffffff } else { u.muted() },
    );
    let ink = if active { u.blue() } else { u.fg() };
    d.fit_text(label, [98., y + 13., 235., 25.], 15., ink, true, false);
    d.fit_text(
        hint,
        [98., y + 39., 239., 22.],
        12.5,
        u.muted(),
        false,
        false,
    );
    if matches!(action, Action::Replace(_)) {
        let radio = [345., y + 29., 18., 18.];
        if active {
            d.fill(radio, 9., u.blue());
            d.fill(
                ui::inset(radio, 5.),
                4.,
                if u.dark { 0xff172338 } else { 0xffffffff },
            );
        } else {
            d.stroke(radio, 9., u.line_color(), 1.6);
        }
    } else if hot || active {
        d.glyph('\u{e76c}', [343., y + 24., 22., 28.], 12., ink);
    }
}

fn launch(u: &mut Ui, d: &mut Draw) {
    option(
        u,
        d,
        167.,
        Action::Replace(false),
        '\u{e765}',
        t::KEEP.get(),
        t::PRESS_CTRL_WIN.get(),
    );
    option(
        u,
        d,
        246.,
        Action::Replace(true),
        '\u{e80f}',
        t::REPLACE.get(),
        t::PRESS_WIN_OR_CLICK.get(),
    );
    d.line(44., 330., 370., 330., u.line_color(), 1.);
    let hint = if u.guide.login_unavailable {
        t::LOGIN_UNAVAILABLE.get()
    } else {
        t::LOGIN_HINT.get()
    };
    for (y, action, icon, label, desc, on) in [
        (
            336.,
            Action::Login,
            '\u{e945}',
            t::LOGIN.get(),
            hint,
            u.guide.login,
        ),
        (
            402.,
            Action::AutoUpdates,
            '\u{e895}',
            update_status::AUTO.get(),
            update_status::HINT.get(),
            u.guide.auto_updates,
        ),
    ] {
        let r = [32., y, 350., 62.];
        if target(u, d, r, action, 14.) {
            d.fill(r, 14., u.hover_color());
        }
        u.proximity(d, r, 14., Light::Row);
        d.glyph(icon, [46., y + 12., 38., 38.], 19., u.muted());
        d.fit_text(label, [98., y + 8., 215., 22.], 15., u.fg(), true, false);
        d.fit_text(
            desc,
            [98., y + 32., 215., 20.],
            12.5,
            u.muted(),
            false,
            false,
        );
        let track = [322., y + 20., 42., 22.];
        if on {
            d.fill(track, 11., 0xff346ae7);
        } else {
            d.stroke(track, 11., u.muted(), 1.1);
        }
        d.fill(
            [if on { 345. } else { 327. }, y + 24., 14., 14.],
            7.,
            if on { 0xffffffff } else { u.muted() },
        );
    }
}

pub(super) const SPEED_TRACK: Rect = [490., 426., 306., 5.];

fn speed_control(u: &mut Ui, d: &mut Draw) {
    let panel = [428., 380., 431., 67.];
    let white = 0xffffffff;
    let muted = 0xffd2e4ff;
    d.fill(panel, 15., 0xad10234c);
    d.stroke(panel, 15., 0x43ffffff, 1.);
    let label = t::GENIE_SPEED.get();
    let width = (d.width(label, 14.) + 7.).min(135.);
    d.fit_text(label, [444., 384., width, 26.], 14., white, true, false);
    let speed = u.prefs.genie_speed;
    let value = format!(
        "{}.{}×",
        speed / effects::SPEED_UNIT,
        speed % effects::SPEED_UNIT
    );
    let badge = [450. + width, 387., 49., 21.];
    d.fill(badge, 7., 0xffdeecff);
    d.text(&value, badge, 13., 0xff154893, true, true);
    let note = if u.guide.motion.still_genie {
        Some(t::REDUCED_MOTION.get())
    } else if !u.prefs.genie {
        Some(t::PREVIEW_ONLY.get())
    } else {
        None
    };
    if let Some(note) = note {
        d.fit_text(
            note,
            [506. + width, 384., 238. - width, 26.],
            12.,
            muted,
            false,
            false,
        );
    }

    let hit = [438., 412., 410., 31.];
    let hot = target(u, d, hit, Action::Speed, 10.);
    let [x, y, w, h] = SPEED_TRACK;
    let offset = |n| {
        w * f32::from(n - effects::SPEED_MIN) / f32::from(effects::SPEED_MAX - effects::SPEED_MIN)
    };
    let fill = offset(speed);
    let cx = x + fill;
    let cy = y + h * 0.5;
    d.text("0.5×", [440., 412., 40., 31.], 12., muted, false, true);
    d.text("2.0×", [806., 412., 40., 31.], 12., muted, false, true);
    d.fill(SPEED_TRACK, h * 0.5, 0x48ffffff);
    if fill > 0. {
        d.fill([x, y, fill, h], h * 0.5, 0xff75d9ff);
    }
    d.fill(
        [x + offset(effects::SPEED_DEFAULT) - 1., y - 2., 2., 9.],
        1.,
        0xcbffffff,
    );
    if hot {
        d.fill([cx - 14., cy - 14., 28., 28.], 14., 0x4e78ceff);
    }
    d.fill([cx - 8., cy - 8., 16., 16.], 8., white);
    d.fill([cx - 4.5, cy - 4.5, 9., 9.], 4.5, 0xff2c78eb);

    let reset = [750., 385., 98., 25.];
    let hover = target(u, d, reset, Action::ResetSpeed, 8.);
    d.fill(reset, 8., if hover { 0x48ffffff } else { 0x1cffffff });
    d.glyph('\u{e72c}', [753., 385., 23., 25.], 12., white);
    d.fit_text(
        t::RESET_SPEED.get(),
        [775., 385., 68., 25.],
        12.,
        white,
        false,
        true,
    );
}

fn footer(u: &mut Ui, d: &mut Draw) {
    let intro = u.guide.step == Step::Intro;
    d.line(0., 479.5, u.w, 479.5, u.line_color(), 1.);
    for (i, x, step, title) in [
        (1, 32., Step::Intro, t::INTRO.get()),
        (2, 212., Step::Launch, t::LAUNCH.get()),
    ] {
        let r = [x, 500., 148., 38.];
        let hot = target(u, d, r, Action::Page(step), 10.);
        if hot {
            d.fill(r, 10., u.hover_color())
        }
        let current = u.guide.step == step;
        let circle = [x + 7., 507., 24., 24.];
        d.fill(
            circle,
            12.,
            if current { 0xff326be9 } else { u.hover_color() },
        );
        let ink = if current { 0xffffffff } else { u.muted() };
        if !intro && i == 1 {
            d.glyph('\u{e73e}', circle, 11., u.blue());
        } else {
            d.text(if i == 1 { "1" } else { "2" }, circle, 12., ink, true, true);
        }
        d.fit_text(
            title,
            [x + 39., 500., 104., 38.],
            13.,
            if current { u.blue() } else { u.muted() },
            current,
            false,
        );
    }
    d.line(184., 519., 208., 519., u.line_color(), 1.);
    let secondary = [574., 499., 134., 42.];
    if target(
        u,
        d,
        secondary,
        if intro {
            Action::Dismiss
        } else {
            Action::Page(Step::Intro)
        },
        11.,
    ) {
        d.fill(secondary, 11., u.hover_color());
    }
    d.fit_text(
        if intro { t::SKIP.get() } else { t::BACK.get() },
        secondary,
        14.,
        u.muted(),
        false,
        true,
    );
    let primary = [722., 498., 141., 43.];
    let hot = target(u, d, primary, u.guide.primary(), 12.);
    d.fill([722., 501., 141., 43.], 12., 0x20355dcb);
    let colors = if hot {
        (0xff2867ea, 0xff214dcc)
    } else {
        (0xff397bf6, 0xff2c5ce1)
    };
    d.grad(primary, 12., colors.0, colors.1);
    d.fit_text(
        if intro {
            t::NEXT.get()
        } else {
            t::FINISH.get()
        },
        [733., 498., 92., 43.],
        14.5,
        0xffffffff,
        true,
        true,
    );
    d.glyph(
        if intro { '\u{e72a}' } else { '\u{e73e}' },
        [821., 498., 22., 43.],
        14.,
        0xffffffff,
    );
}

fn page(u: &mut Ui, d: &mut Draw) {
    let intro = u.guide.step == Step::Intro;
    let (title, hint) = if intro {
        (t::WELCOME.get(), t::WELCOME_HINT.get())
    } else {
        (t::LAUNCH_TITLE.get(), t::LAUNCH_HINT.get())
    };
    d.fit_text(title, [40., 86., 350., 48.], 29., u.fg(), true, false);
    d.fit_text(hint, [41., 135., 355., 24.], 14., u.muted(), false, false);
    if intro {
        option(
            u,
            d,
            167.,
            Action::Demo(Demo::Search),
            '\u{e721}',
            t::SEARCH.get(),
            t::SEARCH_HINT.get(),
        );
        option(
            u,
            d,
            242.,
            Action::Demo(Demo::Tiles),
            '\u{e8a9}',
            t::TILES.get(),
            t::TILES_HINT.get(),
        );
        option(
            u,
            d,
            317.,
            Action::Demo(Demo::Effects),
            '\u{e790}',
            t::APPEARANCE.get(),
            t::APPEARANCE_HINT.get(),
        );
        option(
            u,
            d,
            392.,
            Action::Demo(Demo::Genie),
            '\u{e8a7}',
            i18n::menus::GENIE.get(),
            i18n::menus::GENIE_HINT.get(),
        );
    } else {
        launch(u, d);
    }
}

pub fn paint(u: &mut Ui, d: &mut Draw, m: &Model) {
    d.clear(if u.dark { 0xff151e2c } else { 0xfffbfcff });
    art::brand(d);
    d.text("Luma", [86., 32., 72., 35.], 20., u.fg(), true, false);
    language_picker(u, d);
    if u.guide.languages {
        // The illustration keeps playing, but the footer is not interactive
        // until the language popup is dismissed.
        u.in_pop = false;
    } else {
        page(u, d);
    }
    if d.visible(art::SKY) {
        art::paint(u, d, m);
    }
    if u.guide.genie_demo() {
        speed_control(u, d);
    }
    footer(u, d);
    let close = [837., 36., 30., 30.];
    let hot = target(u, d, close, Action::Dismiss, 15.);
    d.fill(close, 15., if hot { 0x65ffffff } else { 0x35ffffff });
    d.glyph('\u{e711}', close, 13., 0xffffffff);
    u.in_pop = true;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_input_stays_in_the_demo_and_respects_cancel_and_reset() {
        let mut host = Host::new(HWND::default()).unwrap();
        host.preview = true;
        host.ui.popup = Pop::Guide;
        host.ui.guide.demo = Demo::Genie;
        host.ui.prefs.genie = false;
        host.ui.prefs.genie_speed = effects::SPEED_DEFAULT;
        let original = host.ui.prefs;
        let action = Act::Guide(Action::Speed);
        host.ui.hits.push(([438., 412., 410., 31.], action));
        host.ui.pop_index = Some(0);
        // No live HWND or preferences file. Exercise the same paths as
        // keyboard focus, a wheel notch and an in-progress captured drag.
        unsafe {
            host.keyboard(VK_LEFT);
            assert_eq!(host.ui.prefs.genie_speed, 5);
            host.keyboard(VK_END);
            host.keyboard(VK_RIGHT);
            assert_eq!(host.ui.prefs.genie_speed, 20);
            host.keyboard(VK_HOME);
            host.keyboard(VK_LEFT);
            assert_eq!(host.ui.prefs.genie_speed, 5);
            host.wheel([580., 425.], 96.);
            assert_eq!(host.ui.prefs.genie_speed, 6);
            host.ui.down = Some((action, [580., 425.]));
            host.ui.slider_origin = Some(6);
            host.pointer(WM_MOUSEMOVE, [1000., 120.]);
            assert_eq!(host.ui.prefs.genie_speed, 20);
            host.keyboard(VK_ESCAPE);
            assert_eq!(host.ui.prefs.genie_speed, 6);
            assert_eq!(host.ui.popup, Pop::Guide);
            assert!(host.ui.slider_origin.is_none() && host.ui.down.is_none());
            host.wheel([580., 425.], 96.);
            assert_eq!(host.ui.prefs.genie_speed, 7);
            host.guide_action(Action::ResetSpeed);
            assert_eq!(host.ui.prefs.genie_speed, 6);
        }
        assert_eq!(host.ui.guide.step, Step::Intro);
        assert_eq!(host.ui.guide.demo, Demo::Genie);
        assert_eq!(host.ui.prefs, original);
    }

    #[test]
    fn genie_is_a_separate_demo_and_never_changes_the_effect_setting() -> windows::core::Result<()>
    {
        let mut host = Host::new(HWND::default()).unwrap();
        host.preview = true;
        host.ui.popup = Pop::Guide;
        host.ui.w = 896.;
        host.ui.h = 560.;
        host.ui.scale = 1.;
        host.ui.prefs.genie = false;
        host.ui.mouse = [-500.; 2];
        let mut surface = panel::Surface::new(896, 560)?;
        let mut d = Draw::new(&surface, None, draw::Backend::Dc)?;
        for language in Language::ALL {
            i18n::set_for_test(language);
            d.begin(1., None);
            host.ui.paint(&mut d, &host.model);
            d.end(&mut surface)?;
            let hit = host.ui.hit([120., 426.]);
            assert_eq!(hit, Act::Guide(Action::Demo(Demo::Genie)));
            let Act::Guide(action) = hit else {
                unreachable!()
            };
            // These two actions only change the in-memory demo selection.
            unsafe { host.guide_action(action) };
            d.begin(1., None);
            host.ui.paint(&mut d, &host.model);
            d.end(&mut surface)?;
            assert!(host.ui.guide_preview.is_some());
            assert_eq!(host.ui.hit([600., 428.]), Act::Guide(Action::Speed));
            assert_eq!(host.ui.hit([800., 396.]), Act::Guide(Action::ResetSpeed));
            unsafe { host.guide_action(Action::Demo(Demo::Search)) };
            assert!(host.ui.guide_preview.is_none());
            assert!(!host.ui.prefs.genie);
        }
        Ok(())
    }

    #[test]
    fn language_picker_keeps_pending_startup_choices() {
        // No window or real settings changes. Supply the hit order normally
        // produced by the guide, then exercise the same key handlers.
        let mut host = Host::new(HWND::default()).unwrap();
        host.preview = true;
        host.ui.popup = Pop::Guide;
        host.ui.guide = Draft {
            step: Step::Launch,
            login: true,
            replace: true,
            ..Draft::default()
        };
        host.ui.hits.push(([0.; 4], Act::Guide(Action::Languages)));
        host.ui
            .hits
            .extend(languages().map(|lang| ([0.; 4], Act::Guide(Action::SelectLanguage(lang)))));
        let mut press = |key| {
            // The preview only visits the in-memory selector and never
            // dispatches Apply or Dismiss to a window.
            unsafe { host.guide_key(key) }
            assert!(host.ui.guide.replace && host.ui.guide.login);
            assert_eq!(host.ui.guide.step, Step::Launch);
            assert!(!host.ui.replace);
            host.ui.pop_index
        };
        i18n::set_for_test(Language::En);
        assert_eq!(press(VK_DOWN), Some(0));
        assert_eq!(press(VK_RETURN), Some(4));
        assert_eq!(press(VK_HOME), Some(1));
        assert_eq!(press(VK_UP), Some(11));
        assert_eq!(press(VK_DOWN), Some(1));
        assert_eq!(press(VK_ESCAPE), Some(0));
        assert_eq!(i18n::preference(), Some(Language::En));
        assert_eq!(press(VK_RETURN), Some(4));
        assert_eq!(press(VK_END), Some(11));
        assert_eq!(press(VK_RETURN), Some(0));
        assert_eq!(i18n::preference(), Some(Language::Ko));
        assert!(!host.ui.guide.languages);
    }

    #[test]
    fn fresh_install_upgrade_and_saved_modes() -> std::io::Result<()> {
        let dir = std::env::temp_dir().join(format!("luma-mode-test-{}", std::process::id()));
        fs::create_dir(&dir)?;
        assert_eq!(load(&dir), (false, true, true));
        let previous = dir.join("layout-v2.json");
        fs::write(&previous, b"{}")?;
        assert_eq!(load(&dir), (true, true, true));
        fs::write(dir.join(FILE), br#"{"replace_start":true}"#)?;
        assert_eq!(load(&dir), (true, true, false));
        for value in [false, true, false] {
            save(&dir, value, !value)?;
            assert_eq!(load(&dir), (value, !value, false));
        }
        assert_eq!(fs::read(&previous)?, b"{}");
        fs::write(dir.join(FILE), b"bad input")?;
        assert_eq!(load(&dir), (false, true, true));
        fs::remove_file(previous)?;
        fs::remove_file(dir.join(FILE))?;
        fs::remove_dir(dir)
    }
}
