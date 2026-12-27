//! A native Unicode EDIT owns the selection, keyboard editing and IME session.
//! The panel draws the actual text and caret on its layered surface.
use std::{
    cell::{Cell, RefCell},
    ops::Range,
    rc::Rc,
};
use windows::{
    core::{HSTRING, PCWSTR},
    Win32::{
        Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM},
        Graphics::Gdi::{ClientToScreen, CreateRectRgn, DeleteObject, SetWindowRgn},
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Controls::{EM_GETSEL, EM_SETLIMITTEXT, EM_SETMARGINS, EM_SETSEL, WC_EDITW},
            HiDpi::GetDpiForWindow,
            Input::{
                Ime::*,
                KeyboardAndMouse::{GetFocus, SetFocus},
            },
            Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
            WindowsAndMessaging::*,
        },
    },
};

thread_local! {
    static EDIT: Cell<HWND> = Cell::new(HWND::default());
    static SETTING: Cell<bool> = const { Cell::new(false) };
    static POSITION: Cell<(i32,i32)> = const { Cell::new((54,32)) };
    static COMPOSITION: RefCell<Option<Composition>> = const { RefCell::new(None) };
}

// The EDIT owns committed text. Only this temporary copy contains the IME's
// pending characters. All ranges refer to UTF-16 code units, not UTF-8 bytes.
pub struct Preview {
    pub text: String,
    pub underline: Range<usize>,
    pub caret: usize,
}

struct Composition {
    original: Vec<u16>,
    replace: Range<usize>,
    preview: Option<Rc<Preview>>,
}

impl Composition {
    fn new(text: &str, (start, end): (usize, usize)) -> Self {
        let original: Vec<_> = text.encode_utf16().collect();
        let replace = start.min(original.len())..end.max(start).min(original.len());
        Self {
            original,
            replace,
            preview: None,
        }
    }

    fn update(&mut self, pending: &[u16], cursor: i32) {
        if pending.is_empty() {
            self.preview = None;
            return;
        }
        let start = self.replace.start;
        let mut display = self.original.clone();
        display.splice(self.replace.clone(), pending.iter().copied());
        let offset = usize::try_from(cursor)
            .unwrap_or(pending.len())
            .min(pending.len());
        self.preview = Some(Rc::new(Preview {
            text: String::from_utf16_lossy(&display),
            underline: start..start + pending.len(),
            caret: start + offset,
        }));
    }
}

pub fn preview() -> Option<Rc<Preview>> {
    COMPOSITION.with_borrow(|slot| slot.as_ref()?.preview.clone())
}

fn begin_composition() {
    let state = Composition::new(&get(), selection());
    COMPOSITION.set(Some(state));
}

// EDIT can reset its system composition window when EM_SETSEL runs, even
// after ISC_SHOWUICOMPOSITIONWINDOW was cleared. Let it process only the
// committed result, never the messages that create a second preedit window.
fn native_ime_message(msg: u32, flags: u32) -> bool {
    match msg {
        WM_IME_STARTCOMPOSITION | WM_IME_ENDCOMPOSITION => false,
        WM_IME_COMPOSITION => flags & GCS_RESULTSTR.0 != 0,
        _ => true,
    }
}

// The clipped EDIT is only 1x1 and cannot answer this request for the
// DirectWrite text. Supply the actual field and character in screen pixels.
unsafe fn query_char_position(parent: HWND, l: LPARAM) -> Option<LRESULT> {
    let ptr = l.0 as *mut IMECHARPOSITION;
    if ptr.is_null() || (*ptr).dwSize < size_of::<IMECHARPOSITION>() as u32 {
        return None;
    }
    let index = (*ptr).dwCharPos as usize;
    let view = preview()?;
    let mut origin = POINT::default();
    ClientToScreen(parent, &mut origin).ok().ok()?;
    let (pt, height, rect) = crate::HOST.with(|slot| {
        let mut slot = slot.try_borrow_mut().ok()?;
        let host = slot.as_mut()?;
        host.ui
            .ime_geometry(host.draw.as_mut()?, &view, index, origin)
    })?;
    (*ptr).pt = pt;
    (*ptr).cLineHeight = height;
    (*ptr).rcDocument = rect;
    Some(LRESULT(1))
}

