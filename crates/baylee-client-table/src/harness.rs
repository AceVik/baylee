//! What the dev-control harness's environment says to the parts of the client
//! below it (the harness itself, `crate::devctl`, stands above the table and
//! the lobby, which it drives).

/// `BAYLEE_DEV_PASSIVE=1`: a window to be watched, not touched. It opens
/// without the focus and lets the real pointer through (hit testing off),
/// so the owner can watch an agent's checks while using the machine without
/// a stray hover or click landing in them. Dev-control's injected input is
/// unaffected: it never came from the OS. It stays behind the owner's
/// windows and comes above them only while it captures
/// (`window::lift_while_capturing`), and it closes itself when nothing has
/// been asked of it for a while (`devctl::idle_exit`).
pub fn passive() -> bool {
    std::env::var("BAYLEE_DEV_PASSIVE").is_ok_and(|v| v == "1")
}

/// Offline reviews use only local card pictures and the compiled card text.
pub fn offline_pictures() -> bool {
    passive() && (std::env::var_os("BAYLEE_DEV_WORLDS").is_some() || plane_port().is_some())
}

/// Only a passive harness may substitute a loopback copy of the public files.
pub(crate) fn plane_port() -> Option<u16> {
    passive().then(|| std::env::var("BAYLEE_DEV_PLANE_PORT").ok()?.parse().ok())?
}
