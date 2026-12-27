//! Local visual preferences. Keep the v1 file compatible with older profiles.
use crate::data;
use serde::{Deserialize, Serialize};
use std::fs;
use windows::{
    core::{w, PCWSTR},
    Win32::System::Registry::*,
};

// Tenths of normal speed. Whole steps avoid round-off during repeated edits.
pub const SPEED_MIN: u8 = 5;
pub const SPEED_DEFAULT: u8 = 6;
pub const SPEED_UNIT: u8 = 10;
pub const SPEED_MAX: u8 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Effects {
    pub acrylic: bool,
    pub transparency: u8,
    pub blur: u8,
    pub light: bool,
    pub elastic: bool,
    pub genie: bool,
    pub genie_speed: u8,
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
            genie: on,
            genie_speed: SPEED_DEFAULT,
        }
    }
    fn parse(bytes: &[u8]) -> Option<Self> {
        let saved: serde_json::Value = serde_json::from_slice(bytes).ok()?;
        let legacy = saved.get("genie").is_none();
        let mut prefs: Self = serde_json::from_value(saved).ok()?;
        prefs.genie_speed = prefs.genie_speed.clamp(SPEED_MIN, SPEED_MAX);
        // Honor “Turn all off” on upgrades, while allowing Genie alone in new profiles.
        if legacy && !prefs.acrylic && !prefs.light && !prefs.elastic {
            prefs.genie = false;
        }
        Some(prefs)
    }
    pub fn any(self) -> bool {
        self.acrylic || self.light || self.elastic || self.genie
    }
    pub fn toggled(mut self, key: &str) -> Option<Self> {
        match key {
            "acrylic" => self.acrylic = !self.acrylic,
            "light" => self.light = !self.light,
            "elastic" => self.elastic = !self.elastic,
            "genie" => self.genie = !self.genie,
            "all" => {
                self = Self {
                    transparency: self.transparency,
                    blur: self.blur,
                    genie_speed: self.genie_speed,
                    ..Self::all(!self.any())
                };
            }
            _ => return None,
        }
        Some(self)
    }
}
pub fn load() -> Effects {
    let mut prefs: Effects = fs::read(data().join("effects-v1.json"))
        .ok()
        .and_then(|v| Effects::parse(&v))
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
        for key in ["light", "elastic", "acrylic", "genie"] {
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
        let p = Effects::parse(br#"{"acrylic":false,"release":false}"#).unwrap();
        assert!(!p.acrylic && p.light && p.elastic && p.genie);
        assert_eq!(p.transparency, 36);
        assert_eq!(p.blur, 40);
        assert!(p.toggled("release").is_none());
        assert!(serde_json::to_value(p).unwrap().get("release").is_none());
    }
    #[test]
    fn preserve_legacy_all_off_and_explicit_genie_only() {
        let off = Effects::parse(br#"{"acrylic":false,"light":false,"elastic":false}"#).unwrap();
        assert!(!off.any());
        let genie = off.toggled("genie").unwrap();
        assert!(genie.genie && genie.any());
        assert_eq!(
            Effects::parse(&serde_json::to_vec(&genie).unwrap()),
            Some(genie)
        );
        assert_eq!(genie.toggled("all"), Some(off));
    }
    #[test]
    fn genie_speed_defaults_to_six_tenths_and_preserves_saved_choices() {
        assert_eq!(Effects::default().genie_speed, 6);
        let old = Effects::parse(br#"{"genie":true,"blur":66}"#).unwrap();
        assert_eq!(old.genie_speed, 6);
        for (raw, expected) in [(0, SPEED_MIN), (10, 10), (13, 13), (255, SPEED_MAX)] {
            let bytes = serde_json::to_vec(&Effects {
                genie_speed: raw,
                ..old
            })
            .unwrap();
            let saved = Effects::parse(&bytes).unwrap();
            assert_eq!(saved.genie_speed, expected);
            assert_eq!(saved.blur, 66);
            for switch in ["all", "genie"] {
                assert_eq!(saved.toggled(switch).unwrap().genie_speed, expected);
            }
        }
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
