//! An agent a gateway's supervisor started: its standard input is the
//! supervisor's pipe, and the end of that pipe is the one order to stop.

use std::io::Read as _;

/// From now on ignores the signals that stop a service, and resolves when the
/// owner closed its pipe or is gone.
///
/// systemd and a terminal signal every process of a service at once. The
/// engines have to outlive that until the gateway has asked them for their
/// games' records, so they must not hear it: what is ignored here stays
/// ignored in every program this process starts, engines of older builds
/// included. The agent then ends them itself.
///
/// # Errors
/// The thread that reads the pipe cannot be started.
pub(crate) fn gone() -> std::io::Result<impl Future<Output = std::io::Result<()>>> {
    #[cfg(unix)]
    for signal in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] {
        // SAFETY: `SIG_IGN` is a valid disposition for these three signals
        // and runs no code of ours; it is set before any engine is started
        // and nothing else in this process handles them (`shutdown_signal`
        // is the other branch).
        #[allow(unsafe_code)]
        unsafe {
            libc::signal(signal, libc::SIG_IGN);
        }
    }
    let (tell, told) = tokio::sync::oneshot::channel();
    std::thread::Builder::new()
        .name("owner".into())
        .spawn(move || {
            let mut pipe = std::io::stdin().lock();
            loop {
                match pipe.read(&mut [0; 64]) {
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                    // Nothing is said to an agent; later words are read over.
                    Ok(n) if n > 0 => {}
                    _ => break,
                }
            }
            let _ = tell.send(());
        })?;
    Ok(async move {
        // A thread that is gone without a word is an end too.
        let _ = told.await;
        Ok(())
    })
}