unsafe fn read_composition(edit: HWND) -> (Vec<u16>, i32) {
    let imc = ImmGetContext(edit);
    if imc.is_invalid() {
        return (Vec::new(), -1);
    }
    let bytes = ImmGetCompositionStringW(imc, GCS_COMPSTR, None, 0);
    let mut pending = Vec::new();
    // IMM reports bytes for the wide string but a character position for the caret.
    if (2..=65536).contains(&bytes) && bytes % 2 == 0 {
        pending.resize(bytes as usize / 2, 0);
        let copied = ImmGetCompositionStringW(
            imc,
            GCS_COMPSTR,
            Some(pending.as_mut_ptr().cast()),
            bytes as u32,
        );
        pending.truncate(copied.max(0) as usize / 2);
    }
    let cursor = ImmGetCompositionStringW(imc, GCS_CURSORPOS, None, 0);
    let _ = ImmReleaseContext(edit, imc);
    (pending, cursor)
}

// IME messages are sent directly to the focused EDIT, not to the panel's
// message pump. Snapshot the composition here and defer drawing to the parent.
unsafe extern "system" fn edit_proc(
    edit: HWND,
    msg: u32,
    w: WPARAM,
    mut l: LPARAM,
    id: usize,
    parent: usize,
) -> LRESULT {
    let redraw = match msg {
        WM_IME_REQUEST if w.0 == IMR_QUERYCHARPOSITION as usize => {
            if let Some(answer) = query_char_position(HWND(parent as _), l) {
                return answer;
            }
            false
        }
        WM_IME_SETCONTEXT => {
            // We paint the string inline. Leave the system candidate window enabled.
            l.0 &= !(ISC_SHOWUICOMPOSITIONWINDOW as isize);
            false
        }
        WM_IME_STARTCOMPOSITION => {
            begin_composition();
            anchor_candidates(edit);
            false
        }
        WM_IME_COMPOSITION => {
            let flags = l.0 as u32;
            if flags == 0 || flags & GCS_RESULTSTR.0 != 0 {
                COMPOSITION.set(None);
            }
            if flags & (GCS_COMPSTR.0 | GCS_COMPATTR.0 | GCS_CURSORPOS.0) != 0 {
                if COMPOSITION.with_borrow(Option::is_none) {
                    begin_composition();
                }
                let (pending, cursor) = read_composition(edit);
                COMPOSITION.with_borrow_mut(|slot| {
                    if let Some(state) = slot {
                        state.update(&pending, cursor);
                    }
                });
            }
            true
        }
        WM_IME_ENDCOMPOSITION | WM_KILLFOCUS | WM_INPUTLANGCHANGE => COMPOSITION.take().is_some(),
        WM_NCDESTROY => {
            COMPOSITION.set(None);
            EDIT.set(HWND::default());
            let _ = RemoveWindowSubclass(edit, Some(edit_proc), id);
            false
        }
        _ => false,
    };
    if redraw {
        let _ = PostMessageW(Some(HWND(parent as _)), crate::REDRAW, WPARAM(0), LPARAM(0));
    }
    if !native_ime_message(msg, l.0 as u32) {
        return LRESULT(0);
    }
    if msg == WM_IME_COMPOSITION {
        // Some IMEs send the start of the next syllable with the result.
        l.0 &= (GCS_RESULTSTR.0 | GCS_RESULTREADSTR.0 | GCS_RESULTCLAUSE.0 | GCS_RESULTREADCLAUSE.0)
            as isize;
    }
    // The native control still processes results, selection and undo exactly once.
    DefSubclassProc(edit, msg, w, l)
}

pub fn cancel_composition() {
    if COMPOSITION.take().is_none() {
        return;
    }
    let edit = EDIT.get();
    unsafe {
        let imc = ImmGetContext(edit);
        if !imc.is_invalid() {
            let _ = ImmNotifyIME(imc, NI_COMPOSITIONSTR, CPS_CANCEL, 0);
            let _ = ImmReleaseContext(edit, imc);
        }
    }
}

