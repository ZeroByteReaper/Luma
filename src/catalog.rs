//! Use the shell's merged AppsFolder so store apps and .lnk files keep their real targets.
mod worker;

use crate::search::App;
use std::{
    collections::{HashMap, HashSet},
    mem::size_of,
    sync::Arc,
};
use windows::{
    core::*,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::Com::*,
        UI::{Shell::*, WindowsAndMessaging::*},
    },
};

/// Top-down, premultiplied BGRA pixels, directly usable as a native bitmap.
#[derive(Debug, PartialEq, Eq)]
pub struct Icon {
    pub w: u32,
    pub h: u32,
    pub pixels: Vec<u8>,
}

// IShellItemImageFactory can return straight BGRA. Detect this once per
// bitmap: dim pixels in a straight image can still have RGB <= alpha.
// Ignore hidden RGB in fully transparent padding when deciding the format.
fn normalize_alpha(pixels: &mut [u8]) {
    let (pixels, _) = pixels.as_chunks_mut::<4>();
    let straight = pixels.iter().any(|p| {
        let a = p[3];
        a != 0 && p[..3].iter().any(|&v| v > a)
    });
    for p in pixels {
        let a = p[3];
        if a == 0 {
            p[..3].fill(0);
        } else if straight && a < 255 {
            for v in &mut p[..3] {
                *v = ((u16::from(*v) * u16::from(a) + 127) / 255) as u8;
            }
        }
    }
}

impl Icon {
    /// Average the exact source area covered by each output pixel. All four
    /// channels use identical weights, so transparent edges stay premultiplied.
    /// Inputs are limited to 512 px by bitmap(); the sums fit in u32.
    pub fn downsample(&self, w: u32, h: u32) -> Vec<u8> {
        debug_assert!(w > 0 && w <= self.w && h > 0 && h <= self.h);
        let mut pixels = Vec::with_capacity((w * h * 4) as usize);
        let area = self.w * self.h;
        for y in 0..h {
            let top = y * self.h;
            let bottom = top + self.h;
            for x in 0..w {
                let left = x * self.w;
                let right = left + self.w;
                let mut sum = [0u32; 4];
                // In this grid a source pixel is w x h units and an output
                // pixel is self.w x self.h. Integer overlap avoids rounding gaps.
                for row in top / h..bottom.div_ceil(h) {
                    let dy = bottom.min((row + 1) * h) - top.max(row * h);
                    for col in left / w..right.div_ceil(w) {
                        let dx = right.min((col + 1) * w) - left.max(col * w);
                        let i = ((row * self.w + col) * 4) as usize;
                        for (c, v) in sum.iter_mut().enumerate() {
                            *v += u32::from(self.pixels[i + c]) * dx * dy;
                        }
                    }
                }
                pixels.extend(sum.map(|v| ((v + area / 2) / area) as u8));
            }
        }
        pixels
    }
}

/// Takes ownership of a NUL-terminated PWSTR allocated by the shell's COM allocator.
pub(crate) unsafe fn take_shell_string(value: PWSTR) -> String {
    if value.is_null() {
        return String::new();
    }
    let text = String::from_utf16_lossy(value.as_wide());
    CoTaskMemFree(Some(value.0.cast()));
    text
}

unsafe fn icon(item: &IShellItem) -> Option<Icon> {
    let factory: IShellItemImageFactory = item.cast().ok()?;
    let bm = factory
        .GetImage(SIZE { cx: 64, cy: 64 }, SIIGBF_ICONONLY | SIIGBF_SCALEUP)
        .ok()?;
    let pixels = bitmap(bm);
    let _ = DeleteObject(bm.into());
    pixels
}
unsafe fn bitmap(bm: HBITMAP) -> Option<Icon> {
    let mut b = BITMAP::default();
    if GetObjectW(
        bm.into(),
        size_of::<BITMAP>() as _,
        Some(&mut b as *mut _ as _),
    ) == 0
    {
        return None;
    }
    let (w, h) = (b.bmWidth, b.bmHeight.checked_abs()?);
    if !(1..=MAX_ICON_SIDE).contains(&w) || !(1..=MAX_ICON_SIDE).contains(&h) {
        return None;
    }
    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as _,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bytes = vec![0u8; (w * h * 4) as usize];
    let dc = GetDC(None);
    let lines = GetDIBits(
        dc,
        bm,
        0,
        h as _,
        Some(bytes.as_mut_ptr().cast()),
        &mut info,
        DIB_RGB_COLORS,
    );
    ReleaseDC(None, dc);
    if lines != h {
        return None;
    }
    // For non-alpha source bitmaps GetDIBits leaves the fourth byte unused.
    if b.bmBitsPixel < 32 {
        for a in bytes.iter_mut().skip(3).step_by(4) {
            *a = 255;
        }
    } else {
        normalize_alpha(&mut bytes);
    }
    Some(Icon {
        w: w as u32,
        h: h as u32,
        pixels: bytes,
    })
}
const MAX_ICON_SIDE: i32 = 512;

