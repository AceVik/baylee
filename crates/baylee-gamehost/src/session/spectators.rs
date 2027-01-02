//! Spectators (`docs/protocol/watching.md` §"Spectators (protocol 26)"):
//! the public table, told to nobody in particular.
//!
//! Every spectator of a game is shown the same thing, so the host keeps one
//! cursor and one print table for all of them and the engine sends one
//! stream, which the gateway hands to every watching socket. A spectator is
//! no seat: it is never asked, never on a clock, never waited for, and has
//! nothing it could answer with ([`Session::act`] takes a seat).

use super::{Session, choice_envelope, frames_of};
use crate::view::SPECTATOR;
use baylee_core::ids::{PlayerId, PrintRef};
use baylee_engine::choice::Pending;
use baylee_protocol::v1::{self, Envelope};
use baylee_view::{
    ADMINISTRATOR_VERSION, AdministratorSender, AskedSeat, LogTail, PlayerView, SpectatorView,
    ViewFrame, ViewSender,
};

/// What the host has told the spectators of one game, together.
#[derive(Debug, Default)]
pub(crate) struct Gallery {
    /// How many spectator sockets the gateway says are open.
    pub(crate) count: u32,
    /// The log lines already sent to the spectators' stream.
    pub(crate) told: usize,
    /// The printings the spectators have been shown, by view or log. Starts
    /// empty: a spectator has no deck, so it earns every entry by seeing the
    /// card in public, and a decklist never leaks through the print table.
    pub(crate) revealed: Vec<bool>,
    /// The public view last told: one stream for every spectator, drawn from
    /// seat 0, which holds nothing but what every seat sees alike.
    pub(crate) sent: ViewSender,
}

/// What the watchers nobody is told of were sent while no spectator is there
/// (`docs/protocol/watching.md` §"Watching as an administrator").
///
/// It is a stream beside the spectators' and not a part of it: what a
/// spectator is told later, and what the record says of the log, are then what
/// they would have been without these watchers. So it seals no line. A line it
/// told may still fold into a repeat, and is told again when it did.
#[derive(Debug, Default)]
pub(crate) struct Unseen {
    /// How many of them the gateway says are there.
    count: u32,
    /// The log lines already sent to them. A repeat folded into one of these
    /// since ([`crate::log::GameLog::take_folded`]) is told again.
    told: usize,
    /// The printings they have been shown, as [`Gallery::revealed`].
    revealed: Vec<bool>,
    /// The public view last told to them.
    pub(crate) sent: ViewSender,
}

/// Marks what `prints` show for the first time, and says whether any did.
fn earn(revealed: &mut [bool], prints: impl Iterator<Item = PrintRef>) -> bool {
    let mut grew = false;
    for print in prints {
        if let Some(slot) = revealed.get_mut(print.get() as usize)
            && !*slot
        {
            *slot = true;
            grew = true;
        }
    }
    grew
}

/// `rest` behind the opening payload, once: the walk that wrote it may have
/// grown the print table and put one at its head already.
fn opened(opening: Envelope, rest: Vec<Envelope>) -> Vec<Envelope> {
    let mut out = Vec::with_capacity(rest.len() + 1);
    if !matches!(
        rest.first().and_then(|e| e.msg.as_ref()),
        Some(v1::envelope::Msg::GameStatic(_))
    ) {
        out.push(opening);
    }
    out.extend(rest);
    out
}

impl<D: baylee_engine::engine::LoopDetection, R: crate::session::SessionRegistry> Session<D, R> {
    /// How many spectators the gateway says are watching.
    #[must_use]
    pub const fn spectators(&self) -> u32 {
        self.gallery.count
    }

    /// The gateway's count of open spectator sockets. Moves nothing in the
    /// game; the engine tells the seats.
    pub fn set_spectators(&mut self, count: u32) {
        self.gallery.count = count;
    }

    /// How many watchers there are whom nobody is told of. They are sent the
    /// spectators' stream while there is one, and otherwise one of their own
    /// ([`Self::unseen_envelopes`]).
    pub fn set_unseen(&mut self, count: u32) {
        self.unseen.count = count;
    }

    /// Recent public lines for the engine link. Reading these must never
    /// advance a spectator's cursor or seal a repeat in the record.
    #[must_use]
    pub fn public_lines(&self, from: usize) -> LogTail {
        let end = self.log.len();
        let start = from.min(end).max(end.saturating_sub(100));
        LogTail {
            from: u32::try_from(start).unwrap_or(u32::MAX),
            entries: self.log.told(SPECTATOR, start, end),
        }
    }

    /// The public view as it stands, built for no seat.
    #[must_use]
    pub fn spectator_view(&self) -> SpectatorView {
        let mut view = crate::view::spectator_view(
            self.engine.state(),
            self.seq,
            self.awaiting_seat(),
            self.deciding(),
            self.engine.library_reveal_blocked(),
            &self.house_answered,
            self.engine.ballots(),
        );
        view.controls = crate::view::player_controls(&self.engine);
        view.held_choices = crate::view::held_choice_views(&self.engine.held_choices());
        view
    }

