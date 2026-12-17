//! Click-through window that shows the crosshair in the middle of the main monitor.

use crate::game::wide;
use crate::shapes::{render, Cross};
use std::{mem, ptr, slice};
use windows_sys::Win32::Foundation::{HWND, POINT, SIZE};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, SelectObject, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO,
    BITMAPINFOHEADER, BLENDFUNCTION, DIB_RGB_COLORS,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetSystemMetrics, PeekMessageW, RegisterClassW,
    SetWindowPos, ShowWindow, UpdateLayeredWindow, HWND_TOPMOST, MSG, PM_REMOVE, SM_CXSCREEN, SM_CYSCREEN, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SW_HIDE, SW_SHOWNOACTIVATE, ULW_ALPHA, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

const SIDE: i32 = 340;

/// Must be created and used on the same thread
pub struct Overlay {
    hwnd: HWND,
    visible: bool,
    drawn: Option<(Cross, f32, i32, i32)>,
}

impl Overlay {
    pub fn new() -> Self {
        let class = wide("KnallfarbenCrosshair");
        let title = wide("Crosshair");
        let hwnd = unsafe {
            let instance = GetModuleHandleW(ptr::null());
            let mut wc: WNDCLASSW = mem::zeroed();
            wc.lpfnWndProc = Some(DefWindowProcW);
            wc.hInstance = instance;
            wc.lpszClassName = class.as_ptr();
            RegisterClassW(&wc);
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
                class.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                0,
                0,
                SIDE,
                SIDE,
                ptr::null_mut(),
                ptr::null_mut(),
                instance,
                ptr::null(),
            )
        };
        Self { hwnd, visible: false, drawn: None }
    }

    /// `native_aspect` is the width/height of the monitor itself. If the picture is stretched, the
    /// crosshair is drawn narrower, so that it has the right shape on the monitor.
    pub fn show(&mut self, cross: &Cross, native_aspect: f32) {
        let (w, h) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
        if self.hwnd.is_null() || h == 0 {
            return;
        }
        let mut scale = w as f32 / h as f32 / native_aspect;
        if (scale - 1.0).abs() < 0.02 {
            scale = 1.0;
        }
        let want = (cross.clone(), scale, w, h);
        if self.drawn.as_ref() != Some(&want) && self.draw(cross, scale, (w - SIDE) / 2, (h - SIDE) / 2) {
            self.drawn = Some(want);
        }
        unsafe {
            if !self.visible {
                ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
                self.visible = true;
            }
            // Stay above the game
            SetWindowPos(self.hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
    }

    pub fn hide(&mut self) {
        if self.visible {
            unsafe { ShowWindow(self.hwnd, SW_HIDE) };
            self.visible = false;
        }
    }

    fn draw(&self, cross: &Cross, scale: f32, x: i32, y: i32) -> bool {
        let img = render(cross, SIDE as usize, SIDE as usize, scale);
        unsafe {
            let mut info: BITMAPINFO = mem::zeroed();
            info.bmiHeader.biSize = mem::size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = SIDE;
            info.bmiHeader.biHeight = -SIDE; // top-down
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            let dc = CreateCompatibleDC(ptr::null_mut());
            let mut bits = ptr::null_mut();
            let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
            if bmp.is_null() || bits.is_null() {
                DeleteDC(dc);
                return false;
            }
            let target = slice::from_raw_parts_mut(bits as *mut u8, img.len());
            for (d, s) in target.chunks_exact_mut(4).zip(img.chunks_exact(4)) {
                d.copy_from_slice(&[s[2], s[1], s[0], s[3]]); // RGBA to BGRA
            }
            let old = SelectObject(dc, bmp);
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let (pos, size, from) = (POINT { x, y }, SIZE { cx: SIDE, cy: SIDE }, POINT { x: 0, y: 0 });
            let ok = UpdateLayeredWindow(self.hwnd, ptr::null_mut(), &pos, &size, dc, &from, 0, &blend, ULW_ALPHA) != 0;
            SelectObject(dc, old);
            DeleteObject(bmp);
            DeleteDC(dc);
            ok
        }
    }

    /// Handles the window messages of this thread
    pub fn pump(&self) {
        unsafe {
            let mut msg: MSG = mem::zeroed();
            while PeekMessageW(&mut msg, ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&msg);
            }
        }
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        if !self.hwnd.is_null() {
            unsafe { DestroyWindow(self.hwnd) };
        }
    }
}