fn with_com<T>(f: impl FnOnce() -> Result<T>) -> Result<T> {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let result = f();
        CoUninitialize();
        result
    }
}

pub fn worker() -> i32 {
    i32::from(with_com(worker::serve).is_err())
}

pub fn scan(mut cached: HashMap<String, Arc<Icon>>) -> Result<Vec<App>> {
    with_com(|| {
        let mut apps = match worker::scan(&cached) {
            Ok(apps) => apps,
            Err(error) => {
                // Some environments disallow starting a helper process.
                crate::trace(&format!("index worker failed, scanning locally: {error}"));
                let mut apps = Vec::new();
                unsafe {
                    enumerate(|name, id, item| {
                        let picture = cached.remove(&id).or_else(|| icon(item).map(Arc::new));
                        apps.push(App::new(name, id, picture));
                        Ok(())
                    })?;
                }
                apps
            }
        };
        apps.sort_by(|a, b| a.py.cmp(&b.py));
        crate::recent::update(&mut apps);
        Ok(apps)
    })
}

unsafe fn enumerate(
    mut visit: impl FnMut(String, String, &IShellItem) -> Result<()>,
) -> Result<()> {
    let folder: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?;
    let items: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
    let mut seen = HashSet::new();
    loop {
        let mut entry = [None];
        items.Next(&mut entry, None)?;
        let Some(item) = entry[0].take() else { break };
        let display = |kind| item.GetDisplayName(kind).ok().map(|p| take_shell_string(p));
        let (Some(name), Some(id)) = (
            display(SIGDN_NORMALDISPLAY),
            display(SIGDN_PARENTRELATIVEPARSING),
        ) else {
            continue;
        };
        if name.is_empty() || id.is_empty() || !seen.insert(id.clone()) || name == "Luma 开始菜单"
        {
            continue;
        }
        visit(name, id, &item)?;
    }
    Ok(())
}
pub fn open_app(app: &App) -> Result<()> {
    // Invoke the actual shell item. Never interpolate the query into a command line.
    unsafe {
        let path = HSTRING::from(format!("shell:AppsFolder\\{}", app.id));
        let item: IShellItem = SHCreateItemFromParsingName(&path, None)?;
        let pidl = SHGetIDListFromObject(&item)?;
        let mut info = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as _,
            fMask: SEE_MASK_IDLIST | SEE_MASK_FLAG_NO_UI,
            lpIDList: pidl.cast(),
            nShow: SW_SHOWNORMAL.0,
            ..Default::default()
        };
        let result = ShellExecuteExW(&mut info);
        CoTaskMemFree(Some(pidl.cast()));
        result
    }
}
pub fn shortcut(key: &str) -> bool {
    let target = match key {
        "downloads" => "shell:Downloads",
        "documents" => "shell:Personal",
        "desktop" => "shell:Desktop",
        "pictures" => "shell:My Pictures",
        "pc" => "shell:MyComputerFolder",
        "settings" => "ms-settings:",
        "calendar" => "ms-clock:",
        "user" => "ms-settings:yourinfo",
        _ => return false,
    };
    unsafe {
        ShellExecuteW(
            None,
            None,
            &HSTRING::from(target),
            None,
            None,
            SW_SHOWNORMAL,
        )
        .0 as usize
            > 32
    }
}

#[cfg(test)]
mod icon_tests {
    use super::*;

    #[test]
    fn converts_whole_straight_icon_once_and_preserves_white() {
        let mut bytes = [255, 228, 80, 19, 40, 30, 20, 128, 255, 255, 255, 255];
        let expected = [19, 17, 6, 19, 20, 15, 10, 128, 255, 255, 255, 255];
        normalize_alpha(&mut bytes);
        assert_eq!(bytes, expected);
        normalize_alpha(&mut bytes);
        assert_eq!(bytes, expected);
    }

    #[test]
    fn transparent_padding_does_not_darken_premultiplied_edges() {
        let mut bytes = [255, 255, 255, 0, 9, 60, 118, 128];
        normalize_alpha(&mut bytes);
        assert_eq!(bytes, [0, 0, 0, 0, 9, 60, 118, 128]);
    }

    #[test]
    fn fractional_coverage_preserves_color_at_both_edges() {
        let source = Icon {
            w: 3,
            h: 1,
            pixels: vec![0, 0, 0, 0, 255, 90, 0, 255, 0, 0, 0, 0],
        };
        assert_eq!(source.downsample(2, 1), [85, 30, 0, 85, 85, 30, 0, 85]);
        let solid = Icon {
            w: 64,
            h: 64,
            pixels: [48, 36, 60, 72].repeat(64 * 64),
        };
        for size in [27, 42, 53] {
            assert_eq!(
                solid.downsample(size, size),
                [48, 36, 60, 72].repeat((size * size) as usize)
            );
        }
    }
}
