//! Check a single public GitHub release feed. Never run remote content.
//! WinHTTP and JSON parsing run on a short-lived worker, never on menu open.
use crate::{data, i18n::update_status as t, Host, Pop, Ui};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::Path,
    sync::{mpsc, Arc},
    time::{SystemTime, UNIX_EPOCH},
};
use windows::{
    core::HSTRING,
    Win32::{
        Foundation::{HWND, LPARAM, WPARAM},
        UI::{Shell::ShellExecuteW, WindowsAndMessaging::*},
    },
};
mod http;
#[cfg(test)]
mod tests;

const REPOSITORY: &str = "ZeroByteReaper/Luma";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const DAY: u64 = 24 * 60 * 60;
const START_DELAY: u64 = 30;
const FILE: &str = "updates-v1.json";
pub const DUE: usize = 14;
pub const DONE: u32 = WM_APP + 10;

#[derive(Clone, Default)]
pub struct View {
    pub available: Option<Arc<Release>>,
    pub notify: bool,
    pub checking: bool,
    pub auto: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Release {
    pub tag: String,
    pub notes: String,
}

#[derive(Debug, PartialEq, Eq)]
enum CheckError {
    Network,
    Unavailable,
    RateLimited,
    Invalid,
}

impl CheckError {
    fn message(&self) -> &'static str {
        match self {
            Self::Network => t::NETWORK.get(),
            Self::Unavailable => t::NO_RELEASE.get(),
            Self::RateLimited => t::LIMIT.get(),
            Self::Invalid => t::INVALID.get(),
        }
    }
}

// Luma has historically used both v0.14 and v0.14.1. Restrict the suffix
// used in the release URL to numeric components, even when read from disk.
fn version(tag: &str) -> Option<[u32; 3]> {
    let mut parts = tag.strip_prefix(['v', 'V']).unwrap_or(tag).split('.');
    let mut out = [0; 3];
    for (i, n) in out.iter_mut().enumerate() {
        let Some(part) = parts.next() else {
            return (i == 2).then_some(out);
        };
        if part.is_empty() || part.len() > 10 || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *n = part.parse().ok()?;
    }
    parts.next().is_none().then_some(out)
}

fn newer(tag: &str) -> bool {
    version(tag).is_some_and(|v| v > version(VERSION).expect("numeric Cargo version"))
}

fn url(tag: &str) -> Option<String> {
    newer(tag).then(|| format!("https://github.com/{REPOSITORY}/releases/tag/{tag}"))
}

fn clean_notes(input: &str) -> String {
    // Plain text only. Keep actual line breaks and remove invisible direction
    // overrides. Leave the full Markdown on the official release page.
    let mut text = String::new();
    for line in input.lines() {
        let line = line.trim().trim_start_matches('#').trim_start();
        if line.is_empty() && (text.is_empty() || text.ends_with('\n')) {
            continue;
        }
        if !text.is_empty() {
            text.push('\n');
        }
        let line = if let Some(body) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            text.push_str("• ");
            body
        } else {
            line
        };
        text.extend(line.chars().filter(|c| {
            !c.is_control() && !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        }));
        if text.len() > 16_384 {
            break;
        }
    }
    if let Some((i, _)) = text.char_indices().nth(4000) {
        text.truncate(i);
        text.push('…');
    }
    text.trim().to_string()
}

type ResultOfCheck = Result<Option<Release>, CheckError>;

