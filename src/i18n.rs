//! Language is resolved on the UI thread, outside the menu's paint and open paths.
//! Translation rows are checked at compile time. Their order follows Language::ALL.
use serde::{Deserialize, Serialize};
use std::{cell::Cell, fs, io, path::Path};
use windows::Win32::Globalization::{GetUserDefaultUILanguage, LCIDToLocaleName};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Language {
    ZhCn,
    ZhTw,
    En,
    Ja,
    De,
    Es,
    PtBr,
    Ru,
    Fr,
    Ko,
}

impl Language {
    pub const ALL: [Self; 10] = [
        Self::ZhCn,
        Self::ZhTw,
        Self::En,
        Self::Ja,
        Self::De,
        Self::Es,
        Self::PtBr,
        Self::Ru,
        Self::Fr,
        Self::Ko,
    ];

    pub fn name(self) -> &'static str {
        [
            "简体中文",
            "繁體中文",
            "English",
            "日本語",
            "Deutsch",
            "Español",
            "Português (Brasil)",
            "Русский",
            "Français",
            "한국어",
        ][self as usize]
    }

    pub fn tag(self) -> &'static str {
        [
            "zh-CN", "zh-TW", "en-US", "ja-JP", "de-DE", "es-ES", "pt-BR", "ru-RU", "fr-FR",
            "ko-KR",
        ][self as usize]
    }

    fn from_tag(tag: &str) -> Option<Self> {
        let lower = tag.trim().to_ascii_lowercase();
        let mut parts = lower.split(['-', '_']);
        Some(match parts.next()? {
            "zh" => {
                let mut traditional = false;
                for part in parts {
                    match part {
                        "hans" => return Some(Self::ZhCn),
                        "hant" => return Some(Self::ZhTw),
                        "tw" | "hk" | "mo" => traditional = true,
                        _ => {}
                    }
                }
                if traditional {
                    Self::ZhTw
                } else {
                    Self::ZhCn
                }
            }
            "en" => Self::En,
            "ja" => Self::Ja,
            "de" => Self::De,
            "es" => Self::Es,
            "pt" => Self::PtBr,
            "ru" => Self::Ru,
            "fr" => Self::Fr,
            "ko" => Self::Ko,
            _ => return None,
        })
    }
}

// Use the signed-in user's Windows display language, independent of the
// keyboard layout and regional date/number settings.
fn system() -> Language {
    let mut buf = [0u16; 85];
    // LANGID in the low word with SORT_DEFAULT. The slice includes space for NUL.
    let len = unsafe { LCIDToLocaleName(GetUserDefaultUILanguage() as u32, Some(&mut buf), 0) };
    if len <= 1 {
        return Language::En;
    }
    let tag = String::from_utf16_lossy(&buf[..len as usize - 1]);
    Language::from_tag(&tag).unwrap_or(Language::En)
}

#[derive(Serialize, Deserialize)]
struct Settings {
    language: String,
}

const FILE: &str = "language-v1.json";

fn load(dir: &Path) -> Option<Language> {
    let raw = fs::read(dir.join(FILE)).ok()?;
    let settings: Settings = serde_json::from_slice(&raw).ok()?;
    Language::from_tag(&settings.language)
}

fn save(dir: &Path, choice: Option<Language>) -> io::Result<()> {
    let settings = Settings {
        language: choice.map_or("system", Language::tag).into(),
    };
    let path = dir.join(FILE);
    let temp = path.with_extension("tmp");
    fs::write(&temp, serde_json::to_vec(&settings)?)?;
    fs::rename(temp, path)
}

thread_local! {
    static PREFERENCE: Cell<Option<Language>> = const { Cell::new(None) };
    static CURRENT: Cell<Language> = const { Cell::new(Language::ZhCn) };
}

pub fn current() -> Language {
    CURRENT.get()
}

pub fn preference() -> Option<Language> {
    PREFERENCE.get()
}

pub fn init(dir: &Path) {
    apply(load(dir));
}

fn apply(choice: Option<Language>) -> bool {
    let effective = choice.unwrap_or_else(system);
    PREFERENCE.set(choice);
    CURRENT.replace(effective) != effective
}

pub fn refresh_system() -> bool {
    preference().is_none() && apply(None)
}

pub fn select(dir: &Path, choice: Option<Language>, preview: bool) -> io::Result<bool> {
    if !preview {
        save(dir, choice)?;
    }
    Ok(apply(choice))
}

#[cfg(test)]
pub fn set_for_test(language: Language) {
    apply(Some(language));
}

#[derive(Clone, Copy, Debug)]
pub struct Text(&'static [&'static str; Language::ALL.len()]);

impl Text {
    pub fn get(self) -> &'static str {
        self.in_language(current())
    }

    pub fn in_language(self, language: Language) -> &'static str {
        self.0[language as usize]
    }

    pub fn matches(self, name: &str) -> bool {
        self.0.contains(&name)
    }
}

macro_rules! translations {
    ($($key:ident => $translations:expr),+ $(,)?) => {
        $(pub const $key: super::Text = super::Text(&$translations);)+

        #[cfg(test)]
        #[test]
        fn all_languages_have_text() {
            for language in super::Language::ALL {
                $(
                    assert!(!$key.in_language(language).trim().is_empty(),
                        "{} is empty for {language:?}", stringify!($key));
                )+
            }
        }
    };
}

pub mod apps;
pub mod menus;
pub mod messages;
pub mod surface;
pub mod tour;
pub mod update_status;
pub mod updates;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regional_variants_and_chinese_scripts() {
        for (tag, expected) in [
            ("zh-Hant", Language::ZhTw),
            ("zh-HK", Language::ZhTw),
            ("zh-MO", Language::ZhTw),
            ("zh_Hans_TW", Language::ZhCn),
            ("zh-Hant-CN", Language::ZhTw),
            ("zh-SG", Language::ZhCn),
            ("en-GB", Language::En),
            ("pt-PT", Language::PtBr),
            ("es-MX", Language::Es),
            ("fr-CA", Language::Fr),
        ] {
            assert_eq!(Language::from_tag(tag), Some(expected));
        }
        for tag in ["", "system", "it-IT", "english"] {
            assert_eq!(Language::from_tag(tag), None);
        }
        for (i, lang) in Language::ALL.into_iter().enumerate() {
            assert_eq!(lang as usize, i);
            assert_eq!(Language::from_tag(lang.tag()), Some(lang));
        }
    }

    #[test]
    fn language_is_immediate_persistent_and_independent_of_launch() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("luma-lang-{}", std::process::id()));
        fs::create_dir_all(&dir)?;
        init(&dir);
        assert_eq!(preference(), None);
        assert_eq!(current(), system());
        for lang in Language::ALL {
            select(&dir, Some(lang), false)?;
            assert_eq!(current(), lang);
            assert!(!refresh_system());
            select(&dir, None, true)?;
            assert_eq!(current(), system());
            init(&dir);
            assert_eq!(preference(), Some(lang));
            assert_eq!(current(), lang);
        }
        assert!(select(&dir.join("missing"), Some(Language::En), false).is_err());
        assert_eq!(current(), Language::Ko);
        select(&dir, None, false)?;
        init(&dir);
        assert_eq!(preference(), None);
        assert_eq!(current(), system());
        fs::write(dir.join(FILE), b"{")?;
        assert_eq!(load(&dir), None);
        fs::remove_file(dir.join(FILE))?;
        fs::remove_dir(dir)
    }
}
