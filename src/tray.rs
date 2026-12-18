use crate::{
    battery, icon,
    language::{self, Language},
    startup,
};
use std::{
    cell::{Cell, OnceCell},
    io,
    mem::size_of,
    ptr::{null, null_mut},
    sync::mpsc::{self, Receiver, SyncSender},
    thread,
    time::Duration,
};
use windows_sys::{
    Win32::{
        Foundation::*,
        System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::w,
};

const NIN_KEYSELECT: u32 = NIN_SELECT | 1; // shellapi.h
const TRAY: u32 = WM_APP + 1;
const UPDATED: u32 = WM_APP + 2;
const REFRESH: usize = 1;
const STARTUP: usize = 2;
const EXIT: usize = 3;
const AUTO: usize = 4;
const ENGLISH: usize = 5;
const SPANISH: usize = 6;
type Status = Result<battery::Reading, battery::Error>;

struct App {
    status: Cell<Option<Status>>,
    results: Receiver<Status>,
    refresh: SyncSender<()>,
    taskbar_created: u32,
}

thread_local! { static APP: OnceCell<App> = const { OnceCell::new() }; }

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

pub fn show_error(message: &str) {
    unsafe {
        MessageBoxW(
            null_mut(),
            wide(message).as_ptr(),
            w!("Keychron Battery Tray"),
            MB_ICONERROR,
        );
    }
}

impl App {
    fn start(hwnd: HWND) -> io::Result<Self> {
        let (send, results) = mpsc::channel();
        let (refresh, requests) = mpsc::sync_channel(1);
        // HWND is an opaque window identifier. Only the UI thread manages this window.
        let target = hwnd as usize;
        thread::Builder::new()
            .name("battery".into())
            .spawn(move || {
                loop {
                    let status = battery::read();
                    let seconds = if status.is_ok() { 60 } else { 15 };
                    if send.send(status).is_err() {
                        break;
                    }
                    if unsafe { PostMessageW(target as HWND, UPDATED, 0, 0) } == 0 {
                        break;
                    }
                    if requests.recv_timeout(Duration::from_secs(seconds))
                        == Err(mpsc::RecvTimeoutError::Disconnected)
                    {
                        break;
                    }
                }
            })?;
        Ok(Self {
            status: Cell::new(None),
            results,
            refresh,
            taskbar_created: unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) },
        })
    }

    fn label(&self, lang: Language) -> String {
        match self.status.get() {
            Some(Ok(r)) => lang.reading(r),
            Some(Err(e)) => format!("Keychron · {}", lang.error(e)),
            None => lang
                .text(
                    "Keychron · Checking battery…",
                    "Keychron · Consultando batería…",
                )
                .into(),
        }
    }

    fn notify(&self, hwnd: HWND) {
        let reading = self.status.get().and_then(Result::ok);
        // Render at the taskbar's pixel size to keep the numerals sharp.
        let size = unsafe { GetSystemMetrics(SM_CXSMICON) }.clamp(16, 128);
        let face = reading.map_or(icon::Face::Waiting, |r| {
            icon::Face::Level(r.percent, r.charging)
        });
        let pixels = icon::dib(size as u32, face);
        let mut data = identity(hwnd);
        data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP;
        data.uCallbackMessage = TRAY;
        for (out, ch) in data.szTip[..127]
            .iter_mut()
            .zip(self.label(Language::current()).encode_utf16())
        {
            *out = ch;
        }
        // Explorer copies the icon. Recreate it after an Explorer restart or failed add.
        unsafe {
            data.hIcon = CreateIconFromResourceEx(
                pixels.as_ptr(),
                pixels.len() as u32,
                1,
                0x30000,
                size,
                size,
                0,
            );
            if data.hIcon.is_null() {
                return;
            }
            if Shell_NotifyIconW(NIM_MODIFY, &data) == 0 && Shell_NotifyIconW(NIM_ADD, &data) != 0 {
                data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
                Shell_NotifyIconW(NIM_SETVERSION, &data);
            }
            DestroyIcon(data.hIcon);
        }
    }

    fn menu(&self, hwnd: HWND, coords: WPARAM) {
        let mut pt = POINT {
            x: coords as i16 as i32,
            y: (coords >> 16) as i16 as i32,
        };
        let lang = Language::current();
        let checked = if startup::enabled() {
            MF_CHECKED
        } else {
            MF_UNCHECKED
        };
        let action = unsafe {
            if pt.x == -1 && pt.y == -1 {
                GetCursorPos(&mut pt);
            }
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return;
            }
            AppendMenuW(
                menu,
                MF_STRING | MF_GRAYED,
                0,
                wide(&self.label(lang)).as_ptr(),
            );
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(
                menu,
                MF_STRING,
                REFRESH,
                wide(lang.text("&Refresh now", "&Actualizar ahora")).as_ptr(),
            );
            AppendMenuW(
                menu,
                MF_STRING | checked,
                STARTUP,
                wide(lang.text("&Start with Windows", "&Iniciar con Windows")).as_ptr(),
            );
            let languages = language_menu(lang, language::preference());
            if !languages.is_null()
                && AppendMenuW(
                    menu,
                    MF_POPUP,
                    languages as usize,
                    wide(lang.text("&Language", "Idio&ma")).as_ptr(),
                ) == 0
            {
                DestroyMenu(languages);
            }
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(
                menu,
                MF_STRING,
                EXIT,
                wide(lang.text("E&xit", "&Salir")).as_ptr(),
            );
            SetForegroundWindow(hwnd);
            let choice = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_RIGHTALIGN | TPM_BOTTOMALIGN,
                pt.x,
                pt.y,
                0,
                hwnd,
                null(),
            );
            DestroyMenu(menu);
            PostMessageW(hwnd, WM_NULL, 0, 0);
            choice as usize
        };
        match action {
            REFRESH => {
                let _ = self.refresh.try_send(());
            }
            STARTUP => {
                if let Err(e) = startup::toggle() {
                    let message = lang.text(
                        "Could not change the startup setting.",
                        "No se pudo cambiar el inicio automático.",
                    );
                    show_error(&format!("{message}\n{e}"));
                }
            }
            AUTO | ENGLISH | SPANISH => {
                let choice = match action {
                    ENGLISH => Some(Language::English),
                    SPANISH => Some(Language::Spanish),
                    _ => None,
                };
                if let Err(e) = language::save(choice) {
                    let message = lang.text(
                        "Could not save your language preference.",
                        "No se pudo guardar el idioma.",
                    );
                    show_error(&format!("{message}\n{e}"));
                } else {
                    self.notify(hwnd);
                }
            }
            EXIT => unsafe {
                DestroyWindow(hwnd);
            },
            _ => {}
        }
    }

    fn handle(&self, hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> bool {
        match msg {
            UPDATED => {
                if let Some(value) = self.results.try_iter().last() {
                    self.status.set(Some(value));
                    self.notify(hwnd);
                }
            }
            TRAY => {
                if matches!(
                    lp as u16 as u32,
                    WM_CONTEXTMENU | NIN_SELECT | NIN_KEYSELECT
                ) {
                    self.menu(hwnd, wp);
                }
            }
            WM_SETTINGCHANGE => {
                self.notify(hwnd);
                return false;
            }
            WM_DESTROY => unsafe {
                Shell_NotifyIconW(NIM_DELETE, &identity(hwnd));
                PostQuitMessage(0);
            },
            _ if msg != 0 && msg == self.taskbar_created => self.notify(hwnd),
            _ => return false,
        }
        true
    }
}

