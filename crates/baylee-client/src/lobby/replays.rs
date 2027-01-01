//! The games that can be watched again, and the door from the lobby into a
//! replay (`Screen::Replay`). The book's Games chapter writes them
//! (`profilebook::games`).
//!
//! One library, newest first: this computer's kept records of games against
//! the house, where the platform keeps any, and the hosted games the account
//! sat in, read from the gateway's `GET /replays` a page at a time.

use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock};

use baylee_client_core::lobby::profilebook::Chapter;
use baylee_client_core::lobby::profilebook::story::{Order, Seats};
use baylee_client_core::lobby::{ReplayHandover, ReplayRef};
use baylee_client_core::replay::library::{
    Entry, EntrySource, Filters, Library, Outcome, ReplayPage, ResultFilter, SourceFilter,
};
use baylee_client_core::replay::words::ReplayPhrase;
use baylee_client_core::replay::{Perspective, Verify};

#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;

pub(crate) mod links;
mod local;
mod open;
mod share;
mod words;

pub(super) use open::open_replay;
pub(super) use share::{ShareAnswer, hear_share, share_answered, share_from_the_end};
use share::{ShareAsked, archive, refusal, send_share, shares};
#[cfg(test)]
use words::house_name;
pub(crate) use words::seat_name;
pub(super) use words::{local_offset, local_time, seat_deck};

/// Whether this build keeps records and plays a replay: a computer, a page and
/// an Android phone. No iPhone has been watched doing it.
pub(crate) const SHOWN: bool = cfg!(not(target_os = "ios"));

/// The record of the game just played here, held while its replay opens
/// from the end screen.
#[derive(Clone, Debug)]
pub(crate) struct MemoryRecord {
    /// The record, inflated.
    pub(crate) bytes: Arc<Vec<u8>>,
    /// What each seat was called at the table.
    pub(crate) names: Vec<String>,
    /// Its file among the kept records.
    pub(crate) file: String,
}

/// How far the online list has been read.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Online {
    /// Not asked yet on this visit.
    #[default]
    Unasked,
    /// A page is on its way, from this offset.
    Asking(u64),
    /// Read.
    Read,
    /// The first page did not come: the list offers to ask for it again.
    Missed,
}

/// What the list remembers, and what a replay being opened needs.
#[derive(Default)]
pub(crate) struct ReplaysUi {
    /// Already projected by the gateway. Never a source of seat views.
    pub(super) public_tape: Option<Arc<Vec<u8>>>,
    /// Once only, for a reference that opens the reader's own hosted game.
    reference_start: Option<(String, u32)>,
    /// Every entry.
    pub(crate) library: Library,
    /// Which source and result are shown (the query is the search field's).
    pub(crate) filters: Filters,
    /// In which order they stand.
    pub(crate) order: Order,
    /// How many sat at the table.
    pub(crate) seats: Seats,
    /// Whether this visit has read the kept records.
    pub(crate) local_read: bool,
    /// What is being read or moved of them, beside the frames.
    under_way: local::UnderWay,
    /// Counts the visits: Central's part of the list is read anew as well.
    pub(crate) visits: u32,
    /// How far the online list is read.
    pub(crate) online: Online,
    /// The entry being watched: what it offers and where it was played.
    pub(crate) watching: Option<Entry>,
    /// The record of the game just played, for a replay from its end.
    pub(crate) memory: Option<MemoryRecord>,
    /// A replay to open once the table now standing has closed.
    pub(crate) next: Option<ReplayHandover>,
    /// How far the archived online list is read (asked when the Archived
    /// filter is first shown on a visit).
    pub(crate) archived: Online,
    /// When a game was last put away or brought back.
    moved: Option<web_time::Instant>,
    /// The consent the end sheet shows for the game just played (§18.2):
    /// the game's id and whether the player shares; ticked by default.
    pub(crate) end_share: Option<(String, bool)>,
    /// What the gateway holds of that consent as far as it has said, with
    /// the game's id; a game it said nothing of is shared, as it begins.
    pub(super) end_held: Option<(String, bool)>,
    /// The change of it that is under way.
    end_asking: Option<ShareAsked>,
    /// Why the last change of it was not taken, with the game's id, until
    /// the box is pressed again.
    end_refused: Option<(String, String)>,
    /// The end sheet's ways are drawn again (the consent was flipped).
    pub(crate) end_redraw: bool,
}

