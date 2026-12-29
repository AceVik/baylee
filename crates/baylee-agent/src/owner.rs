//! An agent a gateway's supervisor started: its standard input is the
//! supervisor's pipe, and the end of that pipe is the one order to stop.

use baylee_worker::STOP_WORD;
use std::io::BufRead;

/// How long an agent whose supervisor is gone leaves the gateway its engines:
/// as long as a supervisor lets a gateway store its games.
pub(crate) const PATIENCE: std::time::Duration = std::time::Duration::from_secs(30);

/// Why this process is to end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stop {
    /// Somebody said so: the gateway is done with the engines.
    Told,
    /// The supervisor ended without a word. Its gateway saw the same, and asks
    /// the engines for its games before it goes.
    Alone,
}

/// Reads until the pipe ends.
fn listen(pipe: impl BufRead) -> Stop {
    let mut stop = Stop::Alone;
    for line in pipe.lines() {
        match line {
            Ok(line) if line == STOP_WORD => stop = Stop::Told,
            // Nothing else is said to an agent.
            Ok(_) => {}
            Err(_) => break,
        }
    }
    stop
}

/// From now on ignores the signals that stop a service, and resolves when the
/// owner closed its pipe or is gone, and says which.
///
/// systemd and a terminal signal every process of a service at once. The
/// engines have to outlive that until the gateway has asked them for their
/// games' records, so they must not hear it: what is ignored here stays
/// ignored in every program this process starts, engines of older builds
/// included. The agent then ends them itself.
///
/// # Errors
/// The thread that reads the pipe cannot be started.
pub(crate) fn gone() -> std::io::Result<impl Future<Output = std::io::Result<Stop>>> {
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
        .spawn(move || tell.send(listen(std::io::stdin().lock())))?;
    Ok(async move {
        // A thread that is gone without a word is an end too.
        Ok(told.await.unwrap_or(Stop::Alone))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_end_without_the_word_is_a_supervisor_that_is_gone() {
        assert_eq!(listen(&b"stop\n"[..]), Stop::Told);
        assert_eq!(listen(&b"later\nstop\n"[..]), Stop::Told);
        assert_eq!(listen(&b""[..]), Stop::Alone);
        assert_eq!(listen(&b"stopped"[..]), Stop::Alone);
    }
}