// On successful attachment the parent menu owns and destroys the submenu.
fn language_menu(lang: Language, selected: Option<Language>) -> HMENU {
    let menu = unsafe { CreatePopupMenu() };
    if !menu.is_null() {
        for (id, choice, label) in [
            (
                AUTO,
                None,
                lang.text("&Automatic (Windows)", "&Automático (Windows)"),
            ),
            (ENGLISH, Some(Language::English), "&English"),
            (SPANISH, Some(Language::Spanish), "E&spañol"),
        ] {
            let flags = if selected == choice {
                MF_CHECKED
            } else {
                MF_UNCHECKED
            };
            unsafe {
                AppendMenuW(menu, MF_STRING | flags, id, wide(label).as_ptr());
            }
        }
    }
    menu
}

fn identity(hwnd: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        ..Default::default()
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if APP.with(|app| app.get().is_some_and(|a| a.handle(hwnd, msg, wp, lp))) {
        return 0;
    }
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}

pub fn run() -> io::Result<()> {
    // A hidden top-level window receives TaskbarCreated broadcasts. A message-only window would not.
    unsafe {
        let mutex = CreateMutexW(null(), 0, w!("Local\\KeychronBatteryTray.Singleton"));
        if mutex.is_null() {
            return Err(io::Error::last_os_error());
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            CloseHandle(mutex);
            return Ok(());
        }
        let class = WNDCLASSW {
            hInstance: GetModuleHandleW(null()),
            lpszClassName: w!("KeychronBatteryTrayWindow"),
            lpfnWndProc: Some(window_proc),
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err(io::Error::last_os_error());
        }
        let hwnd = CreateWindowExW(
            0,
            class.lpszClassName,
            w!("Keychron Battery Tray"),
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            class.hInstance,
            null(),
        );
        if hwnd.is_null() {
            return Err(io::Error::last_os_error());
        }
        let app = App::start(hwnd)?;
        APP.with(|slot| slot.get_or_init(|| app).notify(hwnd));
        let mut msg = MSG::default();
        loop {
            match GetMessageW(&mut msg, null_mut(), 0, 0) {
                -1 => return Err(io::Error::last_os_error()),
                0 => break,
                _ => {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        }
        CloseHandle(mutex);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_menu_shows_the_selected_language_and_localized_automatic_label() {
        for (lang, selected, checked, automatic) in [
            (Language::English, None, AUTO, "&Automatic (Windows)"),
            (
                Language::Spanish,
                Some(Language::Spanish),
                SPANISH,
                "&Automático (Windows)",
            ),
            (
                Language::English,
                Some(Language::English),
                ENGLISH,
                "&Automatic (Windows)",
            ),
        ] {
            let menu = language_menu(lang, selected);
            assert!(!menu.is_null());
            unsafe {
                assert_eq!(GetMenuItemCount(menu), 3);
                for (id, label) in [
                    (AUTO, automatic),
                    (ENGLISH, "&English"),
                    (SPANISH, "E&spañol"),
                ] {
                    let mut buf = [0u16; 64];
                    let n = GetMenuStringW(
                        menu,
                        id as u32,
                        buf.as_mut_ptr(),
                        buf.len() as i32,
                        MF_BYCOMMAND,
                    );
                    assert_eq!(String::from_utf16_lossy(&buf[..n as usize]), label);
                    let state = GetMenuState(menu, id as u32, MF_BYCOMMAND);
                    assert_eq!(state & MF_CHECKED != 0, id == checked);
                }
                DestroyMenu(menu);
            }
        }
    }
}