    /// The opening payload of a spectator's stream: the roster and the
    /// printings spectators have earned, never a seat's deck. `your_seat` is
    /// the seat the table is drawn from, seat 0; a spectator holds none.
    #[must_use]
    pub fn spectator_game_static(&self) -> Envelope {
        self.public_game_static(PlayerId::new(0))
    }

    /// [`Session::spectator_game_static`] drawn from `seat`: the roster and
    /// the printings earned in public, never a deck. A replay's view of a
    /// seat whose hidden cards it may not show (`project.rs`).
    pub(super) fn public_game_static(&self, seat: PlayerId) -> Envelope {
        self.opening_of(seat, &self.gallery.revealed)
    }

    /// The opening payload drawn from `seat` with the printings `revealed`.
    fn opening_of(&self, seat: PlayerId, revealed: &[bool]) -> Envelope {
        let mut statics = self.game_static(seat);
        statics.prints = crate::view::game_static(
            String::new(),
            seat,
            Vec::new(),
            &self.prints,
            revealed,
            &self.house_rules,
        )
        .prints;
        Envelope {
            msg: Some(v1::envelope::Msg::GameStatic(v1::GameStaticMsg {
                shared_list: None,
                game_id: self.game_id.clone(),
                view_version: baylee_view::VIEW_VERSION,
                statics: baylee_core::wire::encode(&statics),
                more: Vec::new(),
            })),
        }
    }

    /// The spectators' next frames: the public view and the log lines not
    /// sent yet, as nobody in particular may know them, after a fresh opening
    /// payload when these show a printing for the first time. The game's end,
    /// which everyone is told, follows it.
    pub fn spectator_envelopes(&mut self) -> Vec<Envelope> {
        let view = self.spectator_view();
        let lines = self.log.len();
        // A ranked visit must not seal a log line in the record. Repeat
        // any line that grew, just as on the other read-only stream.
        let from = if self.house_rules.ranked_duel {
            self.gallery.told.min(self.log.take_folded()).min(lines)
        } else {
            self.log.seal(lines);
            self.gallery.told.min(lines)
        };
        self.gallery.told = lines;
        let tail = LogTail {
            from: u32::try_from(from).unwrap_or(u32::MAX),
            entries: self.log.told(SPECTATOR, from, lines),
        };
        let grew = earn(
            &mut self.gallery.revealed,
            view.prints().chain(tail.prints()),
        );
        let mut out = Vec::new();
        if grew {
            out.push(self.spectator_game_static());
        }
        let frame = self
            .gallery
            .sent
            .next(&view.into_player_view(PlayerId::new(0)));
        out.extend(frames_of(self.seq, frame, tail));
        let pending = self.engine.pending();
        if matches!(pending, Pending::GameOver(_)) {
            out.push(choice_envelope(self.seq, pending));
        }
        out
    }

    /// The public table drawn from `seat` as a `PlayerView`, with the
    /// spectators' log: a replay's view of a seat whose hidden cards it may
    /// not show (`project.rs`), `view` built from [`Session::spectator_view`]
    /// (`SpectatorView::into_player_view`) plus the hands it may show. Shares
    /// the spectators' cursor and print table, so a projection uses one or
    /// the other stream, never both.
    pub(super) fn public_envelopes_for(
        &mut self,
        seat: PlayerId,
        view: &PlayerView,
    ) -> Vec<Envelope> {
        let lines = self.log.len();
        let from = self.gallery.told.min(lines);
        self.gallery.told = lines;
        self.log.seal(lines);
        let tail = LogTail {
            from: u32::try_from(from).unwrap_or(u32::MAX),
            entries: self.log.told(SPECTATOR, from, lines),
        };
        let grew = earn(
            &mut self.gallery.revealed,
            view.prints().chain(tail.prints()),
        );
        let mut out = Vec::new();
        if grew {
            out.push(self.public_game_static(seat));
        }
        out.extend(frames_of(self.seq, ViewFrame::snapshot_of(view), tail));
        out
    }

    /// The next frames of the watchers nobody is told of, while no spectator is
    /// there: as [`Self::spectator_envelopes`], from what these were told.
    pub fn unseen_envelopes(&mut self) -> Vec<Envelope> {
        let view = self.spectator_view();
        let tail = self.unseen_tail();
        let grew = earn(
            &mut self.unseen.revealed,
            view.prints().chain(tail.prints()),
        );
        let mut out = Vec::new();
        if grew {
            out.push(self.opening_of(PlayerId::new(0), &self.unseen.revealed));
        }
        let frame = self
            .unseen
            .sent
            .next(&view.into_player_view(PlayerId::new(0)));
        out.extend(frames_of(self.seq, frame, tail));
        let pending = self.engine.pending();
        if matches!(pending, Pending::GameOver(_)) {
            out.push(choice_envelope(self.seq, pending));
        }
        out
    }

