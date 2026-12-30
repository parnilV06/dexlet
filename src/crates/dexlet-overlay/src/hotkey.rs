//! Global show/hide hotkey registered on a dedicated Win32 message thread.
//!
//! `RegisterHotKey` with a null window posts `WM_HOTKEY` to the calling
//! thread's message queue, so a small thread pumps `GetMessageW` and forwards
//! each press to the overlay's `winit` event loop proxy.

use std::thread::JoinHandle;

use dexlet_core::ToggleHotkey;

/// Raw Win32 modifier flags and virtual-key code for a preset.
///
/// Kept as plain `u32` values so the mapping can be unit-tested on every OS.
pub fn key_combo(preset: ToggleHotkey) -> Option<(u32, u32)> {
    const MOD_ALT: u32 = 0x0001;
    const MOD_CONTROL: u32 = 0x0002;
    const MOD_SHIFT: u32 = 0x0004;
    const VK_D: u32 = 0x44;
    const VK_SPACE: u32 = 0x20;
    const VK_X: u32 = 0x58;

    match preset {
        ToggleHotkey::CtrlAltD => Some((MOD_CONTROL | MOD_ALT, VK_D)),
        ToggleHotkey::CtrlAltSpace => Some((MOD_CONTROL | MOD_ALT, VK_SPACE)),
        ToggleHotkey::AltShiftD => Some((MOD_ALT | MOD_SHIFT, VK_D)),
        ToggleHotkey::CtrlShiftX => Some((MOD_CONTROL | MOD_SHIFT, VK_X)),
        ToggleHotkey::Off => None,
    }
}

/// Owns the background hotkey thread and unregisters the hotkey on drop.
pub struct HotkeyService {
    registered: bool,
    handle: Option<JoinHandle<()>>,
    #[cfg(windows)]
    thread_id: Option<u32>,
}

impl HotkeyService {
    /// Register `preset` and invoke `on_toggle` from the message thread on each press.
    ///
    /// A failed registration (for example, the shortcut is already taken by
    /// another app) returns a service with `registered() == false`; it never panics.
    pub fn start(preset: ToggleHotkey, on_toggle: impl Fn() + Send + 'static) -> Self {
        if key_combo(preset).is_none() {
            return Self {
                registered: false,
                handle: None,
                #[cfg(windows)]
                thread_id: None,
            };
        }

        #[cfg(windows)]
        {
            spawn_win32_hotkey(preset, Box::new(on_toggle))
        }

        #[cfg(not(windows))]
        {
            let _ = on_toggle;
            Self {
                registered: false,
                handle: None,
            }
        }
    }

    /// Returns `true` when the hotkey was registered successfully.
    pub const fn registered(&self) -> bool {
        self.registered
    }

    /// Stop the message thread and unregister the hotkey cleanly.
    pub fn stop(&mut self) {
        #[cfg(windows)]
        {
            use windows_sys::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_QUIT};

            if let Some(handle) = self.handle.take() {
                if let Some(tid) = self.thread_id.take() {
                    // SAFETY: posts `WM_QUIT` to the hotkey thread, which then unregisters and exits.
                    unsafe {
                        PostThreadMessageW(tid, WM_QUIT, 0, 0);
                    }
                }
                let _ = handle.join();
            }
        }
        #[cfg(not(windows))]
        {
            self.handle = None;
        }
        self.registered = false;
    }
}

impl Drop for HotkeyService {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(windows)]
fn spawn_win32_hotkey(preset: ToggleHotkey, on_toggle: Box<dyn Fn() + Send>) -> HotkeyService {
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetMessageW, PeekMessageW, MSG, PM_NOREMOVE, WM_HOTKEY,
    };

    const HOTKEY_ID: i32 = 0x0DE1;

    let Some((mods, vk)) = key_combo(preset) else {
        return HotkeyService {
            registered: false,
            handle: None,
            thread_id: None,
        };
    };

    let (ready_tx, ready_rx) = mpsc::sync_channel::<(u32, bool)>(1);
    let spawned = thread::Builder::new()
        .name("dexlet-hotkey".to_owned())
        .spawn(move || {
            // SAFETY: `GetCurrentThreadId` has no preconditions.
            let tid = unsafe { GetCurrentThreadId() };
            // SAFETY: null `hwnd` ties the hotkey to this thread's message queue.
            let ok = unsafe { RegisterHotKey(std::ptr::null_mut(), HOTKEY_ID, mods, vk) };
            if ok == 0 {
                let _ = ready_tx.send((tid, false));
                return;
            }
            // Force the thread message queue to exist before `stop()` can post to it.
            let mut msg: MSG = unsafe { std::mem::zeroed() };
            // SAFETY: `msg` is a valid stack out-parameter.
            unsafe {
                PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_NOREMOVE);
            }
            let _ = ready_tx.send((tid, true));

            loop {
                // SAFETY: `msg` is a valid stack out-parameter; null `hwnd` reads thread messages.
                let ret = unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) };
                if ret <= 0 {
                    break;
                }
                if msg.message == WM_HOTKEY && msg.wParam == HOTKEY_ID as usize {
                    on_toggle();
                }
            }
            // SAFETY: unregisters the hotkey registered above on this same thread.
            unsafe {
                UnregisterHotKey(std::ptr::null_mut(), HOTKEY_ID);
            }
        });

    match spawned {
        Ok(handle) => match ready_rx.recv_timeout(Duration::from_millis(750)) {
            Ok((tid, true)) => HotkeyService {
                registered: true,
                handle: Some(handle),
                thread_id: Some(tid),
            },
            Ok((_tid, false)) => {
                let _ = handle.join();
                HotkeyService {
                    registered: false,
                    handle: None,
                    thread_id: None,
                }
            }
            Err(_) => {
                // Thread did not report in time: keep the handle so `stop()` can join it.
                HotkeyService {
                    registered: false,
                    handle: Some(handle),
                    thread_id: None,
                }
            }
        },
        Err(_) => HotkeyService {
            registered: false,
            handle: None,
            thread_id: None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_combos_match_presets_and_off_is_none() {
        assert_eq!(key_combo(ToggleHotkey::CtrlAltD), Some((0x0003, 0x44)));
        assert_eq!(key_combo(ToggleHotkey::CtrlAltSpace), Some((0x0003, 0x20)));
        assert_eq!(key_combo(ToggleHotkey::AltShiftD), Some((0x0005, 0x44)));
        assert_eq!(key_combo(ToggleHotkey::CtrlShiftX), Some((0x0006, 0x58)));
        assert_eq!(key_combo(ToggleHotkey::Off), None);
    }

    #[test]
    fn off_service_is_not_registered() {
        let service = HotkeyService::start(ToggleHotkey::Off, || {});
        assert!(!service.registered());
    }
}
