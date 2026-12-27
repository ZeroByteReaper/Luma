use crate::{
    data,
    i18n::{messages as msg, Language},
    search::App,
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

const COLUMNS: u16 = 6;
const LAST_ROW: u16 = 2048;

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct Group {
    name: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    custom_name: bool,
    pub tiles: Vec<Tile>,
}
impl Group {
    pub fn named(name: String) -> Self {
        Self {
            name,
            custom_name: true,
            tiles: Vec::new(),
        }
    }

    pub fn rename(&mut self, name: String) {
        if self.display_name() != name {
            self.name = name;
            self.custom_name = true;
        }
    }

    pub fn display_name(&self) -> &str {
        // Existing v2 layouts store the original Simplified Chinese headings.
        // Translate just the six stock titles and never rewrite the saved text.
        if !self.custom_name {
            for text in [
                msg::MY_APPS,
                msg::TOOLS,
                msg::WORK,
                msg::SYSTEM_TOOLS,
                msg::DAILY,
                msg::CREATIVE,
            ] {
                if self.name == text.in_language(Language::ZhCn) {
                    return text.get();
                }
            }
        }
        &self.name
    }
}
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct Tile {
    pub id: String,
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
}
impl Tile {
    fn size_ok(w: u16, h: u16) -> bool {
        matches!((w, h), (1, 1) | (2, 2) | (4, 2) | (4, 4))
    }
    fn overlaps(&self, b: &Self) -> bool {
        self.x < b.x + b.w && b.x < self.x + self.w && self.y < b.y + b.h && b.y < self.y + self.h
    }
}

// Each grid row fits in six bits. Reserve space for a large tile starting at LAST_ROW.
struct Grid([u8; LAST_ROW as usize + 4]);
impl Grid {
    fn empty() -> Self {
        Self([0; LAST_ROW as usize + 4])
    }
    fn free(&self, t: &Tile, x: u16, y: u16) -> bool {
        let mask = ((1u8 << t.w) - 1) << x;
        self.0[y as usize..(y + t.h) as usize]
            .iter()
            .all(|r| r & mask == 0)
    }
    fn occupy(&mut self, t: &Tile) {
        let mask = ((1u8 << t.w) - 1) << t.x;
        for row in &mut self.0[t.y as usize..(t.y + t.h) as usize] {
            *row |= mask;
        }
    }
    fn first(&self, t: &Tile) -> Option<(u16, u16)> {
        for y in 0..=LAST_ROW {
            for x in 0..=COLUMNS - t.w {
                if self.free(t, x, y) {
                    return Some((x, y));
                }
            }
        }
        None
    }
    // Search by Manhattan distance. Prefer the same column, down before up.
    fn nearest(&self, t: &Tile) -> Option<(u16, u16)> {
        let either_side =
            |v: u16, d: u16| std::iter::once(v + d).chain(v.checked_sub(d).filter(|_| d != 0));
        for d in 1..=LAST_ROW + COLUMNS - 1 {
            for dx in 0..=d.min(COLUMNS - 1) {
                let dy = d - dx;
                for x in either_side(t.x, dx) {
                    if x + t.w > COLUMNS {
                        continue;
                    }
                    for y in either_side(t.y, dy) {
                        if y <= LAST_ROW && self.free(t, x, y) {
                            return Some((x, y));
                        }
                    }
                }
            }
        }
        None
    }
}

pub fn valid(groups: &[Group]) -> bool {
    let mut ids = HashSet::new();
    !groups.is_empty()
        && groups.len() <= 64
        && groups.iter().all(|g| {
            let mut grid = Grid::empty();
            !g.name.trim().is_empty()
                && g.name.chars().count() <= 36
                && g.tiles.iter().all(|t| {
                    if t.id.is_empty()
                        || !ids.insert(&t.id)
                        || !Tile::size_ok(t.w, t.h)
                        || t.x > COLUMNS - t.w
                        || t.y > LAST_ROW
                        || !grid.free(t, t.x, t.y)
                    {
                        return false;
                    }
                    grid.occupy(t);
                    true
                })
        })
}

pub fn tile<'a>(groups: &'a [Group], id: &str) -> Option<(usize, &'a Tile)> {
    groups
        .iter()
        .enumerate()
        .find_map(|(i, g)| g.tiles.iter().find(|t| t.id == id).map(|t| (i, t)))
}

pub fn remove(groups: &[Group], id: &str) -> Vec<Group> {
    let mut out = groups.to_vec();
    for group in &mut out {
        group.tiles.retain(|t| t.id != id);
    }
    out
}

