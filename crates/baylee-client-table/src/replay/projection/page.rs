//! Tapes made between two frames.
use super::{Answer, Work};
use baylee_client_core::replay::Tape;
use bevy::platform::time::Instant;
use std::sync::Arc;
use std::time::Duration;

/// Reads a tape as a gateway sends it, once the frame that asked is drawn.
pub fn read(gzip: Arc<Vec<u8>>, answer: Answer) {
    wasm_bindgen_futures::spawn_local(async move {
        crate::beside::after(Duration::ZERO).await;
        let _ = answer.send(Tape::read(&gzip).map_err(|e| e.to_string()));
    });
}

/// Projects a record between the frames.
pub fn apart(work: Work, answer: Answer) {
    /// How long the page may stand still for it. The player waits for the
    /// tape with nothing else to do, so it is longer than `beside`'s.
    const SLICE: Duration = Duration::from_millis(12);
    wasm_bindgen_futures::spawn_local(async move {
        // The veil over the table is drawn before the work begins.
        crate::beside::after(Duration::ZERO).await;
        let mut since = Instant::now();
        let tape = baylee_engine_local::replay::project_beside(
            &work.record,
            work.names,
            work.header,
            work.perspective,
            work.verify,
            &work.progress,
            &work.cancel,
            async || {
                if since.elapsed() >= SLICE {
                    crate::beside::after(Duration::ZERO).await;
                    since = Instant::now();
                }
            },
        )
        .await;
        let _ = answer.send(tape);
    });
}
