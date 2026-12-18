use crate::battery::{Error, Reading};
use std::{io, ptr::null_mut};
use windows_sys::{
    Win32::{Globalization::GetUserDefaultUILanguage, System::Registry::*},
    core::w,
};

const KEY: *const u16 = w!("Software\\KeychronBatteryTray");
const VALUE: *const u16 = w!("Language");

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Language {
    English,
    Spanish,
}

// None follows the current user's display language. No registry writes on launch.
pub fn preference() -> Option<Language> {
    let mut value = 0u32;
    let mut size = size_of::<u32>() as u32;
    let code = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            KEY,
            VALUE,
            RRF_RT_REG_DWORD,
            null_mut(),
            (&raw mut value).cast(),
            &mut size,
        )
    };
    match (code, value) {
        (0, 1) => Some(Language::English),
        (0, 2) => Some(Language::Spanish),
        _ => None,
    }
}

pub fn save(choice: Option<Language>) -> io::Result<()> {
    let value: u32 = match choice {
        None => 0,
        Some(Language::English) => 1,
        Some(Language::Spanish) => 2,
    };
    let code = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            KEY,
            VALUE,
            REG_DWORD,
            (&raw const value).cast(),
            size_of::<u32>() as u32,
        )
    };
    if code == 0 {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(code as i32))
    }
}

impl Language {
    pub fn current() -> Self {
        preference().unwrap_or_else(|| Self::from_windows_id(unsafe { GetUserDefaultUILanguage() }))
    }

    fn from_windows_id(id: u16) -> Self {
        // PRIMARYLANGID uses the low ten bits, shared by every Spanish locale.
        if id & 0x03ff == 0x0a {
            Self::Spanish
        } else {
            Self::English
        }
    }

    pub fn text(self, english: &'static str, spanish: &'static str) -> &'static str {
        match self {
            Self::English => english,
            Self::Spanish => spanish,
        }
    }

    pub fn reading(self, r: Reading) -> String {
        let link = if r.wireless {
            self.text("2.4 GHz", "2,4 GHz")
        } else {
            "USB"
        };
        let charge = if r.charging {
            self.text(" · Charging", " · Cargando")
        } else {
            ""
        };
        format!(
            "{} · {}{}{} · {}",
            r.model(),
            r.percent,
            self.text("%", " %"),
            charge,
            link
        )
    }

    pub fn error(self, error: Error) -> &'static str {
        match error {
            Error::Missing => self.text(
                "Connect the receiver or mouse via USB",
                "Conecta el receptor o el ratón por USB",
            ),
            Error::Asleep => self.text(
                "Mouse asleep or disconnected",
                "Ratón en reposo o desconectado",
            ),
            Error::Busy => self.text(
                "Could not access the HID device",
                "No se pudo acceder al dispositivo HID",
            ),
            Error::Timeout => self.text(
                "No response · Move the mouse and refresh",
                "Sin respuesta · Mueve el ratón y actualiza",
            ),
            Error::Invalid => self.text("Invalid battery reading", "Lectura de batería no válida"),
            Error::Unsupported => {
                self.text("Unsupported mouse model", "Modelo de ratón no compatible")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Language::*;

    #[test]
    fn windows_display_language_and_fallback() {
        for id in [0x040a, 0x080a, 0x0c0a, 0x2c0a, 0x580a] {
            assert_eq!(Language::from_windows_id(id), Spanish);
        }
        for id in [0x0409, 0x0809, 0x040c, 0x0411, 0] {
            assert_eq!(Language::from_windows_id(id), English);
        }
    }

    #[test]
    fn formats_both_languages_and_connections() {
        let mut r = Reading {
            product: 0xd09d,
            percent: 54,
            wireless: true,
            charging: false,
        };
        assert_eq!(English.reading(r), "Keychron G6 HE 8K · 54% · 2.4 GHz");
        assert_eq!(Spanish.reading(r), "Keychron G6 HE 8K · 54 % · 2,4 GHz");
        r.wireless = false;
        r.charging = true;
        assert_eq!(
            English.reading(r),
            "Keychron G6 HE 8K · 54% · Charging · USB"
        );
        assert_eq!(
            Spanish.reading(r),
            "Keychron G6 HE 8K · 54 % · Cargando · USB"
        );
    }

    #[test]
    fn both_languages_fit_the_tooltip() {
        for e in [
            Error::Missing,
            Error::Asleep,
            Error::Busy,
            Error::Timeout,
            Error::Invalid,
            Error::Unsupported,
        ] {
            assert_ne!(Spanish.error(e), English.error(e));
            for lang in [Spanish, English] {
                assert!(
                    format!("Keychron · {}", lang.error(e))
                        .encode_utf16()
                        .count()
                        < 128
                );
            }
        }
    }
}
