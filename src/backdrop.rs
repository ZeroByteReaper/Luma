//! A no-activate composition surface directly below the layered menu. Windows
//! samples the scene behind this surface. The menu's text and icons never
//! enter the blur graph and the application never reads back the live scene.
use crate::{gaussian, panel::Bounds};
use windows::{
    core::{w, Interface, Result, HSTRING},
    System::{DispatcherQueue, DispatcherQueueController},
    Win32::{
        Foundation::*,
        Graphics::{
            Dwm::*,
            Gdi::{CreatePolygonRgn, DeleteObject, SetWindowRgn, WINDING},
        },
        System::{
            LibraryLoader::GetModuleHandleW,
            WinRT::{Composition::ICompositorDesktopInterop, *},
        },
        UI::WindowsAndMessaging::*,
    },
    UI::Composition::{Desktop::DesktopWindowTarget, *},
};
use windows_numerics::Vector2;

// The host brush already applies the system's blur. Fade that layer in over
// the real scene for low values. Beyond the system setting, widen the kernel.
// Neither operation modifies the alpha of the glass or of any foreground UI.
fn parameters(blur: u8, scale: f32) -> (f32, f32) {
    let t = f32::from(blur.min(100));
    let extra = ((t - 40.) / 60.).max(0.);
    let sigma = (extra * (4200. + 4900. * extra)).sqrt() * scale;
    ((t / 40.).min(1.), sigma.min(200.))
}

unsafe extern "system" fn window(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}

unsafe fn attribute<T>(hwnd: HWND, key: DWMWINDOWATTRIBUTE, value: T) -> Result<()> {
    DwmSetWindowAttribute(
        hwnd,
        key,
        (&value as *const T).cast(),
        size_of::<T>() as u32,
    )
}
unsafe fn frame(hwnd: HWND) {
    let _ = attribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND);
    let _ = attribute(hwnd, DWMWA_BORDER_COLOR, 0xfffffffeu32);
    let _ = attribute(hwnd, DWMWA_TRANSITIONS_FORCEDISABLED, 1u32);
}

struct Window(HWND);
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}

struct Layer {
    sprite: SpriteVisual,
    brush: CompositionEffectBrush,
    target: DesktopWindowTarget,
    window: Window,
}
impl Drop for Layer {
    fn drop(&mut self) {
        unsafe {
            let _ = ShowWindow(self.window.0, SW_HIDE);
        }
        let _ = self.target.Close();
    }
}

impl Layer {
    unsafe fn create(comp: &Compositor) -> Result<Self> {
        let inst = HINSTANCE(GetModuleHandleW(None)?.0);
        let name = w!("LumaStart.LiveGlass");
        let class = WNDCLASSW {
            hInstance: inst,
            lpszClassName: name,
            lpfnWndProc: Some(window),
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
            return Err(windows::core::Error::from_win32());
        }
        let surface = Window(CreateWindowExW(
            WS_EX_TOOLWINDOW
                | WS_EX_TOPMOST
                | WS_EX_NOACTIVATE
                | WS_EX_TRANSPARENT
                | WS_EX_NOREDIRECTIONBITMAP,
            name,
            w!(""),
            WS_POPUP,
            0,
            0,
            1,
            1,
            None,
            None,
            Some(inst),
            None,
        )?);
        attribute(surface.0, DWMWA_USE_HOSTBACKDROPBRUSH, 1u32)?;
        frame(surface.0);
        let key = HSTRING::from("source");
        let src = CompositionEffectSourceParameter::Create(&key)?;
        let effect = gaussian::effect(&src, 0.)?;
        let paths: windows_collections::IIterable<HSTRING> =
            vec![HSTRING::from("Blur.BlurAmount")].into();
        let factory = comp.CreateEffectFactoryWithProperties(&effect, &paths)?;
        let brush = factory.CreateBrush()?;
        brush.SetSourceParameter(&key, &comp.CreateHostBackdropBrush()?)?;
        let sprite = comp.CreateSpriteVisual()?;
        sprite.SetBrush(&brush)?;
        let desktop: ICompositorDesktopInterop = comp.cast()?;
        let target = desktop.CreateDesktopWindowTarget(surface.0, false)?;
        target.SetRoot(&sprite)?;
        Ok(Self {
            sprite,
            brush,
            target,
            window: surface,
        })
    }
    fn adjust(&self, value: u8, scale: f32) -> Result<()> {
        let (opacity, amount) = parameters(value, scale);
        self.brush
            .Properties()?
            .InsertScalar(&HSTRING::from("Blur.BlurAmount"), amount)?;
        self.sprite.SetOpacity(opacity)
    }
}

