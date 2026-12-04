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

    match easy_tailscale_ui::run(
        preview,
        easy_tailscale_app::desktop_read::read_daemon,
        easy_tailscale_app::desktop_read::read_pending_authorization,
        easy_tailscale_app::desktop_read::observe_enrollment,
        easy_tailscale_app::desktop_action::apply_local_action,
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Unable to start desktop: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(feature = "desktop"))]
fn main() {
    println!("EasyTailscale: core build; enable the desktop feature for the GUI.");
}
