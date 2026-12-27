use crate::catalog::Icon;
use pinyin::ToPinyin;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct App {
    pub name: String,
    pub id: String,
    pub icon: Option<Arc<Icon>>,
    pub added: u64,
    pub py: String,
    initials: String,
    short: String,
    aliases: &'static str,
}
pub fn norm(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}
impl App {
    pub fn new(name: String, id: String, icon: Option<Arc<Icon>>) -> Self {
        let mut py = String::new();
        let mut initials = String::new();
        let mut begin = true;
        for c in name.chars() {
            if let Some(p) = c.to_pinyin() {
                py.push_str(p.plain());
                initials.push(p.first_letter().chars().next().unwrap());
                begin = true;
            } else if c.is_alphanumeric() {
                py.extend(c.to_lowercase());
                if begin || c.is_uppercase() {
                    initials.extend(c.to_lowercase());
                }
                begin = false;
            } else {
                begin = true;
            }
        }
        let aliases = match name.as_str() {
            "文件资源管理器" => "explorer 文件夹 我的电脑 此电脑 文件管理器",
            "计算器" => "calc calculator",
            "记事本" => "notepad 文本",
            "设置" => "settings 控制台",
            "画图" => "paint mspaint",
            "截图工具" => "snip screenshot 截屏",
            "命令提示符" => "cmd command",
            "终端" => "terminal wt",
            "任务管理器" => "taskmgr",
            "控制面板" => "control",
            "Microsoft Edge" => "浏览器 liulanqi llq",
            "Microsoft Store" => "商店 应用商店",
            "照片" => "photos 图片",
            "时钟" => "闹钟 clock",
            "注册表编辑器" => "regedit",
            "远程桌面连接" => "mstsc rdp",
            _ => "",
        };
        Self {
            short: norm(&name),
            name,
            id,
            icon,
            added: 0,
            py,
            initials,
            aliases,
        }
    }
    fn rank(&self, q: &str) -> Option<u8> {
        let mut best = None;
        for (i, field) in [&self.short, &self.py, &self.initials]
            .into_iter()
            .enumerate()
        {
            let score = if field == q {
                0
            } else if field.starts_with(q) {
                3
            } else if field.contains(q) {
                8
            } else {
                continue;
            };
            best = Some(best.unwrap_or(u8::MAX).min(score + i as u8));
        }
        for alias in self.aliases.split_whitespace() {
            let score = if alias == q {
                2
            } else if alias.starts_with(q) {
                7
            } else {
                continue;
            };
            best = Some(best.unwrap_or(u8::MAX).min(score));
        }
        best
    }
}
pub fn find(apps: &[App], q: &str, pins: &[String]) -> Vec<usize> {
    let q = norm(q);
    if q.is_empty() {
        return vec![];
    }
    let mut hits: Vec<_> = apps
        .iter()
        .enumerate()
        .filter_map(|(i, a)| Some((a.rank(&q)?, !pins.contains(&a.id), a.short.len(), i)))
        .collect();
    hits.sort_unstable();
    hits.into_iter().map(|x| x.3).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    fn make(s: &str) -> App {
        App::new(s.into(), s.into(), None)
    }
    #[test]
    fn chinese() {
        let a = make("计算器");
        for q in ["计算", "jisuanqi", "jsq", "suan", "calc"] {
            assert!(a.rank(q).is_some(), "{q}");
        }
        assert!(make("记事本").rank("jsb").is_some());
        assert!(make("文件资源管理器").rank("wjzyglq").is_some());
    }
    #[test]
    fn ranking() {
        let apps = [
            make("ChatGPT"),
            make("Codex App"),
            make("Codex"),
            make("Microsoft Edge"),
        ];
        assert_eq!(find(&apps, "Co Dex", &[]), vec![2, 1]);
        assert_eq!(find(&apps, "me", &[]), vec![3]);
        assert_eq!(find(&apps, "llq", &[]), vec![3]);
        assert!(find(&apps, "???", &[]).is_empty());
    }
}
