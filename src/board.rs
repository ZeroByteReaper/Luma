use crate::{
    draw::{Draw, Rect},
    ui::*,
    *,
};
use std::time::Instant;
const GAP: f32 = 5.;
fn cell(r: Rect, x: u16, y: u16, w: u16, h: u16) -> Rect {
    let u = (r[2] + GAP) / 6.;
    [
        r[0] + x as f32 * u,
        r[1] + y as f32 * u,
        u * w as f32 - GAP,
        u * h as f32 - GAP,
    ]
}
impl Ui {
    pub fn animate(&mut self) {
        if self.prefs.elastic {
            self.from.clone_from(&self.positions);
            self.motion = Some(Instant::now())
        }
    }
    pub fn drag_move(&mut self, m: &Model) {
        let (act, at) = match self.down {
            Some(v) => v,
            None => return,
        };
        let (Act::Tile(i) | Act::Row(i)) = act else {
            return;
        };
        let [x, y] = self.mouse;
        let Some(app) = m.apps.get(i) else { return };
        if self.drag.is_none() {
            if (x - at[0]).hypot(y - at[1]) < 6. {
                return;
            }
            let (w, h) = layout::tile(&m.groups, &app.id)
                .map(|(_, t)| (t.w, t.h))
                .unwrap_or((2, 2));
            let (dx, dy) = self
                .positions
                .get(&i)
                .filter(|_| matches!(act, Act::Tile(_)))
                .map(|r| ((at[0] - r[0]) / r[2], (at[1] - r[1]) / r[3]))
                .unwrap_or((0.5, 0.5));
            self.drag = Some(Drag {
                i,
                dx,
                dy,
                size: (w, h),
                cell: None,
                plan: None,
                target: None,
            });
        }
        let Some(drag) = &mut self.drag else { return };
        let (w, h) = drag.size;
        let mut goal = None;
        if y >= 72. && y < self.h - 56. && x > self.left {
            if y < 92. {
                self.board_scroll = (self.board_scroll - 9.).max(0.)
            }
            if y > self.h - 78. {
                self.board_scroll = (self.board_scroll + 9.).min(self.board_max)
            }
            if let Some((g, r)) = self
                .grids
                .iter()
                .enumerate()
                .find(|(_, r)| inside(**r, [x, y]))
            {
                let u = (r[2] + GAP) / 6.;
                let col = ((x - r[0]) / u - drag.dx * w as f32)
                    .round()
                    .clamp(0., (6 - w) as f32) as u16;
                let row = ((y - r[1]) / u - drag.dy * h as f32)
                    .round()
                    .clamp(0., 2048.) as u16;
                goal = Some((g, col, row))
            }
        }
        if drag.cell == goal {
            return;
        }
        drag.cell = goal;
        drag.target = None;
        drag.plan = goal.and_then(|(g, x, y)| {
            let plan = layout::plan(&m.groups, &app.id, g, x, y, self.prefs.elastic);
            let r = self.grids[g];
            let (x, y) = plan
                .as_ref()
                .and_then(|p| layout::tile(p, &app.id))
                .map(|(_, t)| (t.x, t.y))
                .unwrap_or((x, y));
            drag.target = Some(cell(r, x, y, w, h));
            plan
        });
        self.animate()
    }
    pub fn board(&mut self, m: &Model, d: &mut Draw) {
        let view = self.board_view();
        let cols = if self.w < 726. { 1 } else { 2 };
        let width = (self.w - self.left - 41. - 18. * (cols - 1) as f32) / cols as f32;
        let step = (width + GAP) / 6.;
        let mut offset = [0.; 2];
        self.grids.clear();
        let preview = if self.prefs.elastic {
            self.drag.as_mut().and_then(|d| d.plan.take())
        } else {
            None
        };
        let groups = preview.as_ref().unwrap_or(&m.groups);
        for (i, g) in m.groups.iter().enumerate() {
            let c = i % cols;
            let rows = g
                .tiles
                .iter()
                .chain(&groups[i].tiles)
                .map(|t| t.y + t.h)
                .max()
                .unwrap_or(0);
            let height = (step * (rows + if self.edit { 2 } else { 0 }) as f32 - GAP).max(
                if self.drag.is_some() {
                    step * 4. - GAP
                } else {
                    step * 2. - GAP
                },
            );
            self.grids.push([
                self.left + 18. + c as f32 * (width + 18.),
                72. + offset[c] + 46.,
                width,
                height,
            ]);
            offset[c] += 46. + height
        }
        let extra = if self.edit && groups.len() < 64 {
            60.
        } else {
            0.
        };
        let add_y = offset[groups.len() % cols];
        offset[groups.len() % cols] += extra;
        self.board_max = (offset[0].max(offset[1]) + 14. - view[3]).max(0.);
        self.board_scroll = self.board_scroll.clamp(0., self.board_max);
        let t = self
            .motion
            .map(|t| t.elapsed().as_secs_f32() / 0.205)
            .unwrap_or(1.);
        let progress = if t >= 1. {
            self.motion = None;
            self.from.clear();
            1.
        } else {
            1. - (1. - t).powi(3) * (1. - 1.9 * t)
        };
        self.positions.clear();
        d.clip(view);
        for (n, g) in groups.iter().enumerate() {
            self.grids[n][1] -= self.board_scroll;
            let grid = self.grids[n];
            let [x, y, w, h] = grid;
            if y + h < 72. || y - 46. > self.h - 56. {
                continue;
            }
            let head = [x, y - 46., w, 46.];
            let title = [x + 4., y - 46., w - 36., 46.];
            if d.visible(head) {
                if let Some(tint) = self.contrast_tint() {
                    let width = (d.width(g.display_name(), 14.) + 18.).min(w - 24.);
                    d.fill([x - 3., y - 36., width, 26.], 11., tint);
                }
                d.text(g.display_name(), title, 14., self.fg(), true, false);
            }
            if self.edit || (self.popup == Pop::None && inside(head, self.mouse)) {
                let a = [x + w - 31., y - 38., 30., 30.];
                if a[1] >= 72. && self.add(a, Act::Rename(n)) {
                    d.fill(a, 13., self.hover_color())
                }
                self.proximity(d, a, 13., Light::Row);
                d.glyph('\u{e70f}', a, 14., self.muted())
            }
            if self.edit || self.drag.is_some() || g.tiles.is_empty() {
                d.stroke(grid, 7., self.line_color(), 1.);
                for k in 1..6 {
                    let xx = x + step * k as f32 - 2.5;
                    d.line(xx, y, xx, y + h, self.line_color(), 0.6)
                }
                for k in 1..((h + GAP) / step).round() as i32 {
                    let yy = y + step * k as f32 - 2.5;
                    if yy > 72. && yy < self.h - 56. {
                        d.line(x, yy, x + w, yy, self.line_color(), 0.6)
                    }
                }
            }
            for tile in &g.tiles {
                let Some(i) = m.apps.iter().position(|a| a.id == tile.id) else {
                    continue;
                };
                if self.drag.as_ref().is_some_and(|v| v.i == i) {
                    continue;
                }
                let mut r = cell(grid, tile.x, tile.y, tile.w, tile.h);
                if let Some(prev) = self.from.get(&i) {
                    for k in 0..4 {
                        r[k] = prev[k] + (r[k] - prev[k]) * progress
                    }
                }
                if r[1] + r[3] <= 72. || r[1] >= self.h - 56. {
                    continue;
                }
                self.positions.insert(i, r);
                let mut hit = r;
                hit[1] = hit[1].max(72.);
                hit[3] = (r[1] + r[3]).min(self.h - 56.) - hit[1];
                let over = self.add(hit, Act::Tile(i));
                if !d.visible(r) {
                    continue;
                }
                let a = &m.apps[i];
                let small = tile.w == 1;
                let radius = if self.glass {
                    if small {
                        12.
                    } else if tile.h == 4 {
                        21.
                    } else {
                        16.
                    }
                } else {
                    4.
                };
                if a.is_named("时钟") && tile.w == 4 && tile.h == 2 {
                    clock::paint(d, r, radius, &self.now);
                    self.proximity(d, r, radius, Light::Button);
                } else {
                    self.lens(d, r, radius);
                    if over {
                        d.fill(r, radius, self.hover_color())
                    }
                    self.proximity(d, r, radius, Light::Button);
                    let size = (if small {
                        27.0f32
                    } else if tile.h == 4 {
                        64.
                    } else {
                        42.
                    })
                    .min(r[3] * 0.61);
                    self.app_icon(
                        d,
                        a,
                        [
                            r[0] + (r[2] - size) / 2.,
                            r[1] + (r[3] - size) / 2. - if small { 0. } else { 5. },
                            size,
                            size,
                        ],
                    );
                    if !small {
                        let name = if a.name == "Microsoft Clipchamp" {
                            "Clipchamp"
                        } else {
                            &a.name
                        };
                        d.text(
                            name,
                            [r[0] + 9., r[1] + r[3] - 25., r[2] - 15., 20.],
                            12.,
                            self.fg(),
                            false,
                            false,
                        )
                    }
                }
                if !self.prefs.light && over {
                    d.stroke(r, radius, self.blue(), 1.3)
                }
                if self.edit {
                    let close = [r[0] + r[2] - 23., r[1] + 3., 20., 20.];
                    d.fill(close, 10., if self.dark { 0xff293951 } else { 0xfaffffff });
                    d.glyph('\u{e711}', close, 10., self.fg())
                }
            }
        }
        if extra > 0. {
            let r = [
                self.left + 18. + (groups.len() % cols) as f32 * (width + 18.),
                84. + add_y - self.board_scroll,
                width,
                40.,
            ];
            if r[1] >= 72. && r[1] + 40. < self.h - 55. && self.add(r, Act::NewGroup) {
                d.fill(r, 12., self.hover_color())
            }
            d.stroke(r, 12., self.line_color(), 1.);
            self.proximity(d, r, 12., Light::Button);
            d.text(msg::ADD_GROUP.get(), r, 13., self.blue(), false, true)
        }
        if let (Some(plan), Some(drag)) = (preview, self.drag.as_mut()) {
            drag.plan = Some(plan);
        }
        if let Some(drag) = &self.drag {
            if let Some(r) = drag.target {
                let c = if drag.plan.is_some() {
                    0xff418bff
                } else {
                    0xffdc5068
                };
                d.fill(r, 12., c & 0x38ffffff);
                d.stroke(inset(r, 1.), 12., c, 2.)
            }
        }
        if self.board_max > 0. && inside(view, self.mouse) {
            let h = view[3];
            let s = (h * h / (h + self.board_max)).max(25.);
            d.fill(
                [
                    self.w - 9.,
                    view[1] + (h - s) * self.board_scroll / self.board_max,
                    4.,
                    s,
                ],
                2.,
                0x687587a1,
            )
        }
        d.pop()
    }
}
