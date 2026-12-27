//! Local visual preferences. Keep the v1 file compatible with older profiles.
use crate::data;
use serde::{Deserialize, Serialize};
use std::fs;
use windows::{
    core::{w, PCWSTR},
    Win32::System::Registry::*,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Effects {
    pub acrylic: bool,
    pub transparency: u8,
    pub blur: u8,
    pub light: bool,
    pub elastic: bool,
}
impl Default for Effects {
    fn default() -> Self {
        Self::all(true)
    }
}
impl Effects {
    const fn all(on: bool) -> Self {
        Self {
            acrylic: on,
            transparency: 36,
            blur: 40,
            light: on,
            elastic: on,
        }
    }
    pub fn toggled(mut self, key: &str) -> Option<Self> {
        match key {
            "acrylic" => self.acrylic = !self.acrylic,
            "light" => self.light = !self.light,
            "elastic" => self.elastic = !self.elastic,
            "all" => {
                let on = !(self.acrylic || self.light || self.elastic);
                self.acrylic = on;
                self.light = on;
                self.elastic = on;
            }
            _ => return None,
        }
        Some(self)
    }
}
pub fn load() -> Effects {
    let mut prefs: Effects = fs::read(data().join("effects-v1.json"))
        .ok()
        .and_then(|v| serde_json::from_slice(&v).ok())
        .unwrap_or_default();
    prefs.transparency = prefs.transparency.min(100);
    prefs.blur = prefs.blur.min(100);
    prefs
}
pub fn theme() -> (bool, bool) {
    unsafe {
        (
            personal(w!("AppsUseLightTheme")) == Some(false),
            personal(w!("EnableTransparency")) != Some(false),
        )
    }
}
unsafe fn personal(name: PCWSTR) -> Option<bool> {
    let mut value = 0u32;
    let mut size = size_of::<u32>() as u32;
    RegGetValueW(
        HKEY_CURRENT_USER,
        w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
        name,
        RRF_RT_REG_DWORD,
        None,
        Some((&mut value as *mut u32).cast()),
        Some(&mut size),
    )
    .ok()
    .ok()?;
    Some(value != 0)
}

pub fn save(next: Effects) -> std::io::Result<()> {
    let path = data().join("effects-v1.json");
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, serde_json::to_vec(&next)?)?;
    fs::rename(tmp, path)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn individual_and_all_switches() {
        let on = Effects::default();
        for key in ["light", "elastic", "acrylic"] {
            let one_off = on.toggled(key).unwrap();
            assert_ne!(on, one_off);
            assert_eq!(one_off.toggled(key), Some(on));
            assert_eq!(one_off.toggled("all"), Some(Effects::all(false)));
        }
        assert_eq!(Effects::all(false).toggled("all"), Some(on));
        assert!(on.toggled("other").is_none());
    }
    #[test]
    fn read_settings_and_fill_missing_fields() {
        let p: Effects = serde_json::from_str(r#"{"acrylic":false,"release":false}"#).unwrap();
        assert!(!p.acrylic && p.light && p.elastic);
        assert_eq!(p.transparency, 36);
        assert_eq!(p.blur, 40);
        assert!(p.toggled("release").is_none());
        assert!(serde_json::to_value(p).unwrap().get("release").is_none());
    }
    #[test]
    fn switches_keep_both_glass_adjustments() {
        let p = Effects {
            transparency: 81,
            blur: 63,
            ..Effects::default()
        };
        for key in ["acrylic", "all"] {
            let off = p.toggled(key).unwrap();
            assert!(!off.acrylic);
            assert_eq!((off.transparency, off.blur), (81, 63));
            assert_eq!(off.toggled(key).unwrap(), p);
        }
        assert_eq!(
            p,
            serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap()
        );
    }
}