fn take_or_new(groups: &mut [Group], id: &str) -> (Option<usize>, Tile) {
    for (index, g) in groups.iter_mut().enumerate() {
        if let Some(i) = g.tiles.iter().position(|t| t.id == id) {
            return (Some(index), g.tiles.remove(i));
        }
    }
    (
        None,
        Tile {
            id: id.into(),
            x: 0,
            y: 0,
            w: 2,
            h: 2,
        },
    )
}

pub fn place(groups: &[Group], id: &str, group: usize) -> Option<Vec<Group>> {
    if id.is_empty() || group >= groups.len() {
        return None;
    }
    let mut out = groups.to_vec();
    let (_, mut t) = take_or_new(&mut out, id);
    let mut grid = Grid::empty();
    for other in &out[group].tiles {
        grid.occupy(other);
    }
    (t.x, t.y) = grid.first(&t)?;
    out[group].tiles.push(t);
    Some(out)
}

pub fn resize(groups: &[Group], id: &str, w: u16, h: u16) -> Option<Vec<Group>> {
    if !Tile::size_ok(w, h) {
        return None;
    }
    let mut out = groups.to_vec();
    let (from, mut t) = take_or_new(&mut out, id);
    let tiles = &mut out[from?].tiles;
    (t.w, t.h, t.x) = (w, h, t.x.min(COLUMNS - w));
    let mut grid = Grid::empty();
    grid.occupy(&t);
    for other in tiles.iter().filter(|a| !a.overlaps(&t)) {
        grid.occupy(other);
    }
    for other in tiles.iter_mut().filter(|a| a.overlaps(&t)) {
        (other.x, other.y) = grid.first(other)?;
        grid.occupy(other);
    }
    tiles.push(t);
    Some(out)
}

// Always plan from the saved layout, so moving the pointer back or cancelling
// a drag cannot leave the neighboring tiles in a partially rearranged state.
pub fn plan(
    groups: &[Group],
    id: &str,
    group: usize,
    x: u16,
    y: u16,
    elastic: bool,
) -> Option<Vec<Group>> {
    if id.is_empty() || group >= groups.len() || y > LAST_ROW {
        return None;
    }
    let mut out = groups.to_vec();
    let (from, mut t) = take_or_new(&mut out, id);
    if x > COLUMNS - t.w {
        return None;
    }
    let origin = (t.x, t.y);
    (t.x, t.y) = (x, y);
    let tiles = &mut out[group].tiles;
    let mut hits: Vec<_> = tiles
        .iter()
        .enumerate()
        .filter_map(|(i, other)| other.overlaps(&t).then_some(i))
        .collect();
    if let (Some(old), [i]) = (from, hits.as_slice()) {
        let other = &tiles[*i];
        if (t.w, t.h) == (other.w, other.h) {
            let mut other = tiles.remove(*i);
            (t.x, t.y) = (other.x, other.y);
            (other.x, other.y) = origin;
            out[old].tiles.push(other);
            out[group].tiles.push(t);
            return Some(out);
        }
    }
    if !hits.is_empty() {
        if !elastic {
            return None;
        }
        let mut grid = Grid::empty();
        grid.occupy(&t);
        for other in tiles.iter().filter(|a| !a.overlaps(&t)) {
            grid.occupy(other);
        }
        hits.sort_unstable_by_key(|&i| {
            let a = &tiles[i];
            (std::cmp::Reverse(a.w * a.h), a.y, a.x)
        });
        for i in hits {
            let other = &mut tiles[i];
            (other.x, other.y) = grid.nearest(other)?;
            grid.occupy(other);
        }
    }
    tiles.push(t);
    Some(out)
}
pub fn pinned(groups: &[Group]) -> Vec<String> {
    groups
        .iter()
        .flat_map(|g| g.tiles.iter().map(|t| t.id.clone()))
        .collect()
}
fn group(title: &str) -> Group {
    Group {
        name: title.to_owned(),
        custom_name: false,
        tiles: vec![],
    }
}
fn initial(apps: &[App], old: Option<Vec<String>>) -> Vec<Group> {
    if let Some(old) = old {
        let mut groups = vec![group("我的应用"), group("常用工具")];
        for (n, id) in old
            .into_iter()
            .filter(|id| apps.iter().any(|a| a.id == *id))
            .enumerate()
        {
            groups[(n / 6) % 2].tiles.push(Tile {
                id,
                x: (n % 3 * 2) as _,
                y: ((n / 12 * 2 + n % 6 / 3) * 2) as _,
                w: 2,
                h: 2,
            })
        }
        return groups;
    }
    let mut out = vec![
        group("高效工作"),
        group("系统工具"),
        group("日常应用"),
        group("影音与创作"),
    ];
    for (g, name, x, y, w, h) in [
        (0, "时钟", 0, 0, 4, 2),
        (0, "Microsoft Edge", 4, 0, 2, 2),
        (0, "Arke", 0, 2, 2, 2),
        (0, "Codex", 2, 2, 2, 2),
        (0, "Argus", 4, 2, 2, 2),
        (1, "设置", 0, 0, 2, 2),
        (1, "计算器", 2, 0, 2, 2),
        (1, "任务管理器", 4, 0, 1, 1),
        (1, "控制面板", 5, 0, 1, 1),
        (1, "运行", 4, 1, 1, 1),
        (1, "Windows PowerShell", 5, 1, 1, 1),
        (1, "终端", 0, 2, 2, 2),
        (1, "文件资源管理器", 2, 2, 2, 2),
        (1, "截图工具", 4, 2, 2, 2),
        (2, "记事本", 0, 0, 2, 2),
        (2, "LocalSend", 2, 0, 2, 2),
        (2, "PlainApp", 4, 0, 2, 2),
        (2, "Microsoft To Do", 0, 2, 2, 2),
        (2, "Outlook", 2, 2, 1, 1),
        (2, "OneDrive", 3, 2, 1, 1),
        (2, "便笺", 2, 3, 1, 1),
        (2, "手机连接", 3, 3, 1, 1),
        (2, "Microsoft Store", 4, 2, 2, 2),
        (3, "照片", 0, 0, 2, 2),
        (3, "画图", 2, 0, 2, 2),
        (3, "媒体播放器", 4, 0, 2, 2),
        (3, "相机", 0, 2, 2, 2),
        (3, "录音机", 2, 2, 2, 2),
        (3, "Microsoft Clipchamp", 4, 2, 2, 2),
    ] {
        if let Some(app) = apps.iter().find(|a| a.is_named(name)) {
            out[g].tiles.push(Tile {
                id: app.id.clone(),
                x,
                y,
                w,
                h,
            });
        }
    }
    out
}
pub fn load(apps: &[App]) -> Vec<Group> {
    if let Some(mut groups) = std::fs::read(data().join("layout-v2.json"))
        .ok()
        .and_then(|v| serde_json::from_slice::<Vec<Group>>(&v).ok())
        .filter(|v| valid(v))
    {
        for g in &mut groups {
            g.tiles.retain(|t| apps.iter().any(|a| a.id == t.id));
        }
        return groups;
    }
    let old = std::fs::read(data().join("pins.json"))
        .ok()
        .and_then(|v| serde_json::from_slice(&v).ok());
    initial(apps, old)
}
pub fn save(groups: &[Group]) -> bool {
    let tmp = data().join("layout-v2.tmp");
    valid(groups)
        && serde_json::to_vec(groups).is_ok_and(|bytes| std::fs::write(&tmp, bytes).is_ok())
        && std::fs::rename(tmp, data().join("layout-v2.json")).is_ok()
}
#[cfg(test)]
mod tests {
    use super::*;

