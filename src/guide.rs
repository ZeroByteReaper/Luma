//! First-run tour and launch preferences. The guide uses the menu's own
//! Direct2D surface. Only an explicit Apply can change a login item.
use crate::{
    draw::{Draw, Rect},
    ui::{Act, Light},
    *,
};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};
mod art;
mod motion;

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
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Open,
    Page(Step),
    Demo(Demo),
    Replace(bool),
    Login,
    Apply,
    Dismiss,
}

#[derive(Default, Clone, Copy)]
pub struct Draft {
    step: Step,
    demo: Demo,
    replace: bool,
    login: bool,
    original_login: bool,
    error: Option<&'static str>,
    motion: motion::Motion,
}
impl Draft {
    pub fn new(step: Step, replace: bool) -> Self {
        let state = startup::enabled();
        let login = state.unwrap_or(false);
        Self {
            step,
            replace,
            login,
            original_login: login,
            error: state.err(),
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
}
const FILE: &str = "launch-v1.json";

pub fn load(dir: &Path) -> (bool, bool) {
    match fs::read(dir.join(FILE)) {
        Ok(bytes) => match serde_json::from_slice::<Launch>(&bytes) {
            Ok(launch) => (launch.replace_start, false),
            Err(_) => (false, true),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            // Before 0.14 every running installation owned the Start gesture.
            let upgrading = ["layout-v2.json", "effects-v1.json", "added-v1.json"]
                .iter()
                .any(|file| dir.join(file).is_file());
            (upgrading, true)
        }
        Err(_) => (false, true),
    }
}

pub fn save(dir: &Path, replace_start: bool) -> std::io::Result<()> {
    let path = dir.join(FILE);
    let temp = path.with_extension("tmp");
    fs::write(&temp, serde_json::to_vec(&Launch { replace_start })?)?;
    fs::rename(temp, path)
}

impl Host {
    pub(super) unsafe fn play_guide(&mut self, enabled: bool) {
        let play = enabled
            && !self.export
            && self.ui.popup == Pop::Guide
            && SetTimer(Some(self.hwnd), GUIDE_FRAME, 33, None) != 0;
        if !play {
            let _ = KillTimer(Some(self.hwnd), GUIDE_FRAME);
        }
        self.ui.guide.motion.play(play);
    }

    pub(super) unsafe fn tick_guide(&mut self) {
        if self.ui.popup != Pop::Guide || !IsWindowVisible(self.hwnd).as_bool() {
            self.play_guide(false);
            return;
        }
        if !self.ui.guide.advance(Instant::now()) {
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
        art::paint(&self.ui, draw, &self.model);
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
            if save(&data(), draft.replace).is_err() {
                if changed && startup::set(draft.original_login).is_err() {
                    self.ui.guide = Draft::new(Step::Launch, self.ui.replace);
                    self.ui.guide.motion = draft.motion;
                    return Err("保存失败，请检查 Windows 启动项");
                }
                return Err("未保存启动设置，请重试");
            }
            trigger::set_replacement(draft.replace);
            self.ui.replace = draft.replace;
        }
        Ok(())
    }

    pub(super) unsafe fn guide_action(&mut self, action: Action) {
        if action == Action::Open {
            if self.show_view(Some(Step::Launch)).is_err() {
                let _ = self.show();
                self.ui.note("暂时无法打开启动设置");
            }
            return;
        }
        if self.ui.popup != Pop::Guide {
            return;
        }
        match action {
            Action::Open => (),
            Action::Page(step) => {
                self.ui.guide.step = step;
                self.ui.guide.motion.restart();
                self.ui.pop_index = None;
                self.ui.toast = None;
            }
            Action::Demo(demo) => {
                self.ui.guide.demo = demo;
                self.ui.guide.motion.restart();
            }
            Action::Replace(value) => {
                self.ui.guide.replace = value;
                self.ui.guide.motion.restart();
            }
            Action::Login => {
                if let Some(error) = self.ui.guide.error {
                    self.ui.note(error);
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
                        "预览模式，未更改启动设置"
                    } else if !ACTIVE.get() {
                        "快捷键未启用，请重启 Luma"
                    } else if self.ui.replace {
                        "按 Win 键或点击开始按钮打开 Luma"
                    } else {
                        "按 Ctrl + Win 打开 Luma"
                    });
                }
            }
        }
    }