impl ReplaysUi {
    /// As if the last game had been put away this moment, however long the
    /// frames of a test take.
    #[cfg(test)]
    pub(super) fn press_again_at_once(&mut self) {
        self.moved = self.moved.map(|_| web_time::Instant::now());
    }

    /// The list is read again on the next visit.
    pub(crate) fn forget_visit(&mut self) {
        self.reference_start = None;
        self.visits = self.visits.wrapping_add(1);
        self.local_read = false;
        self.online = Online::Unasked;
        self.archived = Online::Unasked;
    }

    /// Whether the player wants `game` shared, as last pressed on its end
    /// sheet.
    pub(super) fn end_shares(&self, game: &str) -> bool {
        shares(self.end_share.as_ref(), game)
    }

    /// What the end sheet of `game` says of its consent. Neither shared nor
    /// hidden while the gateway has not said so: a box that said "not shared"
    /// from the press on was wrong until the answer came.
    pub(super) fn end_consent(&self, game: &str) -> EndConsent<'_> {
        let wish = self.end_shares(game);
        let asking = self.end_asking.as_ref().is_some_and(|a| a.game == game);
        EndConsent {
            wish,
            settled: !asking && wish == shares(self.end_held.as_ref(), game),
            refused: self
                .end_refused
                .as_ref()
                .filter(|(of, _)| of == game)
                .map(|(_, why)| why.as_str()),
        }
    }
}

/// The consent as the end sheet draws it.
pub(super) struct EndConsent<'a> {
    /// What the player pressed.
    pub(super) wish: bool,
    /// Whether the gateway holds the same, and is not being asked for a
    /// change.
    pub(super) settled: bool,
    /// Why it did not take the last press.
    pub(super) refused: Option<&'a str>,
}

/// A control of the list.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ReplaysPress {
    /// Show this source.
    Source(SourceFilter),
    /// Show this result (`None`: any).
    Result(Option<Outcome>),
    /// The next order: newest, longest, most turns.
    CycleSort,
    /// The next table size: any, a duel, more players.
    CyclePlayers,
    /// Clear the replay search input.
    ClearSearch,
    /// Show every game again: no search, and no other filter.
    ClearFilters,
    /// To Play, to start a game.
    GoPlay,
    /// Watch entry `i` from its default perspective.
    Watch(usize),
    /// Watch entry `i` from this perspective.
    WatchFrom(usize, Perspective),
    /// Archive entry `i`: out of the list, under Archived (nothing is
    /// deleted: a local record moves to its archive folder, a hosted one
    /// is archived on the gateway, whose record stays).
    Archive(usize),
    /// Bring entry `i` back from the archive.
    Unarchive(usize),
    /// Share the viewer's hand and deck in entry `i`'s replays, or keep them
    /// (§18.2; a hosted game).
    Share(usize, bool),
    /// The next page of online games, or the first one again after it was
    /// missed.
    Older,
}

