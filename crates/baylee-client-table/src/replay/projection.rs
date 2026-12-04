//! Selects the local replay worker for this platform.
use baylee_client_core::replay::{Header, Perspective, Tape, Verify};
use std::sync::atomic::{AtomicBool, AtomicU8};

#[cfg(any(
    test,
    feature = "embedded-host",
    target_arch = "wasm32",
    target_os = "android",
    target_os = "ios"
))]
pub use baylee_engine_local::replay::project;

/// The desktop host's projector, isolated behind a killable process boundary.
///
/// # Errors
///
/// Errs with the projector's reason, as text, when the record cannot be projected.
pub fn contained(
    record: &[u8],
    names: Vec<String>,
    mut header: Header,
    perspective: Perspective,
    verify: Verify,
    progress: &AtomicU8,
    cancel: &AtomicBool,
) -> Result<Tape, String> {
    header.perspective = baylee_client_core::replay::tape_perspective(perspective);
    header.seat = perspective.seat().get();
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        crate::host::process::projection::Projection {
            record: record.to_vec(),
            names,
            header,
            verify,
        }
        .project(progress, cancel)
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    project(record, names, header, perspective, verify, progress, cancel)
}