    /// What an administrator who follows the game unseen is shown beside the
    /// public table, or `None` when it says nothing `sent` did not say
    /// (`docs/protocol/watching.md` §"What the administrator sees").
    ///
    /// The one place hidden cards, including roles, leave for a watcher. It
    /// reads the game and changes nothing of it, which `&self` says: no cursor,
    /// no line of the log, no printing earned. What was sent is the caller's to
    /// remember, and so is the way it goes: these frames are never among the
    /// ones [`Self::tell_spectators`] adds.
    ///
    /// `asked` is whom the table waits for, and the question each was asked
    /// ([`Self::asked_at`]): how long is known only to the owner of the clock.
    pub fn administrator_envelope(
        &self,
        sent: &mut AdministratorSender,
        asked: &[(AskedSeat, u64)],
    ) -> Option<Envelope> {
        let questions = asked.iter().map(|(who, at)| (who.player, *at)).collect();
        let asked = asked.iter().map(|(who, _)| *who).collect();
        let view = crate::view::administrator_view(self.engine.state(), self.seq, asked);
        let frame = sent.next(view, questions, |print| {
            self.prints
                .get(print.get() as usize)
                .map(crate::view::print_entry)
        })?;
        Some(Envelope {
            msg: Some(v1::envelope::Msg::AdministratorTable(
                v1::AdministratorTable {
                    layout: ADMINISTRATOR_VERSION,
                    frame,
                },
            )),
        })
    }

    /// The log lines they were not told yet, or that took a repeat in since.
    fn unseen_tail(&mut self) -> LogTail {
        let from = self.unseen.told.min(self.log.take_folded());
        self.unseen.told = self.log.len();
        LogTail {
            from: u32::try_from(from).unwrap_or(u32::MAX),
            entries: self.log.told(SPECTATOR, from, self.unseen.told),
        }
    }

    /// Everything they need from scratch, for all of them, as one arrives or
    /// the last spectator leaves: as [`Self::spectator_snapshot`].
    pub fn unseen_snapshot(&mut self) -> Vec<Envelope> {
        self.unseen.told = 0;
        self.unseen.revealed.clear();
        self.unseen
            .revealed
            .resize(self.gallery.revealed.len(), false);
        self.unseen.sent.forget();
        let rest = self.unseen_envelopes();
        opened(
            self.opening_of(PlayerId::new(0), &self.unseen.revealed),
            rest,
        )
    }

    /// Adds the watchers' frames to a pump's, addressed to [`SPECTATOR`],
    /// while anybody watches: the one place a moving game tells them. Without
    /// a spectator they are the unseen watchers' alone, and whoever routes
    /// them has to say so.
    pub(super) fn tell_spectators(&mut self, out: &mut Vec<(PlayerId, Envelope)>) {
        let frames = if self.gallery.count > 0 {
            self.spectator_envelopes()
        } else if self.unseen.count > 0 {
            self.unseen_envelopes()
        } else {
            return;
        };
        out.extend(frames.into_iter().map(|env| (SPECTATOR, env)));
    }

    /// Everything a spectator needs from scratch: the opening payload, the
    /// whole view and the whole log. Every spectator shares the stream, so the
    /// others are sent them again, and that is what keeps one stream of patches
    /// right for all of them: a patch after this one starts from the view they
    /// were all just told. A client appends the log by `LogTail::from`.
    pub fn spectator_snapshot(&mut self) -> Vec<Envelope> {
        self.gallery.told = 0;
        self.gallery.sent.forget();
        let rest = self.spectator_envelopes();
        opened(self.spectator_game_static(), rest)
    }

    /// Everything one more watcher needs to go on with the spectators' stream
    /// as it stands, moving nothing of it: the view it last told, whole, and
    /// the log lines it has told, so the next patch fits this watcher as it
    /// fits every other. `None` before the stream told anything.
    ///
    /// Right only while somebody has been told every change since
    /// ([`Session::spectators`] above zero all along); after a time without an
    /// audience the stream starts anew ([`Session::spectator_snapshot`]).
    #[must_use]
    pub fn spectator_catch_up(&self) -> Option<Vec<Envelope>> {
        let view = self.gallery.sent.last()?;
        let log = LogTail {
            from: 0,
            entries: self.log.told(SPECTATOR, 0, self.gallery.told),
        };
        let mut out = vec![self.spectator_game_static()];
        out.extend(frames_of(self.seq, ViewFrame::snapshot_of(view), log));
        let pending = self.engine.pending();
        if matches!(pending, Pending::GameOver(_)) {
            out.push(choice_envelope(self.seq, pending));
        }
        Some(out)
    }
}