    pub(super) unsafe fn guide_key(&mut self, key: VIRTUAL_KEY) {
        let count = self.ui.hits.len();
        let action = match key {
            VK_ESCAPE => Action::Dismiss,
            VK_LEFT => Action::Page(Step::Intro),
            VK_RIGHT => Action::Page(Step::Launch),
            VK_TAB | VK_UP | VK_DOWN if count != 0 => {
                let back = key == VK_UP || (key == VK_TAB && GetKeyState(VK_SHIFT.0 as i32) < 0);
                let i = self.ui.pop_index;
                self.ui.pop_index = Some(if back {
                    (i.unwrap_or(0) + count - 1) % count
                } else {
                    i.map_or(0, |i| (i + 1) % count)
                });
                return;
            }
            VK_RETURN | VK_SPACE => match self.ui.pop_index.and_then(|i| self.ui.hits.get(i)) {
                Some((_, Act::Guide(a))) => *a,
                _ if key == VK_RETURN => self.ui.guide.primary(),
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

fn option(u: &mut Ui, d: &mut Draw, y: f32, action: Action, icon: char, label: &str, hint: &str) {
    let state = u.guide;
    let active = match action {
        Action::Demo(demo) => state.demo == demo,
        Action::Replace(on) => state.replace == on,
        _ => false,
    };
    let r = [32., y, 350., 76.];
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
    d.text(label, [98., y + 13., 235., 25.], 15., ink, true, false);
    d.text(
        hint,
        [98., y + 39., 250., 22.],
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
        172.,
        Action::Replace(false),
        '\u{e765}',
        "保留 Windows 开始菜单",
        "用 Ctrl + Win 打开 Luma",
    );
    option(
        u,
        d,
        254.,
        Action::Replace(true),
        '\u{e80f}',
        "替换原生开始菜单",
        "按 Win 键或点击开始按钮打开 Luma",
    );
    d.line(44., 349., 370., 349., u.line_color(), 1.);
    let r = [32., 363., 350., 72.];
    if target(u, d, r, Action::Login, 14.) {
        d.fill(r, 14., u.hover_color());
    }
    u.proximity(d, r, 14., Light::Row);
    d.glyph('\u{e945}', [46., 379., 38., 38.], 19., u.muted());
    d.text(
        "开机自启动",
        [98., 376., 200., 22.],
        15.,
        u.fg(),
        true,
        false,
    );
    let hint = if u.guide.error.is_some() {
        "暂时不可用，点击查看原因"
    } else {
        "登录 Windows 后在后台启动"
    };
    d.text(hint, [98., 401., 225., 20.], 12.5, u.muted(), false, false);
    let track = [322., 388., 42., 22.];
    let on = u.guide.login;
    if on {
        d.fill(track, 11., 0xff346ae7);
    } else {
        d.stroke(track, 11., u.muted(), 1.1);
    }
    d.fill(
        [if on { 345. } else { 327. }, 392., 14., 14.],
        7.,
        if on { 0xffffffff } else { u.muted() },
    );
}

fn footer(u: &mut Ui, d: &mut Draw) {
    let intro = u.guide.step == Step::Intro;
    d.line(0., 479.5, u.w, 479.5, u.line_color(), 1.);
    for (i, x, step, title) in [
        (1, 32., Step::Intro, "认识 Luma"),
        (2, 171., Step::Launch, "启动设置"),
    ] {
        let r = [x, 500., 111., 38.];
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
        d.text(
            title,
            [x + 39., 500., 72., 38.],
            13.,
            if current { u.blue() } else { u.muted() },
            current,
            false,
        );
    }
    d.line(145., 519., 167., 519., u.line_color(), 1.);
    let secondary = [617., 499., 91., 42.];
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
    d.text(
        if intro { "跳过引导" } else { "上一步" },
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
    d.text(
        if intro { "下一步" } else { "开始使用" },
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

pub fn paint(u: &mut Ui, d: &mut Draw, m: &Model) {
    d.clear(if u.dark { 0xff151e2c } else { 0xfffbfcff });
    art::brand(d);
    d.text("Luma", [86., 32., 132., 35.], 20., u.fg(), true, false);
    let intro = u.guide.step == Step::Intro;
    let (title, hint) = if intro {
        ("欢迎使用 Luma", "选择一项功能，查看使用方法。")
    } else {
        ("选择唤起方式", "随时可以在右上角的设置里更改。")
    };
    d.text(title, [40., 86., 350., 48.], 29., u.fg(), true, false);
    d.text(hint, [41., 135., 355., 24.], 14., u.muted(), false, false);
    if intro {
        option(
            u,
            d,
            177.,
            Action::Demo(Demo::Search),
            '\u{e721}',
            "快速搜索",
            "用拼音找应用，用 Arke 搜文件",
        );
        option(
            u,
            d,
            263.,
            Action::Demo(Demo::Tiles),
            '\u{e8a9}',
            "整理磁贴",
            "拖动排列，右键调整大小和分组",
        );
        option(
            u,
            d,
            349.,
            Action::Demo(Demo::Effects),
            '\u{e790}',
            "个性外观",
            "调节液态玻璃、贴近光晕和弹性拖拽",
        );
    } else {
        launch(u, d);
    }
    if d.visible(art::SKY) {
        art::paint(u, d, m);
    }
    footer(u, d);
    let close = [837., 36., 30., 30.];
    let hot = target(u, d, close, Action::Dismiss, 15.);
    d.fill(close, 15., if hot { 0x65ffffff } else { 0x35ffffff });
    d.glyph('\u{e711}', close, 13., 0xffffffff);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_install_upgrade_and_saved_modes() -> std::io::Result<()> {
        let dir = std::env::temp_dir().join(format!("luma-mode-test-{}", std::process::id()));
        fs::create_dir(&dir)?;
        assert_eq!(load(&dir), (false, true));
        let previous = dir.join("layout-v2.json");
        fs::write(&previous, b"{}")?;
        assert_eq!(load(&dir), (true, true));
        for value in [false, true, false] {
            save(&dir, value)?;
            assert_eq!(load(&dir), (value, false));
        }
        assert_eq!(fs::read(&previous)?, b"{}");
        fs::write(dir.join(FILE), b"bad input")?;
        assert_eq!(load(&dir), (false, true));
        fs::remove_file(previous)?;
        fs::remove_file(dir.join(FILE))?;
        fs::remove_dir(dir)
    }
}
