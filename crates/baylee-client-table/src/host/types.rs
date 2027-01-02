//! The renderer's host contract, independent of transport.
use super::{HostMessage, PlayerAction, PlayerId, ResumePoint};

/// Why a table ended without a rules result, rendered in the client's language.
#[derive(Clone, Debug)]
pub enum Closure {
    /// An administrator supplied this explanation.
    Admin(String),
    /// The local worker failed, exceeded its resources or lost its owner.
    Interrupted,
}

/// Whether a host still has the connection it plays through.
///
/// A state rather than a message, because the banner that draws it is a
/// function of *now*: a message would have to be cleared by something, and
/// the only thing a client does on a dead socket is wait. It was routed
/// through `Duel::last_error` first, which clears in `submit` — a call a
/// disconnected player cannot make, so the words stayed on the screen after
/// the table came back.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LinkState {
    /// Central is confirming an input or recovering the ranked seat. The
    /// account worker obtains a fresh scoped ticket before play continues.
    RankedHold(baylee_client_core::Phrase),
    /// There is no network connection: a locally owned engine.
    Local,
    /// Connected, or opening for the first time.
    Up,
    /// The socket went away and this host is dialling again.
    Connecting,
    /// The socket went away and nothing is being done about it.
    Down,
    /// The table refused this client's protocol (#271). Final: a table
    /// that said no is never dialled again, and the player is told which
    /// side is behind.
    Refused {
        /// The protocol the table speaks.
        table: u32,
    },
    /// The gateway closed the seat's socket for good and said why, in this
    /// sentence: a ban, or a session that ended. Final as well: every dial
    /// would meet the same answer, and the player would read that the
    /// connection is coming back.
    Closed(baylee_client_core::i18n::Phrase),
}

