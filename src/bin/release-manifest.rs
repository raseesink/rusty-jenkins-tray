use rusty_jenkins_tray::release::{manifest, service::unix_now};
use std::{io, process::ExitCode};

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match manifest::cli(&args, &mut io::stdout().lock(), &mut unix_now) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
