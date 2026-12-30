//! Windows 11 (`win32`) implementation of [`PlatformTracker`].

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::Path;
use std::time::Duration;

use windows_sys::Win32::Foundation::{CloseHandle, HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows_sys::Win32::System::SystemInformation::GetTickCount64;
use windows_sys::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows_sys::Win32::UI::Shell::{
    SHQueryUserNotificationState, QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetCursorPos, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect,
    GetWindowThreadProcessId, IsZoomed, GWL_STYLE, WS_CAPTION, WS_THICKFRAME,
};

use super::{
    human_display_name, is_true_fullscreen, ActiveWindowInfo, FullscreenWindowInfo,
    NotificationState, PlatformTracker,
};

/// Win32-backed [`PlatformTracker`] for Windows 11.
#[derive(Debug, Default, Clone, Copy)]
pub struct Win32PlatformTracker;

impl PlatformTracker for Win32PlatformTracker {
    fn active_window(&self) -> Option<ActiveWindowInfo> {
        // SAFETY: `GetForegroundWindow` takes no pointers and returns null if none.
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.is_null() {
            return None;
        }

        let exe_name = window_exe_name(hwnd)?;
        let display_name = human_display_name(&exe_name);
        Some(ActiveWindowInfo {
            exe_name,
            display_name,
        })
    }

    fn idle_duration(&self) -> Duration {
        let mut info = LASTINPUTINFO {
            cbSize: u32::try_from(std::mem::size_of::<LASTINPUTINFO>()).unwrap_or(8),
            dwTime: 0,
        };

        // SAFETY: `info` is properly initialized with `cbSize`.
        let ok = unsafe { GetLastInputInfo(&mut info) };
        if ok == 0 {
            return Duration::ZERO;
        }

        // Use `GetTickCount64` and wrap-safe 32-bit subtraction on the low 32 bits
        // so `LASTINPUTINFO.dwTime` (~49.7-day rollover) never underflows.
        // SAFETY: `GetTickCount64` has no preconditions.
        let now_ms = unsafe { GetTickCount64() };
        let now_low = now_ms as u32;
        let elapsed_ms = now_low.wrapping_sub(info.dwTime);
        Duration::from_millis(u64::from(elapsed_ms))
    }

    fn cursor_position(&self) -> Option<(i32, i32)> {
        let mut pt = POINT { x: 0, y: 0 };
        // SAFETY: `pt` is a valid stack out-parameter.
        let ok = unsafe { GetCursorPos(&mut pt) };
        if ok == 0 {
            None
        } else {
            Some((pt.x, pt.y))
        }
    }

    fn is_foreground_fullscreen(&self) -> bool {
        // SAFETY: `GetForegroundWindow` takes no pointers.
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.is_null() {
            return false;
        }

        let class_name = window_class_name(hwnd).unwrap_or_default();
        let exe_name = window_exe_name(hwnd);

        let mut pid: u32 = 0;
        // SAFETY: `hwnd` is non-null and `pid` is a valid stack out-parameter.
        unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
        // SAFETY: `GetCurrentProcessId` has no preconditions.
        let own_pid = unsafe { GetCurrentProcessId() };
        let is_own_process = pid != 0 && pid == own_pid;

        // SAFETY: `hwnd` is non-null.
        let style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } as u32;
        let has_caption = (style & WS_CAPTION) == WS_CAPTION;
        let has_thick_frame = (style & WS_THICKFRAME) != 0;
        // SAFETY: `hwnd` is non-null.
        let is_zoomed = unsafe { IsZoomed(hwnd) } != 0;

        let covers_full_monitor = covers_full_monitor(hwnd);

        let info = FullscreenWindowInfo {
            class_name,
            exe_name,
            is_own_process,
            is_zoomed,
            has_caption,
            has_thick_frame,
            covers_full_monitor,
            notification_state: query_notification_state(),
        };
        is_true_fullscreen(&info)
    }
}

fn window_class_name(hwnd: HWND) -> Option<String> {
    let mut class_buf = [0u16; 128];
    // SAFETY: `hwnd` is non-null and `class_buf` length is bounded.
    let len = unsafe { GetClassNameW(hwnd, class_buf.as_mut_ptr(), class_buf.len() as i32) };
    if len <= 0 {
        return None;
    }
    Some(
        OsString::from_wide(&class_buf[..len as usize])
            .to_string_lossy()
            .into_owned(),
    )
}

fn window_exe_name(hwnd: HWND) -> Option<String> {
    let mut pid: u32 = 0;
    // SAFETY: `hwnd` is non-null and `pid` is a valid stack out-parameter.
    unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
    if pid == 0 {
        return None;
    }

    // SAFETY: `OpenProcess` with `PROCESS_QUERY_LIMITED_INFORMATION` is read-only.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return None;
    }

    let mut buffer = vec![0u16; 1024];
    let mut size = u32::try_from(buffer.len()).unwrap_or(u32::MAX);
    // SAFETY: `handle` is valid and `buffer` has `size` UTF-16 elements available.
    let ok = unsafe { QueryFullProcessImageNameW(handle, 0, buffer.as_mut_ptr(), &mut size) };
    // SAFETY: `handle` was successfully opened above and is closed exactly once.
    unsafe { CloseHandle(handle) };

    if ok == 0 || size == 0 {
        return None;
    }

    let full_path = OsString::from_wide(&buffer[..size as usize]);
    Path::new(&full_path)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| !name.is_empty())
}

fn covers_full_monitor(hwnd: HWND) -> bool {
    let mut win_rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    // SAFETY: `hwnd` is non-null and `win_rect` is valid.
    if unsafe { GetWindowRect(hwnd, &mut win_rect) } == 0 {
        return false;
    }

    // SAFETY: `hwnd` is non-null.
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    if monitor.is_null() {
        return false;
    }

    let mut monitor_info = MONITORINFO {
        cbSize: u32::try_from(std::mem::size_of::<MONITORINFO>()).unwrap_or(40),
        rcMonitor: RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        rcWork: RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        dwFlags: 0,
    };
    // SAFETY: `monitor` is non-null and `monitor_info.cbSize` is initialized.
    if unsafe { GetMonitorInfoW(monitor, &mut monitor_info) } == 0 {
        return false;
    }

    let m = monitor_info.rcMonitor;
    win_rect.left <= m.left
        && win_rect.top <= m.top
        && win_rect.right >= m.right
        && win_rect.bottom >= m.bottom
}

fn query_notification_state() -> NotificationState {
    let mut state = 0;
    // SAFETY: `state` is a valid stack out-parameter; the call returns an HRESULT.
    let hr = unsafe { SHQueryUserNotificationState(&mut state) };
    if hr < 0 {
        return NotificationState::Other;
    }
    match state {
        QUNS_RUNNING_D3D_FULL_SCREEN => NotificationState::D3dFullScreen,
        QUNS_BUSY => NotificationState::Busy,
        _ => NotificationState::Other,
    }
}