impl ReplaysPress {
    /// What a click on this control does.
    pub(super) fn handle(self, cx: super::press::Cx<'_, '_, '_, '_, '_>) {
        let state = cx.state;
        if state.menu.is_some() {
            state.menu = None;
        }
        match self {
            Self::Source(source) => {
                let source = if !state.can_use_server_replays()
                    && matches!(source, SourceFilter::Online | SourceFilter::House)
                {
                    SourceFilter::All
                } else {
                    source
                };
                state.replays.filters.source = source;
                if source == SourceFilter::Archived && state.replays.archived == Online::Unasked {
                    ask_archived(state, cx.mailbox);
                }
            }
            Self::Result(result) => {
                state.replays.filters.result = result.map_or(ResultFilter::Any, ResultFilter::Only);
            }
            Self::CycleSort => {
                state.replays.order = match state.replays.order {
                    Order::Newest => Order::Longest,
                    Order::Longest => Order::MostTurns,
                    Order::MostTurns => Order::Newest,
                };
            }
            Self::CyclePlayers => {
                state.replays.seats = match state.replays.seats {
                    Seats::Any => Seats::Duel,
                    Seats::Duel => Seats::Several,
                    Seats::Several => Seats::Any,
                };
            }
            Self::ClearSearch => {
                state.lobby.set_field(Field::ReplaySearch, "");
            }
            Self::ClearFilters => {
                state.lobby.set_field(Field::ReplaySearch, "");
                state.replays.filters = Filters::default();
                state.replays.seats = Seats::default();
            }
            Self::GoPlay => {
                state.hub = Hub::Tables;
            }
            Self::Watch(i) => watch(state, i, None),
            Self::WatchFrom(i, perspective) => watch(state, i, Some(perspective)),
            Self::Archive(i) => archive(state, cx.mailbox, i, true),
            Self::Unarchive(i) => archive(state, cx.mailbox, i, false),
            Self::Share(i, shared) => {
                if let Some(entry) = state.replays.library.entries().get(i).cloned()
                    && let EntrySource::Hosted { game, .. } = &entry.source
                    && entry.sharing == Some(!shared)
                {
                    state.replays.library.set_sharing(&entry.source, shared);
                    send_share(state, cx.mailbox, game, shared, refusal);
                }
            }
            Self::Older => ask_older(state, cx.mailbox),
        }
    }
}

/// A settlement ID is not a replay ID. Only a game this account actually
/// sees in the active gateway's library may open from its private profile.
pub(super) fn for_ranked(state: &LobbyState, game: Option<[u8; 16]>, seat: u8) -> Option<usize> {
    if !SHOWN
        || !state.can_use_server_replays()
        || state.lobby.awaiting().is_some()
        || !matches!(state.lobby.screen(), Screen::Table)
    {
        return None;
    }
    let id = uuid::Uuid::from_bytes(game?).to_string();
    state.replays.library.entries().iter().position(|entry| {
        matches!(&entry.source, EntrySource::Hosted {gateway,game} if gateway==&state.gateway && game==&id)
        && entry.seat==seat && entry.players.iter().any(|p|p.seat==seat && p.you)
    })
}

pub(super) fn refresh_for_ranked(state: &mut LobbyState, mailbox: &Mailbox) {
    if SHOWN && state.replays.online == Online::Unasked {
        ask_online(state, mailbox, 0);
    }
}

/// Opens entry `i` (the list's own index) from `perspective`, or the
/// viewer's seat.
pub(crate) fn watch(state: &mut LobbyState, i: usize, perspective: Option<Perspective>) {
    state.replays.reference_start = None;
    let Some(entry) = state.replays.library.entries().get(i).cloned() else {
        return;
    };
    let seat = baylee_core::ids::PlayerId::new(entry.seat);
    let perspective = perspective
        .filter(|p| entry.can.offers(*p))
        .unwrap_or(Perspective::Seat(seat));
    let source = match &entry.source {
        EntrySource::Local { file } => ReplayRef::Record(file.clone()),
        EntrySource::Hosted { game, .. } => ReplayRef::Hosted { game: game.clone() },
    };
    let verify = entry.check.verify();
    let ai_seats = entry.players.iter().filter(|p| p.model && !p.you);
    let ai_seats = ai_seats.map(|p| p.seat).collect();
    state.replays.watching = Some(entry);
    state.lobby.watch_replay(ReplayHandover {
        source,
        perspective,
        verify,
        from_end_screen: false,
        ai_seats,
    });
}

