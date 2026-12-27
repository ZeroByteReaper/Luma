//! Watch both Start menu trees and per-user package deployment events.
//! The UI thread waits on the directory handles alongside its message queue.
use crate::{recent, trace, CHANGED};
use windows::{
    core::HSTRING,
    ApplicationModel::{
        PackageCatalog, PackageInstallingEventArgs, PackageUninstallingEventArgs,
        PackageUpdatingEventArgs,
    },
    Foundation::TypedEventHandler,
    Win32::{
        Foundation::*,
        Storage::FileSystem::*,
        System::Threading::INFINITE,
        UI::{Shell::*, WindowsAndMessaging::*},
    },
};

#[derive(Default)]
pub struct Watch {
    dirs: Vec<HANDLE>,
    subscriptions: Vec<Box<dyn FnOnce()>>,
}
impl Watch {
    pub unsafe fn start(hwnd: HWND) -> Self {
        let mut watch = Self::default();
        let filter = FILE_NOTIFY_CHANGE_FILE_NAME
            | FILE_NOTIFY_CHANGE_DIR_NAME
            | FILE_NOTIFY_CHANGE_LAST_WRITE;
        for dir in recent::program_dirs() {
            match FindFirstChangeNotificationW(&HSTRING::from(dir), true, filter) {
                Ok(h) => watch.dirs.push(h),
                Err(e) => trace(&format!("directory watch: {e}")),
            }
        }
        // AppsFolder reports when Windows has actually indexed a shortcut.
        if let Ok(pidl) =
            SHGetKnownFolderIDList(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT.0 as u32, None)
        {
            let entry = SHChangeNotifyEntry {
                pidl,
                fRecursive: true.into(),
            };
            let id = SHChangeNotifyRegister(
                hwnd,
                SHCNRF_ShellLevel | SHCNRF_NewDelivery,
                SHCNE_DISKEVENTS.0 as i32,
                crate::SHELL_CHANGED,
                1,
                &entry,
            );
            windows::Win32::System::Com::CoTaskMemFree(Some(pidl.cast()));
            trace(&format!("apps watch {id}"));
            if id != 0 {
                watch.subscriptions.push(Box::new(move || {
                    let _ = SHChangeNotifyDeregister(id);
                }));
            }
        }
        let handle = hwnd.0 as usize;
        match PackageCatalog::OpenForCurrentUser() {
            Ok(catalog) => {
                macro_rules! subscribe {
                    ($add:ident, $remove:ident, $args:ty) => {{
                        let callback =
                            TypedEventHandler::<PackageCatalog, $args>::new(move |_, args| {
                                if args
                                    .as_ref()
                                    .is_some_and(|e| e.IsComplete().unwrap_or(true))
                                {
                                    let _ = PostMessageW(
                                        Some(HWND(handle as _)),
                                        CHANGED,
                                        WPARAM(0),
                                        LPARAM(0),
                                    );
                                }
                                Ok(())
                            });
                        match catalog.$add(&callback) {
                            Ok(token) => {
                                let source = catalog.clone();
                                watch.subscriptions.push(Box::new(move || {
                                    let _ = source.$remove(token);
                                }));
                            }
                            Err(e) => trace(&format!("{}: {e}", stringify!($add))),
                        }
                    }};
                }
                subscribe!(
                    PackageInstalling,
                    RemovePackageInstalling,
                    PackageInstallingEventArgs
                );
                subscribe!(
                    PackageUninstalling,
                    RemovePackageUninstalling,
                    PackageUninstallingEventArgs
                );
                subscribe!(
                    PackageUpdating,
                    RemovePackageUpdating,
                    PackageUpdatingEventArgs
                );
            }
            Err(e) => trace(&format!("package watch: {e}")),
        }
        trace(&format!(
            "watch directories={} shell and package subscriptions={}",
            watch.dirs.len(),
            watch.subscriptions.len()
        ));
        watch
    }

    pub unsafe fn pump(&mut self, hwnd: HWND) {
        let mut msg = MSG::default();
        loop {
            let event = MsgWaitForMultipleObjectsEx(
                Some(&self.dirs),
                INFINITE,
                QS_ALLINPUT,
                MWMO_INPUTAVAILABLE,
            );
            if event == WAIT_FAILED {
                trace("directory wait failed");
                // Keep the menu usable even if Windows invalidates a watch.
                self.close_dirs();
                while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                    if crate::preprocess(hwnd, &msg) {
                        continue;
                    }
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                return;
            }
            let index = (event.0 - WAIT_OBJECT_0.0) as usize;
            if index < self.dirs.len() {
                if FindNextChangeNotification(self.dirs[index]).is_err() {
                    let _ = FindCloseChangeNotification(self.dirs.swap_remove(index));
                }
                let _ = PostMessageW(Some(hwnd), CHANGED, WPARAM(0), LPARAM(0));
            }
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    return;
                }
                if crate::preprocess(hwnd, &msg) {
                    continue;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
    fn close_dirs(&mut self) {
        for h in self.dirs.drain(..) {
            unsafe {
                let _ = FindCloseChangeNotification(h);
            }
        }
    }
}
impl Drop for Watch {
    fn drop(&mut self) {
        self.close_dirs();
        for unsubscribe in self.subscriptions.drain(..) {
            unsubscribe();
        }
    }
}
