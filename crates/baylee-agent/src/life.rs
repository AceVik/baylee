//! What the agent writes to its log without being asked
//! (`baylee_worker::log::DEFAULT`): when it and each of its engines begin and
//! end. This is the one module at `info` by default, so nothing else belongs
//! here: an id, the kind of table, how long and why, and nothing of a player
//! or of what is played.
//!
//! An engine's beginning and end are told here and not by the engine: whoever
//! started a process also sees the end it could not write down.
use std::time::Instant;

/// Why an engine is stopped before it ends by itself.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Stop {
    /// The gateway says that its game is over.
    Over,
    /// The agent has lost its gateway or ends itself.
    LetGo,
}

impl Stop {
    /// It in the log's words. An engine that ended by itself and well is
    /// [`Self::Over`] as well: which of the two comes first is chance.
    pub(crate) const fn why(self) -> &'static str {
        match self {
            Self::Over => "over",
            Self::LetGo => "the agent let go of it",
        }
    }
}

/// One engine, from its start to its end.
pub(crate) struct Engine {
    pub(crate) game_id: String,
    kind: String,
    since: Instant,
}

impl Engine {
    pub(crate) fn started(game_id: &str, kind: &str, pid: Option<u32>) -> Self {
        let kind = word(kind);
        tracing::info!(game_id, kind, pid, "engine started");
        Self {
            game_id: game_id.to_owned(),
            kind: kind.to_owned(),
            since: Instant::now(),
        }
    }

    pub(crate) fn ended(&self, why: &str) {
        tracing::info!(
            game_id = self.game_id,
            kind = self.kind,
            secs = self.since.elapsed().as_secs(),
            why,
            "engine ended"
        );
    }
}

/// The agent runs.
pub(crate) fn started(capacity: u32) {
    tracing::info!(build = baylee_build::short(), capacity, "agent started");
}

/// The gateway took it in.
pub(crate) fn connected(agent_id: &str) {
    tracing::info!(agent_id, "connected to the gateway");
}

/// The gateway closed the socket. A dial or a socket that failed is a warning
/// already.
pub(crate) fn lost() {
    tracing::info!("the gateway closed the connection");
}

/// The agent ends in order, and all its engines have ended.
pub(crate) fn ended() {
    tracing::info!("agent ended");
}

/// A gateway's word for the kind of table, or `unknown` for none and for what
/// is no word.
fn word(kind: &str) -> &str {
    let is =
        (1..=16).contains(&kind.len()) && kind.bytes().all(|b| b.is_ascii_lowercase() || b == b'_');
    if is { kind } else { "unknown" }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Default)]
    struct Written(Arc<Mutex<Vec<u8>>>);
    impl Write for Written {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// What `say` writes with this value of `RUST_LOG`, without the times.
    fn written(chosen: Option<&str>, say: impl Fn()) -> Vec<String> {
        let out = Written::default();
        let into = out.clone();
        let log = tracing_subscriber::fmt()
            .with_env_filter(tracing_subscriber::EnvFilter::new(
                baylee_worker::log::level(chosen),
            ))
            .with_writer(move || into.clone())
            .with_ansi(false)
            .without_time()
            .finish();
        tracing::subscriber::with_default(log, say);
        let out = String::from_utf8(out.0.lock().unwrap().clone()).unwrap();
        out.lines().map(|line| line.trim().to_owned()).collect()
    }

    fn a_life() {
        started(4);
        connected("a-1");
        let engine = Engine::started("g-1", "ranked", Some(7));
        engine.ended(Stop::Over.why());
        lost();
        ended();
    }

    #[test]
    fn beginnings_and_ends_are_written_without_being_asked_for() {
        let build = baylee_build::short();
        assert_eq!(
            written(None, a_life),
            [
                &*format!("INFO baylee_agent::life: agent started build=\"{build}\" capacity=4"),
                "INFO baylee_agent::life: connected to the gateway agent_id=\"a-1\"",
                "INFO baylee_agent::life: engine started game_id=\"g-1\" kind=\"ranked\" pid=7",
                "INFO baylee_agent::life: engine ended game_id=\"g-1\" kind=\"ranked\" secs=0 why=\"over\"",
                "INFO baylee_agent::life: the gateway closed the connection",
                "INFO baylee_agent::life: agent ended",
            ]
        );
    }

    #[test]
    fn of_everything_else_only_warnings_and_errors_are() {
        let others = || {
            tracing::info!(target: "baylee_agent", "an info of the agent's own");
            tracing::info!(target: "baylee_engine_runner::recording", "an engine's");
            tracing::warn!(target: "baylee_gamehost::session", "a warning");
            tracing::error!(target: "tungstenite", "somebody else's error");
        };
        for unset in [None, Some("")] {
            assert_eq!(
                written(unset, others),
                [
                    "WARN baylee_gamehost::session: a warning",
                    "ERROR tungstenite: somebody else's error",
                ]
            );
        }
    }

    #[test]
    fn what_an_operator_chose_wins() {
        assert!(written(Some("off"), a_life).is_empty());
        assert!(written(Some("error"), a_life).is_empty());
        assert_eq!(written(Some("info"), a_life).len(), 6);
    }

    #[test]
    fn a_kind_is_one_word_or_unknown() {
        assert_eq!(word("adventure"), "adventure");
        for none in ["", "Room", "two words", "a\nb", "abcdefghijklmnopq"] {
            assert_eq!(word(none), "unknown", "{none:?}");
        }
    }
}
