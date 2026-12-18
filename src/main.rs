#![windows_subsystem = "windows"]

mod battery;
mod icon;
mod startup;
mod tray;

fn main() -> std::process::ExitCode {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--status")) {
        return match battery::read() {
            Ok(r) => {
                println!("{}", r.description());
                std::process::ExitCode::SUCCESS
            }
            Err(e) => {
                println!("{}", e.description());
                std::process::ExitCode::FAILURE
            }
        };
    }
    if let Err(e) = tray::run() {
        tray::show_error(&format!("No se pudo iniciar Keychron Battery Tray.\n{e}"));
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}
