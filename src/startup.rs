//! Current-user logon only. The Run value is the source of truth, so a
//! settings file cannot silently undo a change made by the user in Windows.
use std::{env, os::windows::ffi::OsStrExt, path::Path};
use windows::{
    core::{w, PCWSTR},
    Win32::{
        Foundation::{ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND, ERROR_SUCCESS},
        System::Registry::*,
    },
};

const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const APPROVED: PCWSTR =
    w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");
const NAME: PCWSTR = w!("LumaStart");
const LIMIT: usize = 260;
const READ_ERROR: &str = "无法读取 Windows 启动项";
const CONFLICT: &str = "同名启动项属于其他程序或另一份 Luma，未修改";
const BLOCKED: &str = "请在任务管理器的“启动应用”中启用 Luma";

fn command(exe: &Path) -> Result<Vec<u16>, &'static str> {
    if !exe.is_absolute() {
        return Err("无法确定 Luma 的安装位置");
    }
    let mut cmd = vec![b'"' as u16];
    cmd.extend(exe.as_os_str().encode_wide());
    cmd.extend("\" --autostart".encode_utf16());
    if cmd.len() > LIMIT {
        return Err("安装路径过长，请将 Luma 移至较短的路径");
    }
    cmd.push(0);
    Ok(cmd)
}

fn read(key: PCWSTR, kind: REG_VALUE_TYPE) -> Result<Option<Vec<u16>>, &'static str> {
    let mut buf = [0u16; LIMIT + 1];
    let mut bytes = size_of_val(&buf) as u32;
    let mut actual = REG_VALUE_TYPE::default();
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key,
            NAME,
            RRF_RT_ANY | RRF_NOEXPAND,
            Some(&mut actual),
            Some(buf.as_mut_ptr().cast()),
            Some(&mut bytes),
        )
    };
    match status {
        ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => Ok(None),
        ERROR_SUCCESS if actual == kind && bytes % 2 == 0 => {
            Ok(Some(buf[..bytes as usize / 2].to_vec()))
        }
        _ => Err(READ_ERROR),
    }
}

fn owned(stored: Option<&[u16]>, cmd: &[u16]) -> Result<bool, &'static str> {
    match stored {
        None => Ok(false),
        Some(value) if value == cmd => Ok(true),
        Some(_) => Err(CONFLICT),
    }
}

// Explorer owns this binary value. Only recognize known status words and
// never clear its disabled flag or register a second name to get around it.
fn allowed(state: Option<&[u16]>) -> Result<bool, &'static str> {
    match state {
        None | Some([2 | 6, 0, ..]) => Ok(true),
        Some([3 | 7, 0, ..]) => Ok(false),
        _ => Err("请在任务管理器中检查 Luma 的启动状态"),
    }
}

fn current_command() -> Result<Vec<u16>, &'static str> {
    command(&env::current_exe().map_err(|_| "无法确定 Luma 的安装位置")?)
}

pub fn enabled() -> Result<bool, &'static str> {
    let Some(value) = read(RUN, REG_SZ)? else {
        return Ok(false);
    };
    owned(Some(&value), &current_command()?)?;
    allowed(read(APPROVED, REG_BINARY)?.as_deref())
}

pub fn set(enabled: bool) -> Result<(), &'static str> {
    let cmd = current_command()?;
    if enabled && !allowed(read(APPROVED, REG_BINARY)?.as_deref())? {
        return Err(BLOCKED);
    }
    if owned(read(RUN, REG_SZ)?.as_deref(), &cmd)? == enabled {
        return Ok(());
    }
    let status = unsafe {
        if enabled {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN,
                NAME,
                REG_SZ.0,
                Some(cmd.as_ptr().cast()),
                size_of_val(cmd.as_slice()) as u32,
            )
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME)
        }
    };
    status.ok().map_err(|_| "无法更新 Windows 启动项")?;
    if owned(read(RUN, REG_SZ)?.as_deref(), &cmd)? != enabled {
        return Err("Windows 启动项未保存，请重试");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoted_unicode_command_with_one_switch_and_terminator() {
        let cmd = command(Path::new(r"D:\我的 应用\luma-start.exe")).unwrap();
        assert_eq!(
            String::from_utf16(&cmd).unwrap(),
            "\"D:\\我的 应用\\luma-start.exe\" --autostart\0"
        );
        assert!(command(Path::new("luma-start.exe")).is_err());
        assert!(command(Path::new(&format!(
            "D:\\{}\\luma-start.exe",
            "x".repeat(260)
        )))
        .is_err());
    }

    #[test]
    fn only_manage_this_exact_copy() {
        let own = command(Path::new(r"D:\Luma\luma-start.exe")).unwrap();
        let other = command(Path::new(r"C:\Luma\luma-start.exe")).unwrap();
        assert_eq!(owned(None, &own), Ok(false));
        assert_eq!(owned(Some(&own), &own), Ok(true));
        assert_eq!(owned(Some(&other), &own), Err(CONFLICT));
        assert_eq!(owned(Some(&[]), &own), Err(CONFLICT));
    }

    #[test]
    fn respect_task_manager_disablement_and_unknown_values() {
        assert_eq!(allowed(None), Ok(true));
        for tag in [2, 6] {
            assert_eq!(allowed(Some(&[tag, 0, 0, 0, 0, 0])), Ok(true));
            assert_eq!(allowed(Some(&[tag + 1, 0, 9, 4, 0, 8])), Ok(false));
        }
        assert!(allowed(Some(&[3])).is_err());
        assert!(allowed(Some(&[14, 0])).is_err());
    }
}
