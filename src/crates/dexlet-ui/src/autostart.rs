//! Windows login autostart toggle (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`).

use dexlet_core::CoreResult;

/// Query whether the `"Dexlet"` autostart registry entry currently exists.
#[cfg(windows)]
pub fn is_autostart_enabled() -> bool {
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
    };

    let subkey = to_wide_null(r"Software\Microsoft\Windows\CurrentVersion\Run");
    let value_name = to_wide_null("Dexlet");
    let mut hkey: HKEY = std::ptr::null_mut();

    // SAFETY: `subkey` is null-terminated UTF-16 and `hkey` is a valid out-param.
    let status =
        unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) };
    if status != 0 {
        return false;
    }

    let mut data_len: u32 = 0;
    // SAFETY: `hkey` is valid; passing null buffer queries value existence/size.
    let query_status = unsafe {
        RegQueryValueExW(
            hkey,
            value_name.as_ptr(),
            std::ptr::null(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut data_len,
        )
    };
    // SAFETY: `hkey` was opened above and is closed exactly once.
    unsafe { RegCloseKey(hkey) };

    query_status == 0 && data_len > 0
}

/// Enable or disable Windows login autostart for the sibling `dexlet-overlay.exe`.
#[cfg(windows)]
pub fn set_autostart_enabled(enabled: bool) -> CoreResult<()> {
    use dexlet_core::CoreError;
    use windows_sys::Win32::Foundation::ERROR_FILE_NOT_FOUND;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
        KEY_SET_VALUE, REG_SZ,
    };

    let subkey = to_wide_null(r"Software\Microsoft\Windows\CurrentVersion\Run");
    let value_name = to_wide_null("Dexlet");
    let mut hkey: HKEY = std::ptr::null_mut();

    // SAFETY: `subkey` is null-terminated UTF-16 and `hkey` is a valid out-param.
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        )
    };
    if status != 0 {
        return Err(CoreError::Io(std::io::Error::from_raw_os_error(
            status as i32,
        )));
    }

    let result = if enabled {
        let exe_path = sibling_overlay_path()?;
        let quoted = format!("\"{}\"", exe_path.to_string_lossy());
        let wide_val = to_wide_null(&quoted);
        let byte_len = u32::try_from(wide_val.len() * std::mem::size_of::<u16>()).unwrap_or(0);
        // SAFETY: `hkey` is valid and `wide_val` is valid UTF-16 for `byte_len` bytes.
        let set_status = unsafe {
            RegSetValueExW(
                hkey,
                value_name.as_ptr(),
                0,
                REG_SZ,
                wide_val.as_ptr().cast::<u8>(),
                byte_len,
            )
        };
        if set_status == 0 {
            Ok(())
        } else {
            Err(CoreError::Io(std::io::Error::from_raw_os_error(
                set_status as i32,
            )))
        }
    } else {
        // SAFETY: `hkey` and `value_name` are valid.
        let del_status = unsafe { RegDeleteValueW(hkey, value_name.as_ptr()) };
        if del_status == 0 || del_status == ERROR_FILE_NOT_FOUND {
            Ok(())
        } else {
            Err(CoreError::Io(std::io::Error::from_raw_os_error(
                del_status as i32,
            )))
        }
    };

    // SAFETY: `hkey` was opened above and is closed exactly once.
    unsafe { RegCloseKey(hkey) };
    result
}

#[cfg(windows)]
fn sibling_overlay_path() -> CoreResult<std::path::PathBuf> {
    let current = std::env::current_exe()?;
    let dir = current.parent().ok_or_else(|| {
        dexlet_core::CoreError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "could not resolve executable directory",
        ))
    })?;
    Ok(dir.join("dexlet-overlay.exe"))
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Non-Windows no-op fallback.
#[cfg(not(windows))]
pub fn is_autostart_enabled() -> bool {
    false
}

/// Non-Windows no-op fallback.
#[cfg(not(windows))]
pub fn set_autostart_enabled(_enabled: bool) -> CoreResult<()> {
    Ok(())
}
