fn main() -> std::process::ExitCode {
    match rusty_jenkins_tray::windows_package::cli(std::env::args_os().skip(1).collect()) {
        Ok(message) => {
            println!("{message}");
            std::process::ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::FAILURE
        }
    }
}
