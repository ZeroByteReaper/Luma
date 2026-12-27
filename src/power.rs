use crate::i18n::messages as msg;
use std::{
    ffi::OsString,
    io,
    os::windows::{ffi::OsStringExt, process::CommandExt},
    path::PathBuf,
    process::Command,
};
use windows::Win32::System::{
    Power::IsPwrHibernateAllowed, Shutdown::LockWorkStation, SystemInformation::GetSystemDirectoryW,
};

#[derive(Debug, PartialEq)]
enum Action {
    Lock,
    Shutdown(&'static [&'static str]),
}

pub fn can_hibernate() -> bool {
    unsafe { IsPwrHibernateAllowed() }
}

// Whitelist commands. Never treat an IPC string as a command or a switch.
fn action(key: &str, available: bool, preview: bool) -> io::Result<Action> {
    if preview {
        return Err(io::Error::other(msg::POWER_PREVIEW.get()));
    }
    match key {
        "lock" => Ok(Action::Lock),
        "hibernate" if available => Ok(Action::Shutdown(&["/h"])),
        "hibernate" => Err(io::Error::other(msg::HIBERNATE_UNAVAILABLE.get())),
        "off" => Ok(Action::Shutdown(&["/s", "/t", "0"])),
        "restart" => Ok(Action::Shutdown(&["/r", "/t", "0"])),
        _ => Err(io::ErrorKind::InvalidInput.into()),
    }
}

fn shutdown_program() -> io::Result<PathBuf> {
    let mut buf = [0u16; 1024];
    let len = unsafe { GetSystemDirectoryW(Some(&mut buf)) } as usize;
    if len == 0 || len >= buf.len() {
        return Err(io::Error::other(msg::SYSTEM_DIR.get()));
    }
    Ok(PathBuf::from(OsString::from_wide(&buf[..len])).join("shutdown.exe"))
}

pub fn request(key: &str) -> io::Result<()> {
    let preview = std::env::args().any(|s| {
        matches!(
            s.as_str(),
            "--preview" | "--diagnose" | "--snapshot" | "--preview-power"
        )
    });
    match action(key, can_hibernate(), preview)? {
        Action::Lock => unsafe { LockWorkStation() }.map_err(|e| io::Error::other(e.to_string())),
        Action::Shutdown(args) => {
            let result = Command::new(shutdown_program()?)
                .args(args)
                .creation_flags(0x08000000)
                .output()?;
            if result.status.success() {
                Ok(())
            } else {
                Err(io::Error::other(format!(
                    "{} ({})",
                    msg::DENIED.get(),
                    result.status.code().unwrap_or(-1)
                )))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plans_do_not_force_close_or_confuse_sleep_and_hibernate() {
        assert_eq!(action("lock", false, false).unwrap(), Action::Lock);
        assert_eq!(
            action("hibernate", true, false).unwrap(),
            Action::Shutdown(&["/h"])
        );
        assert!(action("hibernate", false, false).is_err());
        assert_eq!(
            action("off", true, false).unwrap(),
            Action::Shutdown(&["/s", "/t", "0"])
        );
        assert_eq!(
            action("restart", true, false).unwrap(),
            Action::Shutdown(&["/r", "/t", "0"])
        );
        assert!(shutdown_program().unwrap().is_file());
    }
    #[test]
    fn preview_never_executes_actions() {
        for key in ["off", "restart", "lock", "hibernate"] {
            assert!(action(key, true, true).is_err())
        }
        for key in ["", "exit", "sleep", "shutdown", "/f"] {
            assert!(action(key, true, false).is_err())
        }
    }
}
