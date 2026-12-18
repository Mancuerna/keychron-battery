use std::{io, os::windows::ffi::OsStrExt, ptr::null_mut};
use windows_sys::{Win32::System::Registry::*, core::w};

const RUN: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const NAME: *const u16 = w!("KeychronBatteryTray");

pub fn enabled() -> bool {
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN,
            NAME,
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            null_mut(),
        ) == 0
    }
}

// This is called only after an explicit click in the tray menu.
pub fn toggle() -> io::Result<()> {
    let code = if enabled() {
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME) }
    } else {
        let path = std::env::current_exe()?;
        let command: Vec<u16> = std::iter::once(34)
            .chain(path.as_os_str().encode_wide())
            .chain([34, 0])
            .collect();
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN,
                NAME,
                REG_SZ,
                command.as_ptr().cast(),
                (command.len() * 2) as u32,
            )
        }
    };
    if code == 0 {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(code as i32))
    }
}