fn parse_release(bytes: &[u8]) -> ResultOfCheck {
    #[derive(Deserialize)]
    struct Entry {
        tag_name: String,
        draft: bool,
        prerelease: bool,
        body: Option<String>,
    }
    let entry: Entry = serde_json::from_slice(bytes).map_err(|_| CheckError::Invalid)?;
    if entry.draft || entry.prerelease {
        return Err(CheckError::Unavailable);
    }
    version(&entry.tag_name).ok_or(CheckError::Invalid)?;
    Ok(newer(&entry.tag_name).then(|| Release {
        tag: entry.tag_name,
        notes: clean_notes(entry.body.as_deref().unwrap_or_default()),
    }))
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[derive(Clone, Serialize, Deserialize)]
struct Dismissal {
    tag: String,
    // None skips this version. A timestamp defers the red dot for one day.
    remind_at: Option<u64>,
}

#[derive(Default, Serialize, Deserialize)]
struct Cache {
    repository: String,
    last_check: Option<u64>,
    latest: Option<Release>,
    dismissed: Option<Dismissal>,
}

impl Cache {
    fn load(dir: &Path) -> Self {
        let path = dir.join(FILE);
        let mut cache = fs::metadata(&path)
            .ok()
            .filter(|m| m.len() <= 64 * 1024)
            .and_then(|_| fs::read(&path).ok())
            .and_then(|bytes| serde_json::from_slice::<Self>(&bytes).ok())
            .filter(|saved| saved.repository == REPOSITORY)
            .unwrap_or_else(|| Self {
                repository: REPOSITORY.into(),
                ..Self::default()
            });
        cache.latest = cache.latest.filter(|release| newer(&release.tag));
        if let Some(release) = &mut cache.latest {
            release.notes = clean_notes(&release.notes);
        }
        cache
    }

    fn save(&self, dir: &Path) -> io::Result<()> {
        let path = dir.join(FILE);
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, serde_json::to_vec(self)?)?;
        fs::rename(tmp, path)
    }

    fn delay(&self, time: u64) -> u64 {
        self.last_check
            .filter(|last| *last <= time)
            .map_or(0, |last| DAY.saturating_sub(time - last))
    }

    fn dismissal(&self) -> Option<&Dismissal> {
        let release = self.latest.as_ref()?;
        self.dismissed
            .as_ref()
            .filter(|d| version(&d.tag) == version(&release.tag))
    }

    fn visible(&self, time: u64) -> bool {
        self.latest.is_some()
            && self.dismissal().is_none_or(|d| {
                d.remind_at
                    .is_some_and(|until| until <= time || until > time.saturating_add(DAY))
            })
    }

    // An explicit reminder is local, even with network checks turned off.
    fn next_wake(&self, time: u64, initial: bool, auto: bool) -> Option<u64> {
        let reminder = self
            .dismissal()
            .and_then(|d| d.remind_at)
            .and_then(|deadline| deadline.checked_sub(time))
            .filter(|delay| (1..=DAY).contains(delay));
        let check = auto.then(|| self.delay(time).max(1));
        reminder.into_iter().chain(check).min().map(|seconds| {
            if initial && auto {
                seconds.max(START_DELAY)
            } else {
                seconds
            }
        })
    }

    fn record(&mut self, result: ResultOfCheck, time: u64) -> Result<bool, CheckError> {
        self.last_check = Some(time);
        // Keep the last known release on transient failures and empty feeds.
        self.latest = result?;
        Ok(self.latest.is_some())
    }
}

struct Pending {
    rx: mpsc::Receiver<ResultOfCheck>,
    manual: bool,
}

#[derive(Default)]
pub struct Checker {
    cache: Cache,
    pending: Option<Pending>,
}

impl Checker {
    fn refresh(&self, ui: &mut Ui, time: u64) {
        let view = &mut ui.updates;
        view.checking = self.pending.is_some();
        let reminder = self
            .cache
            .dismissal()
            .is_some_and(|d| d.remind_at.is_some());
        view.notify = (view.auto || reminder) && self.cache.visible(time);
        // Keep a release stable while a user reads it or presses a button.
        if ui.popup != Pop::Update {
            view.available = self
                .cache
                .latest
                .as_ref()
                .filter(|_| self.cache.visible(time))
                .cloned()
                .map(Arc::new);
        }
    }
}

impl Host {
    pub(super) fn init_updates(&mut self, auto: bool) {
        self.ui.updates.auto = auto;
        if !self.preview {
            self.updater.cache = Cache::load(&data());
            self.updater.refresh(&mut self.ui, now());
            self.arm_updates(true);
        }
    }

    pub(super) fn change_update_mode(&mut self, auto: bool) {
        if self.ui.updates.auto != auto && !self.preview {
            self.ui.updates.auto = auto;
            self.updater.refresh(&mut self.ui, now());
            self.arm_updates(true);
        }
    }

    // A timer is attached to the hidden host window, independent of menu and
    // animation lifetimes. No periodic thread, startup network I/O or polling.
    fn arm_updates(&self, initial: bool) {
        if self.hwnd.is_invalid() {
            return;
        }
        unsafe {
            let _ = KillTimer(Some(self.hwnd), DUE);
            if !self.preview && self.updater.pending.is_none() {
                if let Some(seconds) =
                    self.updater
                        .cache
                        .next_wake(now(), initial, self.ui.updates.auto)
                {
                    SetTimer(Some(self.hwnd), DUE, (seconds * 1000) as u32, None);
                }
            }
        }
    }