/// Open only a game the current library identifies. The moment is local
/// navigation and gives no additional access to a record.
pub(crate) fn reference(state: &mut LobbyState, i: usize, turn: Option<u32>) {
    watch(state, i, None);
    if let Some(turn) = turn
        && let Screen::Replay(handover) = state.lobby.screen()
        && let ReplayRef::Hosted { game } = &handover.source
    {
        state.replays.reference_start = Some((game.clone(), turn));
    }
}

/// The gateway did not take a change: the list, which shows this client's own
/// guess at the answer, is read again.
pub(super) fn refused(state: &mut LobbyState, why: String) {
    state.replays.forget_visit();
    state.lobby.say(why);
}

/// A page did not come. The list says so and can be asked for again: while
/// it counted as still asking, "older games" stayed grey for the whole visit
/// and the hosted games were missing without a word.
pub(super) fn unread(state: &mut LobbyState, archived: bool) {
    if archived {
        state.replays.archived = Online::Unasked;
    } else {
        state.replays.online = match state.replays.online {
            Online::Asking(0) => Online::Missed,
            _ => Online::Read,
        };
    }
    let lang = state.lobby.lang();
    state
        .lobby
        .say(ReplayPhrase::OnlineUnread.text(lang).to_string());
}

/// Asks the gateway for the account's archived games.
fn ask_archived(state: &mut LobbyState, mailbox: &Mailbox) {
    if !state.can_use_server_replays() {
        state.replays.archived = Online::Read;
        return;
    }
    let Some(token) = state.lobby.token() else {
        state.replays.archived = Online::Read;
        return;
    };
    state.replays.archived = Online::Asking(0);
    super::http::ask_aside_or::<ReplayPage>(
        &state.gateway,
        "/replays?archived=true&offset=0&limit=50",
        token,
        state.gateway_epoch,
        mailbox,
        Reply::ReplaysArchived,
        Some(Reply::ReplaysUnread { archived: true }),
    );
}

/// A page of archived online games arrived.
pub(super) fn archived_page(state: &mut LobbyState, page: &ReplayPage) {
    let gateway = state.gateway.clone();
    state.replays.library.add_archived_page(&gateway, 0, page);
    state.replays.archived = Online::Read;
}

/// Asks the gateway for a page of the account's games.
pub(crate) fn ask_online(state: &mut LobbyState, mailbox: &Mailbox, offset: u64) {
    if !state.can_use_server_replays() {
        return;
    }
    let Some(token) = state.lobby.token() else {
        return;
    };
    state.replays.online = Online::Asking(offset);
    super::http::ask_aside_or::<ReplayPage>(
        &state.gateway,
        &format!("/replays?offset={offset}&limit=20"),
        token,
        state.gateway_epoch,
        mailbox,
        Reply::Replays,
        Some(Reply::ReplaysUnread { archived: false }),
    );
}

/// Asks the gateway for its next page.
pub(super) fn ask_older(state: &mut LobbyState, mailbox: &Mailbox) {
    // The pages of an earlier visit may still be held: a first page that was
    // missed is asked for from its beginning.
    let offset = if state.replays.online == Online::Missed {
        0
    } else {
        state.replays.library.online_held
    };
    ask_online(state, mailbox, offset);
}

/// A page of online games arrived.
pub(super) fn online_page(state: &mut LobbyState, page: &ReplayPage) {
    let offset = match state.replays.online {
        Online::Asking(offset) => offset,
        _ => 0,
    };
    let gateway = state.gateway.clone();
    state.replays.library.add_page(&gateway, offset, page);
    state.replays.online = Online::Read;
}

