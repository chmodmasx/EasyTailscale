//! Application composition root.

#[cfg(feature = "desktop")]
fn main() -> std::process::ExitCode {
    use std::process::ExitCode;

    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let preview = match args.as_slice() {
        [] => false,
        [arg] if arg == "--preview" => true,
        _ => {
            eprintln!("Usage: easy-tailscale-app [--preview]");
            return ExitCode::FAILURE;
        }
    };

    match easy_tailscale_ui::run(preview, read_daemon) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Unable to start desktop: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(feature = "desktop")]
fn read_daemon() -> Result<
    (
        easy_tailscale_core::BackendState,
        easy_tailscale_core::Health,
    ),
    easy_tailscale_core::BackendError,
> {
    use easy_tailscale_core::StatusSource;
    let snapshot = easy_tailscale_tailscale_client::CliStatus.status()?;
    Ok((snapshot.state, snapshot.health))
}

#[cfg(not(feature = "desktop"))]
fn main() {
    println!("EasyTailscale: core build; enable the desktop feature for the GUI.");
}