pub fn init(parent: HWND) -> windows::core::Result<()> {
    unsafe {
        let edit = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            WC_EDITW,
            PCWSTR::null(),
            WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
            54,
            32,
            1,
            1,
            Some(parent),
            Some(HMENU(1001usize as _)),
            Some(HINSTANCE(GetModuleHandleW(None)?.0)),
            None,
        )?;
        EDIT.set(edit);
        SetWindowSubclass(edit, Some(edit_proc), 1, parent.0 as usize).ok()?;
        // Only the EDIT accepts text. In the guide the panel itself receives
        // navigation keys; it must not open a second IME at screen origin.
        let _ = ImmAssociateContext(parent, HIMC::default());
        POSITION.set((54, 32));
        // Keep WS_VISIBLE for keyboard focus and candidate anchoring but do
        // not let the edit's background or caret overwrite the rendered UI.
        let clip = CreateRectRgn(0, 0, 0, 0);
        if !clip.is_invalid() && SetWindowRgn(edit, Some(clip), false) == 0 {
            let _ = DeleteObject(clip.into());
        }
        SendMessageW(edit, EM_SETLIMITTEXT, Some(WPARAM(100)), None);
        SendMessageW(
            edit,
            EM_SETMARGINS,
            Some(WPARAM((EC_LEFTMARGIN | EC_RIGHTMARGIN) as _)),
            Some(LPARAM(0)),
        );
        Ok(())
    }
}

pub fn is_input(hwnd: HWND) -> bool {
    !hwnd.is_invalid() && EDIT.get() == hwnd
}

/// WM_SETTEXT sends EN_CHANGE synchronously. Ignore this notification while
/// the parent copies a query or the initial group name into the edit.
pub fn is_setting() -> bool {
    SETTING.get()
}

pub fn set(text: &str, select_all: bool) {
    let edit = EDIT.get();
    if edit.is_invalid() {
        return;
    }
    let was_setting = SETTING.replace(true);
    cancel_composition();
    unsafe {
        let _ = SetWindowTextW(edit, &HSTRING::from(text));
        let end = GetWindowTextLengthW(edit).max(0) as usize;
        select(if select_all { 0 } else { end }, end);
    }
    SETTING.set(was_setting);
}

pub fn get() -> String {
    let edit = EDIT.get();
    if edit.is_invalid() {
        return String::new();
    }
    unsafe {
        let len = GetWindowTextLengthW(edit);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0; len as usize + 1];
        let copied = GetWindowTextW(edit, &mut buf);
        String::from_utf16_lossy(&buf[..copied.max(0) as usize])
    }
}

/// Both offsets are UTF-16 code units, as expected by DirectWrite.
pub fn selection() -> (usize, usize) {
    let edit = EDIT.get();
    if edit.is_invalid() {
        return (0, 0);
    }
    let (mut start, mut end) = (0u32, 0u32);
    unsafe {
        SendMessageW(
            edit,
            EM_GETSEL,
            Some(WPARAM((&mut start as *mut u32) as usize)),
            Some(LPARAM((&mut end as *mut u32) as isize)),
        );
    }
    (start as usize, end as usize)
}

pub fn select(start: usize, end: usize) {
    let edit = EDIT.get();
    if !edit.is_invalid() {
        unsafe {
            SendMessageW(
                edit,
                EM_SETSEL,
                Some(WPARAM(start)),
                Some(LPARAM(end as isize)),
            );
        }
    }
}

pub fn focus() {
    let edit = EDIT.get();
    if edit.is_invalid() {
        return;
    }
    unsafe {
        if GetFocus() != edit {
            let _ = SetFocus(Some(edit));
            anchor_candidates(edit);
        }
    }
}

/// Parent-client coordinates in physical pixels. Keep the EDIT itself near
/// the drawn caret for TSF input methods which ignore legacy IMM positioning.
pub fn position(x: i32, y: i32) {
    let edit = EDIT.get();
    if edit.is_invalid() || POSITION.get() == (x, y) {
        return;
    }
    unsafe {
        if SetWindowPos(
            edit,
            None,
            x,
            y,
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOREDRAW | SWP_NOSENDCHANGING,
        )
        .is_ok()
        {
            POSITION.set((x, y));
            if GetFocus() == edit {
                anchor_candidates(edit);
            }
        }
    }
}

