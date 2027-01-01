//! The games an update waits for, as this installation keeps them.
//!
//! The file lies beside the staged update, since installing it is what the
//! games hold back: a client that was killed at the table, and another client
//! on the same installation, read there what the exit has to know
//! ([`baylee_client_core::updating::games`]).

use super::Install;
use baylee_client_core::updating::games::Sittings;
use bevy::prelude::Resource;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

/// The file's name.
const FILE: &str = "games.json";

/// The games this client has a seat at, shared by the lobby, which learns of
/// them, and the exit, which has no world left to ask.
#[derive(Resource, Clone, Default)]
pub(crate) struct Games(Arc<Mutex<Kept>>);

#[derive(Default)]
struct Kept {
    /// Where they are written; nowhere in an installation that takes no
    /// update, which has nothing to hold back.
    file: Option<PathBuf>,
    known: Sittings,
    /// Whether the exit leaves a staged update where it is.
    waits: bool,
    at_table: bool,
}

impl Kept {
    fn read(&self) -> Sittings {
        self.file
            .as_ref()
            .and_then(|file| std::fs::read_to_string(file).ok())
            .map_or_else(|| self.known.clone(), |text| Sittings::of_text(&text))
    }
}

/// Seconds since 1970.
pub(crate) fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

impl Games {
    /// The games kept beside `install`. Until the lobby knows better, one of
    /// them is reason enough to wait.
    pub(crate) fn beside(install: Option<&Install>) -> Self {
        let mut kept = Kept {
            file: install.map(|install| install.stage().join(FILE)),
            ..Kept::default()
        };
        kept.known = kept.read();
        kept.waits = kept.known.hold(now(), |_| false);
        Self(Arc::new(Mutex::new(kept)))
    }

    fn kept(&self) -> MutexGuard<'_, Kept> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Changes the games by `change`, which says whether it changed any. The
    /// file is read again first: another client may have written it.
    pub(crate) fn change(&self, change: impl Fn(&mut Sittings) -> bool) {
        let mut kept = self.kept();
        let mut known = kept.known.clone();
        if !change(&mut known) {
            return;
        }
        if let Some(file) = &kept.file {
            known = kept.read();
            change(&mut known);
            if let Some(stage) = file.parent() {
                let _ = std::fs::create_dir_all(stage);
            }
            // Staging clears away what it left half written, and may take the
            // half-written file of this with it: then it is written again.
            let write = || baylee_update::apply::write_json(file, &known);
            if let Err(err) = write().or_else(|_| write()) {
                bevy::log::warn!("updates: cannot keep which games wait: {err}");
            }
        }
        kept.known = known;
    }

    /// Whether one of the games holds an update back
    /// ([`Sittings::hold`]).
    pub(crate) fn hold(&self, keeps: impl Fn(&str) -> bool) -> bool {
        self.kept().known.hold(now(), keeps)
    }

    /// Notes for the exit whether a staged update waits.
    pub(crate) fn wait(&self, waits: bool) {
        self.kept().waits = waits;
    }

    /// Whether a staged update waits, as the lobby last said.
    pub(crate) fn waits(&self) -> bool {
        self.kept().waits
    }

    /// Staging also leaves local games and the world alone.
    pub(crate) fn at_table(&self, playing: bool) {
        self.kept().at_table = playing;
    }

    /// Whether the exit leaves a staged update alone: this client's games say
    /// so, or another client on this installation sat down meanwhile.
    pub(crate) fn at_exit(&self) -> bool {
        let kept = self.kept();
        if kept.waits || kept.at_table {
            return true;
        }
        let known = |gateway: &str, game: &str| {
            let games = kept.known.games();
            games.iter().any(|s| s.gateway == gateway && s.game == game)
        };
        kept.read().games().iter().any(|sitting| {
            !known(&sitting.gateway, &sitting.game) && {
                let mut one = Sittings::default();
                one.sits(&sitting.gateway, &sitting.game, sitting.at);
                one.hold(now(), |_| false)
            }
        })
    }
}
