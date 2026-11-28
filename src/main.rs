#![cfg_attr(all(target_os = "windows", not(test)), windows_subsystem = "windows")]

use rusty_jenkins_tray::desktop::DesktopError;
use std::io::Write;

fn main() -> std::process::ExitCode {
    match rusty_jenkins_tray::desktop::LaunchOptions::parse(std::env::args_os().skip(1).collect())
        .and_then(rusty_jenkins_tray::desktop::run)
    {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            report_launch_failure(error);
            std::process::ExitCode::FAILURE
        }
    }
}

fn report_launch_failure(error: DesktopError) {
    let mut stderr = std::io::stderr();
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::io::AsRawHandle;

        let handle = stderr.as_raw_handle();
        if handle.is_null() || handle.addr() == usize::MAX {
            rfd::MessageDialog::new()
                .set_title("Rusty Jenkins Tray")
                .set_description(error.to_string())
                .set_level(rfd::MessageLevel::Error)
                .show();
            return;
        }
    }
    let _ = writeln!(stderr, "{error}");
}
