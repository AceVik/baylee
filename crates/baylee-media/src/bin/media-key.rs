//! Interactive, operator-only initialization of the media signing trust anchor.
//! Never use this command in a workflow or pass it key material on the command line.

#[cfg(target_os = "macos")]
#[path = "media_key/mod.rs"]
mod setup;

fn main() -> std::process::ExitCode {
    #[cfg(target_os = "macos")]
    {
        setup::run()
    }
    #[cfg(not(target_os = "macos"))]
    {
        eprintln!("Die Schlüsseleinrichtung benötigt ein lokales macOS-Terminal.");
        std::process::ExitCode::FAILURE
    }
}
