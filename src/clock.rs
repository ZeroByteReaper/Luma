//! Landscape clock tile. All geometry is in a 250 × 110 design space.
use crate::draw::Draw;
use windows::Win32::Foundation::SYSTEMTIME;

const FOREST: u32 = 0xff142956;

pub fn paint(d: &mut Draw, r: [f32; 4], radius: f32, now: &SYSTEMTIME) {
    let [x, y, w, h] = r;
    if w < 1. || h < 1. {
        return;
    }
    let radius = radius.clamp(0., (h * 0.25).min(w * 0.5));
    let (sx, sy) = (w / 250., h / 110.);
    let pt = |(u, v): (u16, u16)| [x + u as f32 * sx, y + v as f32 * sy];
    d.clip(r);
    d.grad(r, radius, 0xff527be4, 0xffb4c8ff);
    d.glow(r, radius, x, y, w * 0.83, 0xe5224288, false);
    d.glow(r, radius, x + w, y + h * 0.63, h, 0xeaffc0a5, false);
    let [cx, cy] = pt((189, 49));
    let scale = sy.min(sx * 1.12);
    let sun = 15. * scale;
    d.glow(r, radius, cx, cy, 53. * scale, 0xe6fff1d0, false);
    d.fill([cx - sun, cy - sun, 2. * sun, 2. * sun], sun, 0xfffff5d9);
    for cloud in [
        [(132, 38), (154, 36), (162, 37), (168, 38)],
        [(195, 27), (215, 24), (225, 26), (246, 27)],
        [(103, 57), (130, 54), (143, 55), (161, 57)],
    ] {
        d.polygon(&cloud.map(pt), 0x45ffffff);
    }

    // Close the ridges along the lower arcs, so no square corners spill
    // into the glass and no extra render targets are needed for clipping.
    let mut edge = Vec::with_capacity(18);
    for i in 0..=8 {
        let (s, c) = (std::f32::consts::FRAC_PI_2 * i as f32 / 8.).sin_cos();
        edge.push([x + w - radius + radius * c, y + h - radius + radius * s]);
    }
    for i in (0..9).rev() {
        edge.push([x + w - (edge[i][0] - x), edge[i][1]]);
    }
    let mut path = Vec::with_capacity(32);
    let mut ridge = |d: &mut Draw, points: &[(u16, u16)], color: u32| {
        path.clear();
        let spans_width = points[0].0 == 0;
        path.extend(points.iter().copied().map(pt));
        if spans_width {
            path[0][1] = path[0][1].min(y + h - radius);
        }
        path.extend_from_slice(if spans_width { &edge } else { &edge[..9] });
        d.polygon(&path, color);
    };
    ridge(
        d,
        &[
            (0, 78),
            (49, 60),
            (79, 64),
            (112, 55),
            (132, 62),
            (150, 52),
            (164, 57),
            (176, 65),
            (192, 60),
            (218, 42),
            (224, 47),
            (243, 34),
            (250, 39),
        ],
        0xff9aa9ef,
    );
    d.polygon(
        &[
            (195, 59),
            (218, 42),
            (224, 47),
            (243, 34),
            (250, 39),
            (250, 44),
            (243, 38),
            (239, 44),
            (236, 42),
            (224, 53),
            (217, 46),
            (214, 54),
            (211, 52),
        ]
        .map(pt),
        0xffe6edff,
    );
    ridge(
        d,
        &[
            (0, 80),
            (32, 75),
            (80, 79),
            (121, 69),
            (144, 74),
            (156, 70),
            (178, 76),
            (205, 62),
            (214, 64),
            (250, 48),
        ],
        0xff5973cb,
    );
    ridge(
        d,
        &[
            (0, 77),
            (23, 79),
            (58, 92),
            (90, 91),
            (132, 81),
            (154, 85),
            (191, 90),
            (250, 66),
        ],
        0xff364fa1,
    );
    ridge(
        d,
        &[
            (0, 93),
            (47, 98),
            (79, 101),
            (108, 97),
            (132, 99),
            (184, 88),
            (204, 86),
            (224, 77),
            (250, 71),
        ],
        0xff203876,
    );
    ridge(d, &[(127, 110), (182, 98), (207, 94), (250, 79)], FOREST);
    for (u, v) in [(227, 90), (239, 84), (244, 86), (221, 92), (209, 98)] {
        let pine = [
            (0, 0),
            (0, 5),
            (-5, 5),
            (-2, 11),
            (-4, 11),
            (-1, 17),
            (-2, 17),
            (0, 24),
            (3, 17),
            (1, 17),
            (5, 11),
            (3, 11),
            (6, 5),
            (1, 5),
            (1, 0),
        ];
        d.polygon(
            &pine.map(|(dx, dy)| pt(((u + dx) as u16, (v - dy) as u16))),
            FOREST,
        );
    }
    d.glow(
        r,
        radius,
        x + w * 0.2,
        y + h * 0.6,
        w * 0.5,
        0x651b3270,
        false,
    );
    let day = ["日", "一", "二", "三", "四", "五", "六"][now.wDayOfWeek as usize];
    let time = format!("{:02}:{:02}", now.wHour, now.wMinute);
    let date = format!("{}月{}日  星期{}", now.wMonth, now.wDay, day);
    let mut label = |s: &str, top: f32, height: f32, size: f32, bold: bool| {
        let bounds = [x + 0.07 * w, y + h * top, 0.82 * w, height * h];
        let mut shadow = bounds;
        shadow[1] += 1.;
        d.text(s, shadow, size, 0x80203164, bold, false);
        d.text(s, bounds, size, 0xffffffff, bold, false);
    };
    label(&time, 0.21, 0.38, (32. * scale).min(34.), true);
    label(&date, 0.59, 0.24, (13. * scale).clamp(9., 13.), false);
    d.pop();
}