    fn pos(groups: &[Group], id: &str) -> (usize, u16, u16) {
        let (g, t) = tile(groups, id).unwrap();
        (g, t.x, t.y)
    }
    #[test]
    fn move_resize_and_unpin() {
        let gs = vec![group("A"), group("B")];
        let gs = place(&gs, "first", 0).unwrap();
        let gs = place(&gs, "second", 0).unwrap();
        let gs = place(&gs, "third", 0).unwrap();
        assert_eq!(pos(&gs, "third"), (0, 4, 0));
        let larger = resize(&gs, "third", 4, 2).unwrap();
        assert!(valid(&larger));
        assert_eq!(pos(&larger, "first"), (0, 0, 0));
        assert_eq!(pos(&larger, "third"), (0, 2, 0));
        assert_eq!(pos(&larger, "second"), (0, 0, 2));
        let moved = place(&larger, "third", 1).unwrap();
        assert!(valid(&moved));
        assert_eq!(pos(&moved, "third"), (1, 0, 0));
        assert_eq!(tile(&moved, "third").unwrap().1.w, 4);
        assert!(tile(&remove(&moved, "third"), "third").is_none());
        assert!(resize(&gs, "first", 3, 1).is_none());
        assert!(resize(&gs, "unknown", 2, 2).is_none());
    }
    #[test]
    fn drop_between_groups_swaps_without_repacking() {
        let gs = vec![group("A"), group("B")];
        let gs = plan(&gs, "first", 0, 4, 2, false).unwrap();
        let gs = plan(&gs, "second", 1, 0, 0, false).unwrap();
        let swapped = plan(&gs, "first", 1, 1, 1, false).unwrap();
        assert_eq!(pos(&swapped, "first"), (1, 0, 0));
        assert_eq!(pos(&swapped, "second"), (0, 4, 2));
        assert!(valid(&swapped));
        assert_eq!(pos(&gs, "first"), (0, 4, 2));
        assert_eq!(pos(&gs, "second"), (1, 0, 0));
        assert!(plan(&gs, "new", 1, 0, 0, false).is_none());
        assert!(plan(&gs, "new", 1, 5, 0, true).is_none());
        assert!(plan(&gs, "new", 1, 1, 2049, true).is_none());
        assert!(plan(&gs, "new", 2, 0, 0, true).is_none());
    }
    #[test]
    fn elastic_drop_finds_nearest_cells_and_keeps_others_fixed() {
        let gs = vec![group("A")];
        let gs = place(&gs, "big", 0).unwrap();
        let gs = resize(&gs, "big", 4, 2).unwrap();
        let gs = place(&gs, "small", 0).unwrap();
        let gs = resize(&gs, "small", 1, 1).unwrap();
        let gs = plan(&gs, "far", 0, 0, 12, false).unwrap();
        assert!(plan(&gs, "incoming", 0, 3, 0, false).is_none());
        let packed = plan(&gs, "incoming", 0, 3, 0, true).unwrap();
        assert!(valid(&packed));
        assert_eq!(pos(&packed, "incoming"), (0, 3, 0));
        assert_eq!(pos(&packed, "big"), (0, 0, 2));
        assert_eq!(pos(&packed, "small"), (0, 5, 0));
        assert_eq!(pos(&packed, "far"), (0, 0, 12));
        let tail = plan(&packed, "last", 0, 2, LAST_ROW, true).unwrap();
        assert!(valid(&resize(&tail, "last", 4, 4).unwrap()));
    }
    #[test]
    fn grid() {
        let mut g = group("工具");
        let t = Tile {
            id: "abc".into(),
            x: 0,
            y: 0,
            w: 2,
            h: 2,
        };
        g.tiles.push(t.clone());
        g.tiles.push(Tile {
            id: "b".into(),
            x: 2,
            ..t
        });
        assert!(valid(&[g.clone()]));
        g.tiles[1].x = 1;
        assert!(!valid(&[g.clone()]));
        g.tiles[1].x = 5;
        assert!(!valid(&[g.clone()]));
        g.tiles[1].x = 4;
        g.tiles[1].y = 3;
        assert!(valid(&[g.clone()]));
        g.tiles[1].id = "abc".into();
        assert!(!valid(&[g]));
    }
    #[test]
    fn migrate() {
        let apps: Vec<_> = (0..47)
            .map(|n| App::new(n.to_string(), n.to_string(), None))
            .collect();
        let groups = initial(&apps, Some(apps.iter().map(|a| a.id.clone()).collect()));
        assert!(valid(&groups));
        assert_eq!(pinned(&groups).len(), 47);
    }

