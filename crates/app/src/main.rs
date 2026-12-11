//! Application composition root.

#[cfg(feature = "desktop")]
fn main() -> std::process::ExitCode {
    use std::process::ExitCode;

    let args: Vec<_> = std::env::args_os().skip(1).collect();
    #[cfg(feature = "experimental-tray")]
    if args.len() == 1 && args[0] == "--desktop-settings" {
        return match easy_tailscale_ui::run_settings(
            easy_tailscale_app::desktop_read::read_daemon,
            easy_tailscale_app::desktop_read::read_pending_authorization,
            easy_tailscale_app::desktop_read::observe_enrollment,
            easy_tailscale_app::desktop_action::apply_local_action,
        ) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("Unable to start desktop settings: {error}");
                ExitCode::FAILURE
            }
        };
    }
    #[cfg(feature = "experimental-tray")]
    if args.len() == 1
        && (args[0] == "--experimental-tray" || args[0] == "--experimental-tray-notifications")
    {
        return match easy_tailscale_ui::run_experimental_tray(
            args[0] == "--experimental-tray-notifications",
            easy_tailscale_app::desktop_read::read_daemon,
            easy_tailscale_app::desktop_read::read_pending_authorization,
            easy_tailscale_app::desktop_read::observe_enrollment,
            easy_tailscale_app::desktop_action::apply_local_action,
        ) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("Unable to start experimental tray: {error}");
                ExitCode::FAILURE
            }
        };
    }
    let (preview, experimental_ipn) = match args.as_slice() {
        [] => (false, false),
        [arg] if arg == "--preview" => (true, false),
        [arg] if arg == "--experimental-ipn" => (false, true),
        _ => {
            eprintln!("Usage: easy-tailscale-app [--preview | --experimental-ipn]");
            return ExitCode::FAILURE;
        }
    };

    match easy_tailscale_ui::run(
        preview,
        easy_tailscale_app::desktop_read::read_daemon,
        easy_tailscale_app::desktop_read::read_pending_authorization,
        easy_tailscale_app::desktop_read::observe_enrollment,
        easy_tailscale_app::desktop_action::apply_local_action,
        experimental_ipn.then_some(easy_tailscale_app::desktop_ipn::observe),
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
