fn main() -> std::process::ExitCode {
    match rusty_jenkins_tray::desktop::LaunchOptions::parse(std::env::args_os().skip(1).collect())
        .and_then(rusty_jenkins_tray::desktop::run)
    {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::FAILURE
        }
    }
}