unsafe fn anchor_candidates(edit: HWND) {
    let imc = ImmGetContext(edit);
    if imc.is_invalid() {
        return;
    }
    let _ = ImmSetCandidateWindow(
        imc,
        &CANDIDATEFORM {
            dwStyle: CFS_CANDIDATEPOS,
            ptCurrentPos: POINT {
                x: 0,
                y: (GetDpiForWindow(edit) as i32 * 18 / 96).max(1),
            },
            ..Default::default()
        },
    );
    let _ = ImmReleaseContext(edit, imc);
}

/// Let the IME handle arrows, Enter and Escape while composing.
pub fn composing() -> bool {
    if COMPOSITION.with_borrow(Option::is_some) {
        return true;
    }
    let edit = EDIT.get();
    if edit.is_invalid() {
        return false;
    }
    unsafe {
        let imc = ImmGetContext(edit);
        if imc.is_invalid() {
            return false;
        }
        let active = ImmGetCompositionStringW(imc, GCS_COMPSTR, None, 0) > 0;
        let _ = ImmReleaseContext(edit, imc);
        active
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_all_does_not_reopen_the_system_preedit_window() {
        assert!(native_ime_message(EM_SETSEL, u32::MAX));
        assert!(!native_ime_message(WM_IME_STARTCOMPOSITION, 0));
        assert!(!native_ime_message(
            WM_IME_COMPOSITION,
            GCS_COMPSTR.0 | GCS_CURSORPOS.0
        ));
        assert!(!native_ime_message(WM_IME_COMPOSITION, 0));
        assert!(!native_ime_message(WM_IME_ENDCOMPOSITION, 0));
        assert!(native_ime_message(WM_IME_NOTIFY, IMN_OPENCANDIDATE));
        assert!(native_ime_message(WM_IME_COMPOSITION, GCS_RESULTSTR.0));
        assert!(native_ime_message(WM_IME_CHAR, 0));
    }

    fn update(state: &mut Composition, text: &str, pos: i32) {
        state.update(&text.encode_utf16().collect::<Vec<_>>(), pos);
    }

    #[test]
    fn pinyin_tracks_typing_backspace_and_cancel_without_editing_the_query() {
        let mut state = Composition::new("你", (1, 1));
        for pinyin in ["h", "ha", "hao", "ha"] {
            update(&mut state, pinyin, pinyin.len() as i32);
            let v = state.preview.as_ref().unwrap();
            assert_eq!(v.text, format!("你{pinyin}"));
            assert_eq!(v.underline, 1..1 + pinyin.len());
            assert_eq!(v.caret, v.underline.end);
        }
        update(&mut state, "", 0);
        assert!(state.preview.is_none());
        assert_eq!(String::from_utf16(&state.original).unwrap(), "你");
    }

    #[test]
    fn replacement_and_cursor_use_utf16_offsets_and_preserve_suffix() {
        let mut state = Composition::new("📁旧名.pdf", (2, 4));
        update(&mut state, "xin", 1);
        let v = state.preview.as_ref().unwrap();
        assert_eq!(v.text, "📁xin.pdf");
        assert_eq!(v.underline, 2..5);
        assert_eq!(v.caret, 3);
        update(&mut state, "xin", -1);
        assert_eq!(state.preview.as_ref().unwrap().caret, 5);
    }

    #[test]
    fn repeated_syllables_survive_and_a_cleared_session_has_no_preview() {
        let mut state = Composition::new("ni", (2, 2));
        update(&mut state, "ni", 99);
        COMPOSITION.set(Some(state));
        assert_eq!(preview().unwrap().text, "nini");
        assert_eq!(preview().unwrap().caret, 4);
        assert!(composing());
        COMPOSITION.set(None);
        assert!(!composing());
        assert!(preview().is_none());
    }
}
