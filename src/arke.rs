//! Hand off explicit file searches to Arke. Never open its index or poll it.
use crate::i18n::messages as msg;
use serde::Deserialize;
use std::{
    ffi::OsString,
    fs::File,
    io::Read,
    os::windows::ffi::OsStringExt,
    path::{Path, PathBuf},
    process::Command,
};
use windows::{
    core::{w, PCWSTR},
    Win32::{
        Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives},
        System::{Registry::*, WindowsProgramming::DRIVE_FIXED},
    },
};

#[derive(Default, Debug, PartialEq)]
pub enum Access {
    #[default]
    Missing,
    Unreadable,
    Disabled,
    NoDrives,
    Ready(PathBuf),
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Settings {
    global_search: bool,
    search_skipped_drives: Vec<String>,
    search_excluded: Vec<String>,
}

// Use the installer registration even when Arke is installed on another drive.
// Never resolve an executable from the working directory or PATH.
fn install_location(hive: HKEY) -> Option<PathBuf> {
    let key = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{3593FF9D-559F-4CAF-98F5-21A310C846D4}_is1");
    let mut buf = [0u16; 1024];
    let mut bytes = size_of_val(&buf) as u32;
    unsafe {
        RegGetValueW(
            hive,
            key,
            w!("InstallLocation"),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut bytes),
        )
        .ok()
        .ok()?;
    }
    let end = buf.iter().position(|&c| c == 0)?;
    Some(PathBuf::from(OsString::from_wide(&buf[..end])).join("arke.exe"))
}

fn executable() -> Option<PathBuf> {
    let installs = [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE]
        .into_iter()
        .filter_map(install_location);
    let defaults = [
        ("LOCALAPPDATA", r"Programs\Arke\arke.exe"),
        ("ProgramFiles", r"Arke\arke.exe"),
    ]
    .into_iter()
    .filter_map(|(key, path)| Some(PathBuf::from(std::env::var_os(key)?).join(path)));
    installs
        .chain(defaults)
        .find(|p| p.is_absolute() && p.is_file())
}

fn settings_path(exe: &Path) -> Option<PathBuf> {
    let dir = exe.parent()?;
    if dir.join("portable").is_file()
        || dir.join("portable.txt").is_file()
        || dir.join("data").is_dir()
    {
        return Some(dir.join("data/settings.json"));
    }
    let roaming = PathBuf::from(std::env::var_os("APPDATA")?);
    roaming
        .is_absolute()
        .then(|| roaming.join("Arke/settings.json"))
}

fn fixed_drives() -> impl Iterator<Item = u8> {
    let mask = unsafe { GetLogicalDrives() };
    (b'A'..=b'Z').filter(move |&letter| {
        let root = [letter as u16, b':' as u16, b'\\' as u16, 0];
        mask & (1 << (letter - b'A')) != 0
            && unsafe { GetDriveTypeW(PCWSTR(root.as_ptr())) == DRIVE_FIXED }
    })
}

fn excluded_root(path: &str, drive: u8) -> bool {
    let path = path.strip_prefix(r"\\?\").unwrap_or(path);
    matches!(path.trim_end_matches(['\\', '/']).as_bytes(), [letter, b':'] if letter.to_ascii_uppercase() == drive)
}

impl Access {
    fn from_settings(exe: PathBuf, json: &[u8], drives: impl Iterator<Item = u8>) -> Self {
        let Ok(s) = serde_json::from_slice::<Settings>(json) else {
            return Self::Unreadable;
        };
        if !s.global_search {
            return Self::Disabled;
        }
        for drive in drives {
            if !s
                .search_skipped_drives
                .iter()
                .chain(&s.search_excluded)
                .any(|p| excluded_root(p, drive))
            {
                return Self::Ready(exe);
            }
        }
        Self::NoDrives
    }

    pub fn detect() -> Self {
        let Some(exe) = executable() else {
            return Self::Missing;
        };
        let Some(path) = settings_path(&exe) else {
            return Self::Unreadable;
        };
        let file = match File::open(path) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Self::Disabled,
            Err(_) => return Self::Unreadable,
        };
        let mut json = Vec::new();
        const LIMIT: u64 = 1024 * 1024;
        if file.take(LIMIT + 1).read_to_end(&mut json).is_err() || json.len() > LIMIT as usize {
            return Self::Unreadable;
        }
        Self::from_settings(exe, &json, fixed_drives())
    }

    pub fn hint(&self) -> Option<&'static str> {
        match self {
            Self::Disabled => Some(msg::ARKE_GLOBAL.get()),
            Self::NoDrives => Some(msg::ARKE_DRIVES.get()),
            Self::Unreadable => Some(msg::ARKE_READ.get()),
            Self::Missing | Self::Ready(_) => None,
        }
    }

    // Recheck the same opt-in at dispatch time, even for the keyboard shortcut.
    pub fn open(&mut self, query: &str) -> Result<(), &'static str> {
        *self = Self::detect();
        let Self::Ready(exe) = self else {
            return Err(self.hint().unwrap_or(msg::ARKE_MISSING.get()));
        };
        let mut cmd = search_command(exe, query).ok_or(msg::ARKE_EMPTY.get())?;
        cmd.spawn().map(|_| ()).map_err(|_| msg::ARKE_OPEN.get())
    }
}

fn search_command(exe: &Path, query: &str) -> Option<Command> {
    let query = query.trim();
    if query.is_empty() || query.contains('\0') {
        return None;
    }
    let mut cmd = Command::new(exe);
    cmd.arg("--search").arg(query);
    Some(cmd)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn access(config: &str, fixed: &[u8]) -> Access {
        Access::from_settings("arke.exe".into(), config.as_bytes(), fixed.iter().copied())
    }

    #[test]
    fn global_search_requires_explicit_opt_in() {
        assert_eq!(access("{}", b"C"), Access::Disabled);
        assert_eq!(
            access(r#"{"global_search":false}"#, b"CD"),
            Access::Disabled
        );
        assert_eq!(
            access(r#"{"global_search":"true"}"#, b"C"),
            Access::Unreadable
        );
        assert_eq!(
            access(r#"{"global_search":true,"#, b"C"),
            Access::Unreadable
        );
        assert_eq!(access(r#"{"global_search":true}"#, b""), Access::NoDrives);
    }

    #[test]
    fn at_least_one_local_disk_must_participate() {
        let json = r#"{"version":4,"global_search":true,"search_skipped_drives":["c:\\","D:/"],"search_excluded":["E:\\tmp","F:"]}"#;
        assert_eq!(access(json, b"CDF"), Access::NoDrives);
        assert_eq!(access(json, b"CDE"), Access::Ready("arke.exe".into()));
        assert_eq!(
            access(r#"{"global_search":true}"#, b"C"),
            Access::Ready("arke.exe".into())
        );
    }

    #[test]
    fn file_search_passes_one_literal_query() {
        let exe = Path::new(r"D:\Program Files\Arke\arke.exe");
        for q in [
            r#"报告 "12 月" & 进度 100%.pdf"#,
            r"C:\工作 资料\",
            "--quit",
            "*.rs",
        ] {
            let cmd = search_command(exe, &format!("  {q} ")).unwrap();
            assert_eq!(cmd.get_program(), exe.as_os_str());
            assert!(cmd.get_args().eq(["--search", q]));
        }
        assert!(search_command(exe, "   ").is_none());
        assert!(search_command(exe, "abc\0def").is_none());
    }
}