    pub(super) unsafe fn update_due(&mut self) {
        let _ = KillTimer(Some(self.hwnd), DUE);
        if self.preview || self.updater.pending.is_some() {
            return;
        }
        let time = now();
        self.updater.refresh(&mut self.ui, time);
        if self.ui.updates.auto && self.updater.cache.delay(time) == 0 {
            self.check_updates(false);
        } else {
            self.arm_updates(false);
        }
        self.repaint();
    }

    pub(super) fn check_updates(&mut self, manual: bool) {
        if self.preview {
            if manual {
                self.ui.note(t::PREVIEW.get());
            }
            return;
        }
        if let Some(pending) = &mut self.updater.pending {
            pending.manual |= manual;
            return;
        }
        let (tx, rx) = mpsc::channel();
        let window = self.hwnd.0 as usize;
        let result = std::thread::Builder::new()
            .name("release-check".into())
            .spawn(move || {
                let answer = http::fetch(REPOSITORY).and_then(|bytes| parse_release(&bytes));
                if tx.send(answer).is_ok() {
                    // Only post a signal. The channel owns the result, not the
                    // window message, so closing the process cannot leak a pointer.
                    unsafe {
                        let _ = PostMessageW(Some(HWND(window as _)), DONE, WPARAM(0), LPARAM(0));
                    }
                }
            });
        if result.is_err() {
            if manual {
                self.ui.note(t::NETWORK.get());
            }
            self.updater.cache.last_check = Some(now());
        } else {
            self.updater.pending = Some(Pending { rx, manual });
            self.ui.updates.checking = true;
        }
        self.arm_updates(false);
    }

    pub(super) unsafe fn update_done(&mut self) {
        let Some(pending) = self.updater.pending.as_ref() else {
            return;
        };
        let result = match pending.rx.try_recv() {
            Ok(value) => value,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => Err(CheckError::Network),
        };
        let manual = pending.manual;
        self.updater.pending = None;
        self.ui.updates.checking = false;
        if !manual && !self.ui.updates.auto {
            self.arm_updates(false);
            self.repaint();
            return;
        }
        let time = now();
        let interactive =
            manual && self.ui.popup == Pop::Settings && IsWindowVisible(self.hwnd).as_bool();
        let cache = &mut self.updater.cache;
        let outcome = cache.record(result, time);
        match &outcome {
            Ok(false) if interactive => self.ui.note(t::UP_TO_DATE.get()),
            Err(error) if interactive => self.ui.note(error.message()),
            _ => (),
        }
        if cache.save(&data()).is_err() {
            crate::trace("update cache write failed");
        }
        if interactive && outcome == Ok(true) {
            self.ui.updates.available = cache.latest.clone().map(Arc::new);
            self.popup(Pop::Update);
        }
        self.updater.refresh(&mut self.ui, time);
        self.arm_updates(false);
        self.repaint();
    }

    pub(super) fn dismiss_release(&mut self, skip: bool) {
        let Some(release) = &self.ui.updates.available else {
            return;
        };
        if self.preview || self.ui.popup != Pop::Update {
            return;
        }
        let cache = &mut self.updater.cache;
        let previous = cache.dismissed.replace(Dismissal {
            tag: release.tag.clone(),
            remind_at: (!skip).then(|| now() + DAY),
        });
        if cache.save(&data()).is_err() {
            cache.dismissed = previous;
            self.ui.note(t::SAVE_FAILED.get());
            return;
        }
        self.popup(Pop::Settings);
        self.ui.note(if skip {
            t::SKIPPED.get()
        } else {
            t::REMINDER.get()
        });
        self.arm_updates(false);
    }

    pub(super) fn reset_update_view(&mut self) {
        self.updater.refresh(&mut self.ui, now());
    }

    pub(super) unsafe fn open_release(&mut self) {
        if self.preview || self.ui.popup != Pop::Update {
            return;
        }
        let Some(target) = self.ui.updates.available.as_ref().and_then(|r| url(&r.tag)) else {
            return;
        };
        // The target is generated locally from a validated tag, never html_url,
        // a release-note link, an asset name or a shell command from the feed.
        if ShellExecuteW(
            Some(self.hwnd),
            None,
            &HSTRING::from(target),
            None,
            None,
            SW_SHOWNORMAL,
        )
        .0 as usize
            > 32
        {
            self.hide();
        } else {
            self.ui.note(t::OPEN_FAILED.get());
        }
    }
}
