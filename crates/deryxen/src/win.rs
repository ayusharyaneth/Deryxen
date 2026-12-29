//! Thin Win32 helpers used by the dock.

use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    DeleteObject, GetDC, GetDIBits, GetMonitorInfoW, MonitorFromPoint, ReleaseDC, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HDC, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowRect, MONITORINFOF_PRIMARY};

/// Logical-to-physical scaling factor for a window, clamped to sane values.
pub fn scale_for(hwnd: HWND) -> f32 {
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    if dpi == 0 {
        1.0
    } else {
        (dpi as f32 / 96.0).clamp(0.75, 4.0)
    }
}

/// Work area of the monitor containing `pt`, in physical pixels.
pub fn monitor_work_area(pt: POINT) -> RECT {
    unsafe {
        let mon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(mon, &mut info) != 0 {
            info.rcWork
        } else {
            RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
            }
        }
    }
}

/// True when `pt` lies on the primary monitor.
pub fn is_primary_monitor(pt: POINT) -> bool {
    unsafe {
        let mon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(mon, &mut info) == 0 {
            return true;
        }
        info.dwFlags & MONITORINFOF_PRIMARY != 0
    }
}

/// Current client rectangle of a window, in physical pixels.
pub fn window_rect(hwnd: HWND) -> RECT {
    unsafe {
        let mut r: RECT = std::mem::zeroed();
        GetWindowRect(hwnd, &mut r);
        r
    }
}

/// Copies the window's pixels into a freshly allocated BGRA buffer.
///
/// Returns `(width, height, buffer)` where the buffer is 32-bit BGRA in
/// top-down order.
pub fn capture_bgra(hwnd: HWND) -> Option<(i32, i32, Vec<u8>)> {
    let rect = window_rect(hwnd);
    let width = rect.right - rect.left;
    let height = rect.bottom - rect.top;
    if width <= 0 || height <= 0 {
        return None;
    }

    unsafe {
        let hdc_screen: HDC = GetDC(std::ptr::null_mut());
        if hdc_screen.is_null() {
            return None;
        }

        let hdc: HDC = GetDC(hwnd);
        if hdc.is_null() {
            ReleaseDC(std::ptr::null_mut(), hdc_screen);
            return None;
        }

        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height, // negative => top-down rows
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..std::mem::zeroed()
        };

        let mut buffer = vec![0u8; (width as usize) * (height as usize) * 4];
        let copied = GetDIBits(
            hdc,
            hwnd,
            0,
            height as u32,
            buffer.as_mut_ptr().cast(),
            &mut info,
            DIB_RGB_COLORS,
        );

        ReleaseDC(hwnd, hdc);

        if copied == 0 {
            None
        } else {
            Some((width, height, buffer))
        }
    }
}

/// Deletes a GDI object, ignoring null handles.
pub fn delete_object(obj: windows_sys::Win32::Graphics::Gdi::HGDIOBJ) {
    if !obj.is_null() {
        unsafe {
            DeleteObject(obj);
        }
    }
}
