//! What administrators who follow the game unseen are sent beside the public
//! table (`docs/protocol/watching.md` §"What the administrator sees").
//!
//! A way out of its own. [`EngineRunner::handle`], `pump_slice` and `timeout`
//! return what the seats, the spectators and the record are told, and none of
//! them ever holds one of these frames; the owner of the link asks for them
//! after each of those calls. Whoever drives a runner without asking (a table on
//! the local network, a Tower, a match of two hosts) sends none.

use crate::{EngineRunner, Envelope, LoopDetection, SessionRegistry, frames, recording};
use baylee_core::ids::{PlayerId, SeatSet};
use baylee_view::{AdministratorSender, AskedSeat};

/// A seat that owes an answer, the question it was asked
/// ([`Session::asked_at`](baylee_gamehost::Session::asked_at)) and the wall time
/// it was first seen owing it.
type Owes = (PlayerId, u64, u64);

/// Whom the table waits for, and what the administrators were told.
#[derive(Debug, Default)]
pub(crate) struct Administrators {
    /// How many of the unseen watchers asked for everything.
    count: u32,
    /// What they were told, all of them alike.
    sent: AdministratorSender,
    /// Every seat that owes an answer. Kept while nobody watches too: whoever
    /// comes wants to know how long it has been.
    asked: Vec<Owes>,
    /// What the last table built for them was built from: the session's `seq`,
    /// which counts everything that moves the game, and [`Self::asked`]. While both stand there is nothing new to build. `None`
    /// when somebody waits for the whole of it.
    built: Option<(u64, Vec<Owes>)>,
    /// How many tables were built.
    #[cfg(test)]
    pub(crate) builds: u32,
}

impl Administrators {
    /// The gateway's count of them. One who `joined` needs everything, and all
    /// of them are told alike, so the stream begins anew for all.
    pub(crate) fn count(&mut self, count: u32, joined: bool) {
        self.count = count;
        if joined || count == 0 {
            self.sent.forget();
            self.built = None;
        }
    }

    /// Whether a table at `seq` says something the last one built did not, and
    /// from here on that it was built.
    fn due(&mut self, seq: u64) -> bool {
        let stands = self
            .built
            .as_ref()
            .is_some_and(|(at, asked)| *at == seq && *asked == self.asked);
        if !stands {
            self.built = Some((seq, self.asked.clone()));
        }
        !stands
    }

    /// Notes at `now` who owes an answer to what.
    fn note(&mut self, awaited: impl Iterator<Item = (PlayerId, u64)>, now: u64) {
        self.asked = awaited
            .map(|(seat, question)| {
                let since = self
                    .asked
                    .iter()
                    .find(|(held, asked, _)| *held == seat && *asked == question)
                    .map_or(now, |(_, _, since)| *since);
                (seat, question, since)
            })
            .collect();
    }
}

impl<D: LoopDetection, R: SessionRegistry, T: recording::Transport> EngineRunner<D, R, T> {
    /// The frames for the administrators who asked for everything, after a call
    /// that may have moved the game. Empty while there is none, and when
    /// nothing they are shown has changed; then nothing is built either.
    ///
    /// To be asked after every other call, also while there is none: it is what
    /// notes since when a seat has been waited for. The engine's program does
    /// (`baylee_engine_server::deliver`).
    pub fn administrators_frames(&mut self) -> Vec<Envelope> {
        let Some(session) = self.session.as_ref() else {
            return Vec::new();
        };
        // Behind the curtain nobody has been asked anything yet (#256).
        let awaited = if self.curtain.is_some() || self.ended {
            SeatSet::new()
        } else {
            session.awaited()
        };
        self.administrators.note(
            awaited
                .iter()
                .filter_map(|seat| Some((seat, session.asked_at(seat)?))),
            self.now,
        );
        if self.administrators.count == 0 || !self.administrators.due(session.seq()) {
            return Vec::new();
        }
        #[cfg(test)]
        {
            self.administrators.builds += 1;
        }
        let asked: Vec<(AskedSeat, u64)> = self
            .administrators
            .asked
            .iter()
            .map(|&(player, question, since)| {
                let waited_ms = self.now.saturating_sub(since);
                (AskedSeat { player, waited_ms }, question)
            })
            .collect();
        session
            .administrator_envelope(&mut self.administrators.sent, &asked)
            .iter()
            .map(frames::administrator_frame)
            .collect()
    }
}
