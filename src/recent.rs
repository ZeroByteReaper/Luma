//! "Recently added" refers to entries in the Start menu, not launch history.
//! Use shortcut creation dates to seed a new profile. For entries without a
//! shortcut (including Store apps), only mark new IDs seen after the baseline.
use crate::{
    catalog::take_shell_string,
    data,
    i18n::{self, surface as t, Language},
    search::App,
};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs,
    os::windows::fs::MetadataExt,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};
use windows::core::{w, HSTRING};
use windows::Win32::{
    Foundation::{FILETIME, SYSTEMTIME},
    Globalization::GetDateFormatEx,
    System::{
        SystemInformation::GetLocalTime,
        Time::{FileTimeToSystemTime, SystemTimeToFileTime, SystemTimeToTzSpecificLocalTimeEx},
    },
    UI::Shell::*,
};

const MONTH: u64 = 30 * 24 * 60 * 60 * 1000;
const LIMIT: usize = 10;
type Dates = BTreeMap<String, u64>;

fn stamp(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

fn local_time(ms: u64) -> Option<SYSTEMTIME> {
    // FILETIME uses 100 ns intervals counted from Jan 1, 1601.
    let ticks = ms.checked_add(11_644_473_600_000)?.checked_mul(10_000)?;
    let ft = FILETIME {
        dwLowDateTime: ticks as u32,
        dwHighDateTime: (ticks >> 32) as u32,
    };
    let mut utc = SYSTEMTIME::default();
    let mut local = SYSTEMTIME::default();
    unsafe {
        FileTimeToSystemTime(&ft, &mut utc).ok()?;
        SystemTimeToTzSpecificLocalTimeEx(None, &utc, &mut local).ok()?;
    }
    Some(local)
}

// Compare calendar days in local wall time, including daylight-saving changes.
fn local_day(time: &SYSTEMTIME) -> Option<u64> {
    let mut ft = FILETIME::default();
    unsafe { SystemTimeToFileTime(time, &mut ft) }.ok()?;
    let ticks = u64::from(ft.dwHighDateTime) << 32 | u64::from(ft.dwLowDateTime);
    Some(ticks / 864_000_000_000)
}

// Use Windows' native weekday and month names in the selected UI language.
// The clock has room for a weekday, the recent-app column only for the date.
pub fn month_day(date: &SYSTEMTIME, weekday: bool) -> String {
    let language = i18n::current();
    let (short, long) = match language {
        Language::ZhCn | Language::ZhTw => (w!("M'月'd'日'"), w!("M'月'd'日'  dddd")),
        Language::Ja => (w!("M'月'd'日'"), w!("M'月'd'日'（ddd）")),
        Language::Ko => (w!("M'월' d'일'"), w!("M'월' d'일' (ddd)")),
        Language::En => (w!("MMM d"), w!("ddd, MMM d")),
        Language::De => (w!("d. MMM"), w!("ddd, d. MMM")),
        Language::Es | Language::Fr => (w!("d MMM"), w!("ddd d MMM")),
        Language::PtBr => (w!("d MMM"), w!("ddd, d 'de' MMM")),
        Language::Ru => (w!("d MMM"), w!("ddd, d MMM")),
    };
    let mut buffer = [0u16; 64];
    // All inputs remain alive during the synchronous call. The result length
    // includes the terminating NUL, or zero on failure.
    let len = unsafe {
        GetDateFormatEx(
            &HSTRING::from(language.tag()),
            Default::default(),
            Some(date),
            if weekday { long } else { short },
            Some(&mut buffer),
            None,
        )
    };
    if len > 1 {
        String::from_utf16_lossy(&buffer[..len as usize - 1])
    } else {
        format!("{:02}-{:02}", date.wMonth, date.wDay)
    }
}

fn calendar_label(added: &SYSTEMTIME, now: &SYSTEMTIME) -> String {
    let days = local_day(now)
        .zip(local_day(added))
        .and_then(|(n, a)| n.checked_sub(a));
    match days {
        Some(0) => t::TODAY.get().into(),
        Some(1) => t::YESTERDAY.get().into(),
        _ => month_day(added, false),
    }
}
pub fn date_label(ms: u64) -> String {
    let Some(added) = local_time(ms) else {
        return String::new();
    };
    calendar_label(&added, &unsafe { GetLocalTime() })
}

fn links(dir: &Path, dates: &mut HashMap<String, u64>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for item in entries.flatten() {
        let path = item.path();
        let Ok(meta) = item.metadata() else { continue };
        // Ignore directory junctions and links outside the Start menu trees.
        if meta.file_attributes() & 0x400 != 0 {
            continue;
        }
        if meta.is_dir() {
            let folder = item.file_name().to_string_lossy().to_lowercase();
            if !matches!(
                folder.as_str(),
                "startup"
                    | "windows powershell"
                    | "system tools"
                    | "accessibility"
                    | "administrative tools"
                    | "windows tools"
            ) {
                links(&path, dates)
            }
            continue;
        }
        let Some(ext) = path.extension().and_then(|x| x.to_str()) else {
            continue;
        };
        if !["lnk", "url", "appref-ms"]
            .iter()
            .any(|e| e.eq_ignore_ascii_case(ext))
        {
            continue;
        }
        let (Some(name), Ok(created)) = (path.file_stem(), meta.created()) else {
            continue;
        };
        let when = stamp(created);
        dates
            .entry(name.to_string_lossy().to_lowercase())
            .and_modify(|t| *t = (*t).min(when))
            .or_insert(when);
    }
}

fn reconcile(
    apps: &mut [App],
    prev: Option<&Dates>,
    shortcuts: &HashMap<String, u64>,
    now: u64,
) -> Dates {
    let mut next = Dates::new();
    for a in apps {
        let known = prev.and_then(|p| p.get(&a.id)).copied();
        let created = shortcuts
            .get(&a.name.to_lowercase())
            .copied()
            .filter(|&t| t <= now);
        // Preserve a recorded date even if an updater replaces the .lnk.
        a.added = known
            .or(created)
            .unwrap_or(if prev.is_some() { now } else { 0 });
        next.insert(a.id.clone(), a.added);
    }
    next
}
pub fn program_dirs() -> impl Iterator<Item = String> {
    [FOLDERID_Programs, FOLDERID_CommonPrograms]
        .into_iter()
        .filter_map(|id| {
            let path = unsafe { SHGetKnownFolderPath(&id, KF_FLAG_DEFAULT, None) }.ok()?;
            Some(unsafe { take_shell_string(path) })
        })
}
pub fn update(apps: &mut [App]) {
    if apps.is_empty() {
        return;
    }
    let mut dates = HashMap::new();
    for root in program_dirs() {
        links(Path::new(&root), &mut dates);
    }
    let path = data().join("added-v1.json");
    let old = fs::read(&path)
        .ok()
        .and_then(|b| serde_json::from_slice::<Dates>(&b).ok());
    let next = reconcile(apps, old.as_ref(), &dates, stamp(SystemTime::now()));
    // A preview on a fresh account must not create an upgrade marker that
    // would later opt that account into replacing the Windows Start menu.
    if old.is_none()
        && std::env::args().any(|a| {
            matches!(
                a.as_str(),
                "--preview" | "--snapshot" | "--preview-power" | "--diagnose"
            )
        })
    {
        return;
    }
    if old.as_ref() != Some(&next) {
        let tmp = path.with_extension("tmp");
        if let Ok(bytes) = serde_json::to_vec(&next) {
            if fs::write(&tmp, bytes).is_ok() {
                let _ = fs::rename(tmp, path);
            }
        }
    }
}
pub fn indices(apps: &[App]) -> Vec<usize> {
    ranked(apps, stamp(SystemTime::now()))
}
fn ranked(apps: &[App], now: u64) -> Vec<usize> {
    let mut out: Vec<_> = apps
        .iter()
        .enumerate()
        .filter_map(|(i, a)| (a.added > 0 && a.added <= now && now - a.added < MONTH).then_some(i))
        .collect();
    out.sort_by_key(|&i| std::cmp::Reverse(apps[i].added));
    let mut names = HashSet::new();
    out.retain(|&i| names.insert(apps[i].name.to_lowercase()));
    out.truncate(LIMIT);
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    fn app(s: &str) -> App {
        App::new(s.into(), s.into(), None)
    }
    #[test]
    fn clock_and_recent_dates_follow_the_selected_language() {
        let date = SYSTEMTIME {
            wYear: 2024,
            wMonth: 2,
            wDay: 29,
            wDayOfWeek: 4,
            ..Default::default()
        };
        for language in Language::ALL {
            i18n::set_for_test(language);
            assert_eq!(calendar_label(&date, &date), t::TODAY.in_language(language));
            let short = month_day(&date, false);
            let long = month_day(&date, true);
            assert!(short.contains("29"), "{language:?}: {short}");
            assert!(long.len() > short.len(), "{language:?}: {long}");
            assert!(!long.contains('\0'));
        }
    }
    #[test]
    fn dates_across_midnight_and_leap_day() {
        let date = |year, month, day, hour| SYSTEMTIME {
            wYear: year,
            wMonth: month,
            wDay: day,
            wHour: hour,
            ..Default::default()
        };
        let now = date(2024, 3, 1, 0);
        assert_eq!(calendar_label(&now, &now), "今天");
        assert_eq!(calendar_label(&date(2024, 2, 29, 23), &now), "昨天");
        assert_eq!(calendar_label(&date(2024, 2, 28, 23), &now), "2月28日");
        assert_eq!(
            calendar_label(&date(2025, 12, 31, 22), &date(2026, 1, 1, 1)),
            "昨天"
        );
        assert!(date_label(u64::MAX).is_empty());
    }
    #[test]
    fn first_scan_does_not_label_everything_new() {
        let mut apps = [app("Store app"), app("Editor"), app("Music")];
        let times = HashMap::from([("editor".into(), 300), ("music".into(), 600)]);
        let baseline = reconcile(&mut apps, None, &times, 700);
        assert_eq!(ranked(&apps, 700), vec![2, 1]);
        let mut later = [app("Editor"), app("Store app"), app("New app")];
        let changed = HashMap::from([("editor".into(), 800)]);
        let saved = reconcile(&mut later, Some(&baseline), &changed, 900);
        assert_eq!(ranked(&later, 900), vec![2, 0]);
        assert_eq!(later[0].added, 300);
        assert!(!saved.contains_key("Music"));
    }
    #[test]
    fn expired_future_and_duplicate_entries_are_excluded() {
        let mut apps = [app("old"), app("new"), app("NEW"), app("future")];
        for (a, t) in apps.iter_mut().zip([10, 12, 13, MONTH + 20]) {
            a.added = t
        }
        assert_eq!(ranked(&apps, MONTH + 10), vec![2]);
    }
    #[test]
    fn limit_keeps_the_latest() {
        let apps: Vec<_> = (1..=20)
            .map(|n| {
                let mut a = app(&n.to_string());
                a.added = n;
                a
            })
            .collect();
        assert_eq!(ranked(&apps, 21), (10..20).rev().collect::<Vec<_>>());
    }
}