    #[test]
    fn translate_only_default_group_titles_without_changing_saved_names() {
        let json = r#"[{"name":"高效工作","tiles":[]},{"name":"项目 A","tiles":[]}]"#;
        let mut groups: Vec<Group> = serde_json::from_str(json).unwrap();
        crate::i18n::set_for_test(Language::En);
        assert_eq!(groups[0].display_name(), "Productivity");
        assert_eq!(groups[1].display_name(), "项目 A");
        groups[0].rename("Productivity".into());
        assert_eq!(serde_json::to_string(&groups).unwrap(), json);
        groups[1].rename("日常应用".into());
        groups.push(Group::named("系统工具".into()));
        let restored: Vec<Group> =
            serde_json::from_slice(&serde_json::to_vec(&groups).unwrap()).unwrap();
        for lang in Language::ALL {
            crate::i18n::set_for_test(lang);
            assert_eq!(restored[0].display_name(), msg::WORK.get());
            assert_eq!(restored[1].display_name(), "日常应用");
            assert_eq!(restored[2].display_name(), "系统工具");
        }
    }

    #[test]
    fn default_tiles_are_filled_on_non_chinese_windows() {
        let apps = [
            App::new(
                "Windows Clock".into(),
                "Microsoft.WindowsAlarms_8wekyb3d8bbwe!App".into(),
                None,
            ),
            App::new("Rechner".into(), "calc".into(), None),
            App::new("エクスプローラー".into(), "files".into(), None),
            App::new("작업 관리자".into(), "taskmgr".into(), None),
        ];
        let groups = initial(&apps, None);
        assert!(valid(&groups));
        assert!(apps[0].is_named("时钟"));
        assert_eq!(pos(&groups, &apps[0].id), (0, 0, 0));
        assert_eq!(pos(&groups, "calc"), (1, 2, 0));
        assert_eq!(pos(&groups, "files"), (1, 2, 2));
        assert_eq!(pos(&groups, "taskmgr"), (1, 4, 0));
    }
}
