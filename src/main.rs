#![windows_subsystem = "windows"]

mod battery;
mod icon;
mod language;
mod startup;
mod tray;

fn main() -> std::process::ExitCode {
    let lang = language::Language::current();
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--status")) {
        return match battery::read() {
            Ok(r) => {
                println!("{}", lang.reading(r));
                std::process::ExitCode::SUCCESS
            }
            Err(e) => {
                println!("{}", lang.error(e));
                std::process::ExitCode::FAILURE
            }
        };
    }
    if let Err(e) = tray::run() {
        let message = lang.text(
            "Could not start Keychron Battery Tray.",
            "No se pudo iniciar Keychron Battery Tray.",
        );
        tray::show_error(&format!("{message}\n{e}"));
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}