// Keep the message queue for the lifetime of the UI thread. Only create a
// compositor when live glass is requested. Release visuals on the idle timer.
#[derive(Default)]
pub struct Backdrop {
    layer: Option<Layer>,
    comp: Option<Compositor>,
    queue: Option<DispatcherQueueController>,
    pending: bool,
    clipped: bool,
}

impl Backdrop {
    pub unsafe fn prepare(&mut self, menu: HWND, b: Bounds, blur: u8) -> Result<()> {
        if self.layer.is_none() {
            if self.queue.is_none() && DispatcherQueue::GetForCurrentThread().is_err() {
                self.queue = Some(CreateDispatcherQueueController(DispatcherQueueOptions {
                    dwSize: size_of::<DispatcherQueueOptions>() as _,
                    threadType: DQTYPE_THREAD_CURRENT,
                    apartmentType: DQTAT_COM_STA,
                })?);
            }
            if self.comp.is_none() {
                self.comp = Some(Compositor::new()?);
            }
            self.layer = Some(Layer::create(self.comp.as_ref().unwrap())?);
        }
        frame(menu);
        let layer = self.layer.as_ref().unwrap();
        layer.sprite.SetSize(Vector2 {
            X: b.w as f32,
            Y: b.h as f32,
        })?;
        layer.adjust(blur, b.scale)?;
        self.pending = true;
        Ok(())
    }
    pub fn place(&mut self, menu: HWND, b: Bounds) -> Result<()> {
        if !self.pending && !self.clipped {
            return Ok(());
        }
        let Some(layer) = self.layer.as_ref() else {
            return Ok(());
        };
        // Place the surface immediately under the menu in the topmost band.
        // Never make it the active window, even on first open.
        unsafe {
            if self.clipped {
                frame(layer.window.0);
                layer.sprite.SetSize(Vector2 {
                    X: b.w as f32,
                    Y: b.h as f32,
                })?;
                if SetWindowRgn(layer.window.0, None, false) == 0 {
                    return Err(windows::core::Error::from_win32());
                }
                self.clipped = false;
            }
            SetWindowPos(
                layer.window.0,
                Some(menu),
                b.at.x,
                b.at.y,
                b.w,
                b.h,
                SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW,
            )?;
        }
        self.pending = false;
        Ok(())
    }
    // The live blur has its own HWND. Clip it to the same silhouette as
    // the warped pixels, otherwise a full, empty rectangle flashes behind them.
    pub fn warp(&mut self, overlay: HWND, frame: RECT, outline: &[POINT]) -> Result<()> {
        let Some(layer) = &self.layer else {
            return Ok(());
        };
        let hwnd = layer.window.0;
        unsafe {
            let region = CreatePolygonRgn(outline, WINDING);
            if region.is_invalid() {
                return Err(windows::core::Error::from_win32());
            }
            // Windows owns the HRGN only after a successful SetWindowRgn.
            if SetWindowRgn(hwnd, Some(region), false) == 0 {
                let _ = DeleteObject(region.into());
                return Err(windows::core::Error::from_win32());
            }
            let first = !self.clipped || self.pending;
            self.clipped = true;
            if first {
                // Forced rounding also casts a shadow around the whole HWND,
                // including the transparent area outside the shrinking path.
                let _ = attribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND);
                let (w, h) = (frame.right - frame.left, frame.bottom - frame.top);
                layer.sprite.SetSize(Vector2 {
                    X: w as f32,
                    Y: h as f32,
                })?;
                SetWindowPos(
                    hwnd,
                    Some(overlay),
                    frame.left,
                    frame.top,
                    w,
                    h,
                    SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW,
                )?;
                self.pending = false;
            }
        }
        Ok(())
    }
    pub fn adjust(&self, value: u8, scale: f32) -> Result<()> {
        if let Some(layer) = &self.layer {
            layer.adjust(value, scale)?;
        }
        Ok(())
    }
    pub fn hide(&mut self) {
        self.pending = false;
        if let Some(layer) = &self.layer {
            unsafe {
                let _ = ShowWindow(layer.window.0, SW_HIDE);
                if self.clipped {
                    frame(layer.window.0);
                    if SetWindowRgn(layer.window.0, None, false) == 0 {
                        self.release();
                    }
                }
                self.clipped = false;
            }
        }
    }
    pub fn release(&mut self) {
        self.pending = false;
        self.clipped = false;
        self.layer = None;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blur_strength_is_continuous_and_monotonic() {
        assert_eq!(parameters(0, 1.), (0., 0.));
        assert_eq!(parameters(40, 1.), (1., 0.));
        for i in 1..=100 {
            let prev = parameters(i - 1, 1.);
            let curr = parameters(i, 1.);
            assert!(curr.0 >= prev.0 && curr.1 >= prev.1 && curr != prev);
        }
        assert!(parameters(100, 4.).1 <= 200.);
    }
}