/// While the chapter is open: reads the kept records once a visit, and asks
/// the gateway for the first page.
pub(super) fn visit(mut state: ResMut<LobbyState>, mailbox: Res<Mailbox>) {
    local::hear_moves(&mut state);
    if !state.reads(Chapter::Games) || !matches!(state.lobby.screen(), Screen::Table) {
        return;
    }
    if SHOWN && !state.replays.local_read {
        local::read(&mut state);
    }
    if state.replays.online == Online::Unasked {
        if state.can_use_server_replays() {
            ask_online(&mut state, &mailbox, 0);
        } else {
            state.replays.library.forget_online();
            state.replays.online = Online::Read;
        }
    }
}

/// The name a commander's `CardIndex` goes by, from the compiled pool.
pub(super) fn card_name(index: u32) -> Option<String> {
    // The pool stands in the order of its names, and a list of games asks for
    // two of them a row.
    static NAMES: LazyLock<BTreeMap<u32, &str>> = LazyLock::new(|| {
        let names = baylee_cards::generated_names::NAMES.iter().rev();
        names.map(|(name, card)| (card.get(), *name)).collect()
    });
    NAMES.get(&index).map(|name| (*name).to_string())
}

/// A way off an end sheet that opens a replay once the table is down
/// (`came_back` opens `ReplaysUi::next`): the game just played (Watch
/// replay), or the replay just watched again or from elsewhere.
pub(super) fn from_the_end(
    end: EndPress,
    state: &mut LobbyState,
    host: Option<&InstalledHost>,
    ai_seats: &[u8],
) {
    let seat_of = |n: u32| baylee_core::ids::PlayerId::new(u8::try_from(n).unwrap_or(0));
    let next = match (end, state.lobby.screen().clone()) {
        (EndPress::Replay, Screen::Seated(handover)) if handover.local => {
            let Some(host) = host else { return };
            let (Some(point), Some(record)) = (host.0.resume_point(), host.0.local_record()) else {
                return;
            };
            let seat = point.seat;
            state.replays.memory = Some(MemoryRecord {
                bytes: Arc::new(record.to_vec()),
                names: point.names,
                file: point.record,
            });
            state.replays.watching = None;
            ReplayHandover {
                source: ReplayRef::Memory,
                perspective: Perspective::Seat(seat),
                verify: Verify::Stop,
                from_end_screen: true,
                ai_seats: Vec::new(),
            }
        }
        (EndPress::Replay, Screen::Seated(handover)) if !handover.watching() => {
            state.replays.watching = None;
            ReplayHandover {
                source: ReplayRef::Hosted {
                    game: handover.game_id.clone(),
                },
                perspective: Perspective::Seat(seat_of(handover.seat)),
                verify: Verify::Stop,
                from_end_screen: true,
                ai_seats: ai_seats.to_vec(),
            }
        }
        (EndPress::WatchAgain | EndPress::WatchFrom, Screen::Replay(mut handover)) => {
            if let Some(status) = host.and_then(|h| h.0.replay()) {
                handover.perspective = status.perspective;
                handover.verify = status.verify;
                if end == EndPress::WatchFrom {
                    handover.perspective = status
                        .offers
                        .after(status.perspective, status.perspective.seat());
                }
            }
            handover
        }
        _ => return,
    };
    state.replays.next = Some(next);
}

#[cfg(test)]
mod house_tests {
    use super::{Lang, house_name};

    /// A record says `sharp`, and that is an identifier: a reader gets a word.
    #[test]
    fn a_house_seat_is_named_in_the_readers_words() {
        assert_eq!(house_name(Lang::En, "sharp"), "House (Sharp)");
        assert_eq!(house_name(Lang::De, "sharp"), "Haus (Scharf)");
    }

    #[test]
    fn a_level_nobody_here_knows_is_shown_as_it_was_kept() {
        assert_eq!(house_name(Lang::De, "uncanny"), "Haus (uncanny)");
        assert_eq!(house_name(Lang::De, ""), "Haus");
    }
}