/// A source of duel state.
///
/// Implementations must be non-blocking: [`DuelHost::poll`] is called once per
/// frame and may not wait on I/O. A networked implementation drains a channel
/// its transport task fills.
pub trait DuelHost: Send + Sync + 'static {
    /// Updated authoritative ranked clocks, including after a replacement
    /// view. The renderer drives their interpolation between Central reads.
    fn take_ranked_clocks(&mut self, _new_view: bool) -> Option<RankedClocks> {
        None
    }
    /// Position of the certified seat projection currently on the screen.
    /// Prevents queued UI input from being reinterpreted if a newer position
    /// arrives between an input event and the normal outbound flush.
    fn ranked_cursor(&self) -> Option<(u64, u64, [u8; 32])> {
        None
    }

    /// Everything that arrived since the last call.
    fn poll(&mut self) -> Vec<HostMessage>;

    /// Sends the local seat's answer.
    fn submit(&mut self, action: PlayerAction);

    /// Sends a seat-level setting (`ShareHand`, `ShareHandOnce`, `RequestHand`,
    /// `DeclineHand`), which neither answers a pending choice nor touches the
    /// engine's snapshot hash.
    fn seat_setting(&mut self, setting: baylee_view::SeatSetting) {
        let _ = setting;
    }

    /// Says this seat has drawn its table (#256), so the engine can open it
    /// once every seat has. Called after the table
    /// and its required assets have been prepared by the renderer.
    ///
    /// No default: a host that forgot it would hold the whole table behind
    /// the curtain for the engine's full wait, and a missing method is the
    /// only way the compiler can say so.
    fn ready(&mut self);

    /// The seat this client plays.
    fn seat(&self) -> PlayerId;

    /// Whether this client only watches (`docs/protocol/watching.md`
    /// §"Spectators (protocol 26)"): it holds no chair and answers
    /// nothing.
    fn watching(&self) -> bool {
        false
    }

    /// Public tag and display name chosen in the contacts drawer.
    fn watching_friend(&self) -> Option<&crate::WatchingFriend> {
        None
    }

    /// What came of the hidden cards since the last call, at a table an
    /// administrator follows unseen (`docs/protocol/watching.md` §"What the
    /// administrator sees"). No other host has any, and they come here rather
    /// than among [`Self::poll`]'s messages so that none of those can carry
    /// one.
    fn take_hidden_cards(&mut self) -> Option<baylee_client_core::administrator::Told> {
        None
    }

    /// This seat's own decklist, one entry per card, where the host knows it.
    ///
    /// Empty by default: a networked seat is handed its deck by the gateway
    /// and never sees the list, only the cards as they are shown to it.
    fn own_deck(&self) -> Vec<baylee_core::ids::CardIndex> {
        Vec::new()
    }

    /// Whether the connection this host plays through is still there.
    ///
    /// Defaults to [`LinkState::Local`], which is the truthful answer for a host
    /// with no socket: local failures are explicit technical interruptions,
    /// so the network retry schedule never starts.
    fn link(&self) -> LinkState {
        LinkState::Local
    }

    /// Whether the game runs at a LAN party: it has a connection, but no gateway knows
    /// it, and no restart of this client finds the way back to its seat.
    fn at_a_party(&self) -> bool {
        false
    }

    /// Releases the live transport before the OS can freeze the app. A
    /// network host keeps its seat, but never carries an unconfirmed answer
    /// over to the next connection. Local and replay hosts need no action.
    fn suspend(&mut self) {}

    /// Gives the seat up for good, as when the gateway closes it, and says why:
    /// the account behind it was signed out in this client. A host without a
    /// gateway has nobody to be signed out of.
    fn close(&mut self, _said: baylee_client_core::Phrase) {}

    /// Opens the connection again, resuming the seat where it left off.
    ///
    /// Only ever called on a [`LinkState::Down`] host, and deliberately not called
    /// by the host itself: one that redialled on its own would hammer a
    /// gateway that is down, and only the application knows whether a player
    /// is still sitting there. Defaults to doing nothing, for a host that has
    /// nothing to reopen.
    ///
    /// # Errors
    /// When the connection cannot be started at all — a malformed URL, or a
    /// transport that could not be created. Not when the dial *fails*: that
    /// answer arrives later, through [`DuelHost::link`].
    fn reconnect(&mut self) -> Result<(), String> {
        Ok(())
    }

    /// How many dials since the connection was last up the table refused
    /// this seat's ticket on (`401`), for what the reconnect schedule says
    /// when it runs out (`reconnect::gave_up`). Defaults to none, for a host
    /// with nothing to dial.
    fn ticket_refusals(&self) -> u32 {
        0
    }

    /// Whether the last dial that reached the server found no such table
    /// (`404`), which ends the schedule sooner (`reconnect::Retry::found`).
    fn table_is_gone(&self) -> bool {
        false
    }

    /// How much longer than at its quickest the way to the table and back takes
    /// now, in milliseconds: what else is on the line gets in its way. `None`
    /// for the first seconds of measuring ([`Self::measure`]), while the
    /// quickest is not known; nothing where nothing is measured, and for a host
    /// with no line.
    fn late_ms(&self) -> Option<u64> {
        Some(0)
    }

    /// Whether to measure the line during the game: asked for while something
    /// is downloaded beside it. A host with no line has nothing to measure.
    ///
    /// Only a client that updates itself asks, never a page: a browser lets
    /// nobody send the ping a networked table is measured by.
    fn measure(&mut self, _on: bool) {}

    /// The seat token this host plays with, for the report form's leak
    /// check (`report::keyring`) and for nothing else.
    ///
    /// Defaults to `None`, the truthful answer for a host with no gateway
    /// behind it: an in-process table has no token to leak.
    fn seat_token(&self) -> Option<&str> {
        None
    }

    /// The record of the game this client hosts itself, as written so far
    /// (`baylee_gamehost::record`), for a report about it to offer.
    ///
    /// Defaults to `None`, the truthful answer for a networked host: its
    /// game's record is the gateway's, which attaches it itself.
    fn local_record(&self) -> Option<&[u8]> {
        None
    }

    /// Where a restart picks this game up again, for the game this client
    /// hosts itself ([`ResumePoint`]); `None` for a networked host, whose
    /// chair the gateway hands back.
    fn resume_point(&self) -> Option<ResumePoint> {
        None
    }

    /// Whether local rules work is still writing the game record. A restart
    /// must wait for its completed checkpoint without blocking the renderer.
    fn busy(&self) -> bool {
        false
    }

    /// Where a replay stands, for the transport bar; `None` for a host
    /// playing a live game.
    fn replay(&self) -> Option<&crate::replay::ReplayStatus> {
        None
    }

    /// Moves a replay (the transport bar, its keys, dev-control). A live
    /// host has nothing to move and ignores it.
    fn control(&mut self, _ask: crate::replay::ReplayAsk) {}

    /// The gateway's id of the game this host shows, where it shows a
    /// hosted game without a seat in it (a replay's tape): the report form
    /// names it when there is no seated handover. `None` otherwise.
    fn game_id(&self) -> Option<&str> {
        None
    }
}

/// Public timeout information for a two-seat protected table.
pub struct RankedClocks {
    /// Remaining decision seconds per seat.
    pub decisions: [Option<u16>; 2],
    /// Remaining reconnection seconds per seat.
    pub reconnect: [Option<u16>; 2],
    /// Whether elapsed time is currently chargeable.
    pub running: bool,
}
