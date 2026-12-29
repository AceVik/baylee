//! Tapes made on a thread of their own.
use super::{Answer, Work};
use baylee_client_core::replay::Tape;
use std::sync::Arc;

/// Runs `work` on a thread of its own.
fn on_a_thread(answer: Answer, work: impl FnOnce() -> Result<Tape, String> + Send + 'static) {
    let _ = std::thread::Builder::new()
        .name("replay".into())
        .spawn(move || {
            let _ = answer.send(work());
        });
}

/// Reads a tape as a gateway sends it.
pub fn read(gzip: Arc<Vec<u8>>, answer: Answer) {
    on_a_thread(answer, move || Tape::read(&gzip).map_err(|e| e.to_string()));
}

/// Projects a record: on a computer in a process of its own, which can be
/// killed, and on a phone on a thread.
pub fn apart(work: Work, answer: Answer) {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    here(work, answer);
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    on_a_thread(answer, move || {
        let mut header = work.header;
        header.perspective = baylee_client_core::replay::tape_perspective(work.perspective);
        header.seat = work.perspective.seat().get();
        crate::host::process::projection::Projection {
            record: work.record.to_vec(),
            names: work.names,
            header,
            verify: work.verify,
        }
        .project(&work.progress, &work.cancel)
    });
}

/// Projects a record in this program, for a phone and for tests of what is
/// drawn.
#[cfg(any(
    test,
    feature = "embedded-host",
    target_os = "android",
    target_os = "ios"
))]
pub fn here(work: Work, answer: Answer) {
    on_a_thread(answer, move || {
        super::project(
            &work.record,
            work.names,
            work.header,
            work.perspective,
            work.verify,
            &work.progress,
            &work.cancel,
        )
    });
}
