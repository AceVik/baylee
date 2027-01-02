//! Several decks for an AI's chair (`docs/client-lobby/teams.md` §"Several
//! decks for an AI"): what the room's deck picker holds while it is open
//! for such a chair, what a press in it asks for, and what each AI played
//! last time.
//!
//! The draw is never made here for a server that knows the question: it gets
//! the set and draws at the start. Only an older one, which takes one deck a
//! chair, is given a deck drawn here, and the chair says so.

mod keep;

use super::{can_pick_deck, host_game};
use crate::lobby::{LobbyState, Mailbox, Scrolled, deck_picker, dispatch};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::tablerules;
use baylee_client_core::lobby::{
    DeckSummary, GameSeat, GameSummary, ListedDeck, LobbyEvent, LobbyRequest, SeatKind, Support,
    library::HouseDeck, play,
};
use bevy::prelude::*;
use std::collections::BTreeMap;

/// Which decks the picker lists.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Group {
    #[default]
    All,
    Mine,
    House,
    Preconstructed,
    /// The ones chosen so far.
    Chosen,
}

/// Where a listed deck stands: its place is one of that list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shelf {
    /// The player's own decks.
    Mine,
    /// The decks the server offers everyone.
    Shared,
}

/// A control of the picker for an AI's chair, and of that chair's deck row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Press {
    /// Open the picker for a chair: for several decks, or for one.
    Open(u32, bool),
    Close,
    /// One of several, or one fixed deck.
    Several(bool),
    Group(Group),
    /// Take a deck, or put it back.
    Pick(Shelf, usize),
    /// The chair draws from the decks chosen.
    Use,
    /// The chair plays what it plays by itself.
    Own,
    /// The several decks this AI drew from last time.
    Again(u32),
    Remember(bool),
}

/// The picker's choice, and what is known of the room's AI chairs.
pub(in crate::lobby) struct State {
    memory: keep::Memory,
    several: bool,
    /// Deck ids in the order chosen.
    chosen: Vec<String>,
    group: Group,
    /// The room [`Self::chairs`] is about.
    room: String,
    chairs: BTreeMap<u32, Chair>,
    /// The decks on their way to a chair of this room.
    sending: Option<Sending>,
    /// Why the choice in the open picker was not taken.
    refused: Option<String>,
    /// Whether the server's decks were asked for in this room.
    shelf_asked: bool,
    /// Whether the room's chairs were wide enough for a set's pictures when
    /// last laid out (`seat::deck::fit_set_faces`).
    pub(super) wide_faces: bool,
}

/// Decks sent for a chair, until the table has taken or refused them.
struct Sending {
    seat: u32,
    decks: Vec<String>,
    /// Whose memory keeps them once they are taken; `None` for decks that
    /// came out of it, or that belong to no AI yet.
    keep: Option<(String, String)>,
    /// Nobody pressed for them just now.
    quiet: bool,
    /// Sent as they are, and not one of them for a server that takes one.
    whole: bool,
}

/// One AI's chair in this room, as far as this client had to do with it.
#[derive(Clone, Debug, Default)]
struct Chair {
    /// The AI last seen in it.
    ai: String,
    /// The host chose its decks here: nothing is chosen for them any more.
    by_hand: bool,
    /// Its AI's last decks were looked up.
    looked: bool,
    /// Its decks came out of that memory.
    remembered: bool,
    /// Decks it is to have once its new AI may take it.
    carried: Vec<String>,
    /// The deck ids it took last: not every server's list says them.
    sent: Vec<String>,
    /// The deck drawn here for a server that takes only one.
    drawn: Option<String>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            memory: keep::Memory::load(),
            several: false,
            chosen: Vec::new(),
            group: Group::All,
            room: String::new(),
            chairs: BTreeMap::new(),
            sending: None,
            refused: None,
            shelf_asked: false,
            wide_faces: true,
        }
    }
}

impl State {
    pub(super) fn several(&self) -> bool {
        self.several
    }

    pub(super) fn chosen(&self) -> &[String] {
        &self.chosen
    }

    pub(super) fn group(&self) -> Group {
        self.group
    }

    /// Why the choice in the open picker was not taken.
    pub(super) fn refused(&self) -> Option<&str> {
        self.refused.as_deref()
    }

    fn chair(&self, game: &str, seat: u32) -> Option<&Chair> {
        (self.room == game).then(|| self.chairs.get(&seat))?
    }

    /// Whether decks are on their way to a chair, or refused and still to be
    /// answered for.
    pub(super) fn sending(&self) -> bool {
        self.sending.is_some()
    }

    /// Whether the table took these decks for a chair.
    pub(super) fn took(&self, game: &str, seat: u32, decks: &[String]) -> bool {
        self.chair(game, seat)
            .is_some_and(|chair| chair.sent == decks)
    }

    /// The chair's decks are the ones its AI had last time.
    pub(super) fn remembered(&self, game: &str, seat: u32) -> bool {
        self.chair(game, seat).is_some_and(|chair| chair.remembered)
    }

    /// The deck this client drew for a server that takes one deck a chair.
    pub(in crate::lobby) fn drawn(&self, game: &str, seat: u32) -> Option<&str> {
        self.chair(game, seat)?.drawn.as_deref()
    }

    #[cfg(test)]
    pub(in crate::lobby) fn chosen_for_test(&self) -> &[String] {
        &self.chosen
    }

    #[cfg(test)]
    pub(in crate::lobby) fn choose_for_test(&mut self, more: &[String]) {
        self.chosen.extend_from_slice(more);
    }

    fn enter(&mut self, game: &str) {
        if self.room != game {
            game.clone_into(&mut self.room);
            self.chairs.clear();
            self.sending = None;
            self.shelf_asked = false;
        }
    }
}

/// Whether this chair is an AI's to choose decks for: nobody sits in it.
pub(super) fn unmanned(seat: &GameSeat) -> bool {
    seat.unmanned()
}

/// The AI in a chair, as the memory names it; `None` for an open chair.
fn ai_of(state: &LobbyState, seat: &GameSeat) -> Option<String> {
    if seat.you {
        return None;
    }
    if let Some(hosted) = seat.hosted.as_ref().filter(|hosted| hosted.standing()) {
        return Some(format!("hosted:{}", hosted.profile));
    }
    if let Some(planned) = state.llm.planned(seat.seat) {
        return Some(format!("llm:{}", planned.profile));
    }
    // PLATFORM(browser): a companion pairs over this machine's loopback.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    let paired = u8::try_from(seat.seat).is_ok_and(|at| {
        state
            .offline
            .as_ref()
            .and_then(|table| table.mcp()?.pairing(at))
            .is_some()
    });
    // PLATFORM(browser): so none is paired there.
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    let paired = false;
    if seat.delegated_by.is_some() || paired {
        return Some("mcp".into());
    }
    (seat.kind == SeatKind::Ai).then(|| format!("house:{}", seat.ai.as_deref().unwrap_or("steady")))
}

/// Whether an AI is in this chair, and not only a place for one.
pub(super) fn has_ai(state: &LobbyState, seat: &GameSeat) -> bool {
    ai_of(state, seat).is_some()
}

/// The AI a choice in the open picker is kept for: the one being chosen in
/// the chair's sheet under it, else the one in the chair.
pub(super) fn keeper(state: &LobbyState, seat: &GameSeat) -> Option<String> {
    if state.chair_sheet == Some(seat.seat)
        && !state.hosted_sheet
        && let Some(model) = state.llm.draft().and_then(|draft| draft.model.as_ref())
    {
        return Some(format!("llm:{}", model.profile));
    }
    ai_of(state, seat)
}

/// Whether the next table gives this chair's AI the decks chosen now.
pub(super) fn remembers(state: &LobbyState, seat: &GameSeat) -> Option<bool> {
    let (scope, ai) = (keep::scope(state)?, keeper(state, seat)?);
    Some(state.ai_decks.memory.remembers(&scope, &ai))
}

/// The several decks this chair's AI drew from last time, as far as they are
/// still there and may be played here.
pub(in crate::lobby) fn last_several(
    state: &LobbyState,
    game: &GameSummary,
    seat: &GameSeat,
) -> Vec<String> {
    let Some((scope, ai)) = keep::scope(state).zip(ai_of(state, seat)) else {
        return Vec::new();
    };
    still_there(state, game, state.ai_decks.memory.several(&scope, &ai))
}

fn still_there(state: &LobbyState, game: &GameSummary, kept: &[String]) -> Vec<String> {
    kept.iter()
        .filter(|id| {
            find(state, id).is_some_and(|deck| refusal(game, &deck, state.lobby.lang()).is_none())
        })
        .take(state.lobby.most_decks())
        .cloned()
        .collect()
}

/// A deck by its id, from the player's own or the server's.
pub(in crate::lobby) fn find(state: &LobbyState, id: &str) -> Option<DeckSummary> {
    state
        .lobby
        .decks()
        .iter()
        .find(|deck| deck.id == id)
        .cloned()
        .or_else(|| {
            let shelf = &state.lobby.library().house;
            let deck = shelf.iter().find(|deck| deck.id == id)?;
            Some(shared(state, deck))
        })
}

/// One of the server's decks as this table's picker shows it: with what is
/// against it, which its row does not carry. Offline the same deck is among
/// the player's own, whose rows do.
pub(super) fn shared(state: &LobbyState, deck: &HouseDeck) -> DeckSummary {
    let own = state.lobby.decks().iter().find(|own| own.id == deck.id);
    let verdict = own
        .map(|own| &own.legality)
        .or_else(|| state.lobby.shelf_deck_illegal(&deck.id));
    DeckSummary {
        legality: verdict.cloned().unwrap_or_default(),
        ..summary(deck)
    }
}

/// One of the server's decks as the picker shows a deck.
pub(in crate::lobby) fn summary(deck: &HouseDeck) -> DeckSummary {
    DeckSummary {
        id: deck.id.clone(),
        name: deck.name.clone(),
        format: deck.format.clone(),
        copies: deck.copies,
        cards: deck.cards,
        identity: deck.identity.clone(),
        commanders: deck.commanders.clone(),
        leaders: deck.leaders.clone(),
        signature: deck.signature.clone(),
        blocked: deck.blocked.clone(),
        unplayable: deck.unplayable,
        ..default()
    }
}

/// Whether this table names what formats its decks are of; one that does not
/// takes any.
pub(super) fn names_formats(game: &GameSummary) -> bool {
    !game.rules.all().formats.is_empty()
        || play::table_format(game).is_some_and(|format| {
            format != play::DUEL && format != play::MIXED && format != "freeform"
        })
}

/// Why an AI cannot have this deck at this table.
pub(in crate::lobby) fn refusal(
    game: &GameSummary,
    deck: &DeckSummary,
    lang: Lang,
) -> Option<String> {
    if let Some(why) = baylee_client_core::lobby::shelf::not_ready(lang, deck) {
        return Some(why);
    }
    if !names_formats(game) {
        return None;
    }
    if !tablerules::admits(game, &deck.format) {
        let label = tablerules::table_words(lang, game).unwrap_or_default();
        return Some(Phrase::RoomOtherFormat.fill(lang, &[&label]));
    }
    breaks_its_format(deck).then(|| Phrase::DeckTileIllegal.text(lang).to_owned())
}

/// Whether a deck breaks its format's rules in more than its sideboard, which
/// no AI plays.
pub(super) fn breaks_its_format(deck: &DeckSummary) -> bool {
    deck.legality.illegal() && !deck.legality.only_its_sideboard()
}

/// The deck a listed one is, where this player may open it. A deck lent by a
/// private library is listed without its id: the host knows it again by what
/// was sent for this chair, else by a name only one of theirs has.
pub(super) fn known(
    state: &LobbyState,
    game: &GameSummary,
    seat: u32,
    listed: &ListedDeck,
) -> Option<DeckSummary> {
    if let Some(id) = &listed.deck_id {
        return find(state, id);
    }
    if !game.yours {
        return None;
    }
    let same = |deck: &DeckSummary| deck.name == listed.name && deck.format == listed.format;
    let sent = state.ai_decks.chair(&game.id, seat);
    if let Some(deck) = sent
        .into_iter()
        .flat_map(|chair| &chair.sent)
        .filter_map(|id| find(state, id))
        .find(same)
    {
        return Some(deck);
    }
    let mut own = state.lobby.decks().iter().filter(|deck| same(deck));
    let deck = own.next()?;
    own.next().is_none().then(|| deck.clone())
}

/// The ids of the decks the host gave a chair.
pub(super) fn given(state: &LobbyState, game: &GameSummary, seat: u32) -> Vec<String> {
    let listed = state.lobby.chair_decks(&game.id, seat);
    if let Some(sent) = state
        .ai_decks
        .chair(&game.id, seat)
        .map(|chair| &chair.sent)
        && sent.len() == listed.len()
        && sent.iter().zip(listed).all(|(id, deck)| {
            find(state, id).is_some_and(|sent| sent.name == deck.name && sent.format == deck.format)
        })
    {
        return sent.clone();
    }
    listed
        .iter()
        .filter_map(|deck| known(state, game, seat, deck))
        .map(|deck| deck.id)
        .collect()
}

/// The room's host and the chair, where the host may choose its decks.
fn hosted_chair(state: &LobbyState, seat: u32) -> Option<(&GameSummary, &GameSeat)> {
    let game = host_game(state)?;
    let chair = game.seats.iter().find(|chair| chair.seat == seat)?;
    (unmanned(chair) && can_pick_deck(game, chair, crate::lobby::lan::alone(state)))
        .then_some((game, chair))
}

/// The picker opens for `seat` on what the chair has now.
pub(super) fn open(state: &mut LobbyState, seat: u32, several: Option<bool>) {
    let chosen = hosted_chair(state, seat).map_or_default(|(game, _)| given(state, game, seat));
    let picker = &mut state.ai_decks;
    picker.several = several.unwrap_or(chosen.len() > 1);
    picker.chosen = chosen;
    picker.group = Group::All;
    picker.refused = None;
}

/// Puts the picker away and leaves whatever is under it.
pub(in crate::lobby) fn close(state: &mut LobbyState) {
    if state.room_deck_seat.take().is_some() {
        deck_picker::finish(state);
        state.lobby.park_caret();
    }
}

/// Notes that the host chose this chair's decks, and says whose memory they
/// belong in once the table has them.
fn by_hand(state: &mut LobbyState, seat: u32) -> Option<(String, String)> {
    let (game, chair) = hosted_chair(state, seat)?;
    let (game, ai) = (game.id.clone(), keeper(state, chair));
    let scope = keep::scope(state);
    let picker = &mut state.ai_decks;
    picker.enter(&game);
    let entry = picker.chairs.entry(seat).or_default();
    entry.by_hand = true;
    entry.remembered = false;
    entry.carried.clear();
    entry.drawn = None;
    scope.zip(ai)
}

/// What the table said to the decks last sent. Only what it took is kept
/// for the AI's next table: a set refused here would else come back there,
/// and be refused again. The picker they were chosen in is done once they are
/// taken; refused, it stays open with the choice and says why. A server that
/// turns out to take one deck a chair is given one of those the host chose,
/// once: whatever it says to that is the answer.
fn answered(state: &mut LobbyState) -> Option<LobbyRequest> {
    let taken = state.lobby.choice_ended()?;
    let sent = state.ai_decks.sending.take()?;
    let chair = state.ai_decks.chairs.entry(sent.seat).or_default();
    if taken {
        chair.sent.clone_from(&sent.decks);
        if let Some((scope, ai)) = sent.keep {
            state.ai_decks.memory.keep(&scope, &ai, sent.decks);
        }
        if !sent.quiet && state.room_deck_seat == Some(sent.seat) {
            close(state);
        }
        return None;
    }
    chair.remembered = false;
    chair.drawn = None;
    if sent.quiet {
        return None;
    }
    if sent.whole && state.lobby.several_decks() == Support::No && !sent.decks.is_empty() {
        return give(state, sent.seat, &sent.decks, sent.keep);
    }
    let why = state.lobby.status();
    state.ai_decks.refused = (!why.is_empty()).then(|| why.to_owned());
    None
}

/// Asks the server to give the chair these decks. An older server gets one
/// of them, drawn here, and none that only a newer one can give an AI.
fn give(
    state: &mut LobbyState,
    seat: u32,
    decks: &[String],
    keep: Option<(String, String)>,
) -> Option<LobbyRequest> {
    state.ai_decks.refused = None;
    if state.lobby.several_decks() == Support::No {
        let own = |id: &String| state.lobby.decks().iter().any(|deck| deck.id == *id);
        let left: Vec<String> = decks.iter().filter(|id| own(id)).cloned().collect();
        if left.len() < decks.len() {
            // The picker lists them no more. The player hears of it and
            // chooses again among what is left.
            let why = Phrase::AiDecksOnlyYours.text(state.lobby.lang()).to_owned();
            state.lobby.apply(LobbyEvent::Failed(why.clone()));
            state.ai_decks.chosen = left;
            state.ai_decks.refused = Some(why);
            return None;
        }
    }
    let (request, drawn) = ask(state, seat, decks)?;
    state.lobby.watch_choice(false);
    state.ai_decks.sending = Some(Sending {
        seat,
        decks: decks.to_vec(),
        keep,
        quiet: false,
        whole: matches!(request, LobbyRequest::SetChairDecks { .. }),
    });
    state.ai_decks.chairs.entry(seat).or_default().drawn = drawn;
    Some(request)
}

/// The request that gives a chair these decks, and the name of the one
/// drawn here where the server takes only one.
fn ask(
    state: &mut LobbyState,
    seat: u32,
    decks: &[String],
) -> Option<(LobbyRequest, Option<String>)> {
    let (game, _) = hosted_chair(state, seat)?;
    let game = game.id.clone();
    let own: Vec<usize> = decks
        .iter()
        .filter_map(|id| state.lobby.decks().iter().position(|deck| deck.id == *id))
        .collect();
    let single = decks.len() == 1 && own.len() == 1;
    match state.lobby.several_decks() {
        Support::No => {}
        // Every server knows how to give a chair one of the player's decks.
        Support::Unknown if single => {}
        Support::Yes | Support::Unknown => return Some((send(state, &game, seat, decks)?, None)),
    }
    let at = *own.get(crate::lobby::offline::even_index(own.len()))?;
    let name = state.lobby.decks()[at].name.clone();
    let request = state.lobby.seat_deck_at(&game, seat, at, false)?;
    state.ai_decks.enter(&game);
    Some((request, (own.len() > 1).then_some(name)))
}

fn send(state: &mut LobbyState, game: &str, seat: u32, decks: &[String]) -> Option<LobbyRequest> {
    let request = state.lobby.set_chair_decks(game, seat, decks.to_vec())?;
    state.ai_decks.enter(game);
    Some(request)
}

/// [`send`] for decks nobody pressed for just now: a table that refuses
/// them leaves the chair what it had, without a word.
fn send_quietly(
    state: &mut LobbyState,
    game: &str,
    seat: u32,
    decks: &[String],
) -> Option<LobbyRequest> {
    let request = send(state, game, seat, decks)?;
    state.lobby.watch_choice(true);
    state.ai_decks.sending = Some(Sending {
        seat,
        decks: decks.to_vec(),
        keep: None,
        quiet: true,
        whole: true,
    });
    Some(request)
}

/// The request for the decks the host chose for a chair.
pub(in crate::lobby) fn chosen(
    state: &mut LobbyState,
    seat: u32,
    decks: &[String],
) -> Option<LobbyRequest> {
    let keep = by_hand(state, seat);
    give(state, seat, decks, keep)
}

/// Gives the chair these decks because the host said so. The picker stays
/// until the table has them ([`answered`]), and while the lobby talks a press
/// is not lost with it.
pub(super) fn choose(state: &mut LobbyState, mailbox: &Mailbox, seat: u32, decks: &[String]) {
    if state.lobby.busy() {
        return;
    }
    let request = chosen(state, seat, decks);
    dispatch(state, mailbox, request);
}

/// The deck a tile stands for.
fn listed(state: &LobbyState, shelf: Shelf, at: usize) -> Option<DeckSummary> {
    match shelf {
        Shelf::Mine => state.lobby.decks().get(at).cloned(),
        Shelf::Shared => {
            let deck = state.lobby.library().house.get(at)?;
            Some(shared(state, deck))
        }
    }
}

pub(super) fn handle(
    press: Press,
    state: &mut LobbyState,
    mailbox: &Mailbox,
    scrolled: &mut Scrolled,
) {
    match press {
        Press::Open(seat, several) => {
            super::open_deck_picker(state, mailbox, scrolled, seat);
            open(state, seat, Some(several));
        }
        Press::Close => close(state),
        Press::Again(seat) => {
            let decks = hosted_chair(state, seat)
                .map_or_default(|(game, chair)| last_several(state, game, chair));
            if !decks.is_empty() {
                choose(state, mailbox, seat, &decks);
            }
        }
        Press::Several(several) => {
            state.ai_decks.several = several;
            if state.ai_decks.group == Group::Chosen {
                state.ai_decks.group = Group::All;
            }
        }
        Press::Group(group) => {
            state.ai_decks.group = group;
            state.deck_picker.page = 0;
            scrolled.set(crate::lobby::List::DeckPicker, 0.);
        }
        Press::Pick(shelf, at) => pick(state, mailbox, shelf, at),
        Press::Use => {
            let decks = state.ai_decks.chosen.clone();
            if let Some(seat) = state.room_deck_seat.filter(|_| !decks.is_empty()) {
                choose(state, mailbox, seat, &decks);
            }
        }
        Press::Own => {
            if let Some(seat) = state.room_deck_seat {
                choose(state, mailbox, seat, &[]);
            }
        }
        Press::Remember(on) => remember(state, on),
    }
}

fn pick(state: &mut LobbyState, mailbox: &Mailbox, shelf: Shelf, at: usize) {
    let Some(seat) = state.room_deck_seat else {
        return;
    };
    let (Some(deck), Some((game, _))) = (listed(state, shelf, at), hosted_chair(state, seat))
    else {
        return;
    };
    let refused = refusal(game, &deck, state.lobby.lang()).is_some();
    let most = state.lobby.most_decks();
    let picker = &mut state.ai_decks;
    if picker.several {
        if let Some(at) = picker.chosen.iter().position(|id| *id == deck.id) {
            picker.chosen.remove(at);
        } else if !refused && picker.chosen.len() < most {
            picker.chosen.push(deck.id);
        }
        if picker.chosen.is_empty() && picker.group == Group::Chosen {
            picker.group = Group::All;
        }
    } else if !refused {
        choose(state, mailbox, seat, &[deck.id]);
    }
}

/// Turned on, the decks the chair has now are kept at once.
fn remember(state: &mut LobbyState, on: bool) {
    let Some((game, chair)) = state
        .room_deck_seat
        .and_then(|seat| hosted_chair(state, seat))
    else {
        return;
    };
    let Some((scope, ai)) = keep::scope(state).zip(keeper(state, chair)) else {
        return;
    };
    let now = given(state, game, chair.seat);
    state.ai_decks.memory.switch(&scope, &ai, on);
    if on {
        state.ai_decks.memory.keep(&scope, &ai, now);
    }
}

/// The chair is opened for another AI, and the server takes the last one's
/// decks away with it: they are given back to the chair once it is open.
pub(super) fn carry(state: &mut LobbyState, seat: u32) {
    let Some((game, _)) = hosted_chair(state, seat) else {
        return;
    };
    let decks = given(state, game, seat);
    let game = game.id.clone();
    state.ai_decks.enter(&game);
    state.ai_decks.chairs.entry(seat).or_default().carried = decks;
}

/// Reads which decks the room's chairs draw from, and gives an AI that has
/// just come to a table of ours the decks it had last time: once a chair,
/// never over decks chosen here or already given.
pub(in crate::lobby) fn tend(mut state: ResMut<LobbyState>, mailbox: Res<Mailbox>) {
    if !state.is_changed() {
        return;
    }
    let quiet = state.bypass_change_detection();
    let request = next(quiet);
    if request.is_some() {
        dispatch(&mut state, &mailbox, request);
    }
}

/// What is to be asked for the room's AI chairs now.
pub(in crate::lobby) fn next(state: &mut LobbyState) -> Option<LobbyRequest> {
    // Every local table has the same id, so the last one's chairs are
    // forgotten as it is left and not as the next is entered.
    if state.lobby.awaiting().is_none() {
        state.ai_decks.enter("");
        state.lobby.leave_chair_decks();
        return None;
    }
    let own = answered(state);
    // The presses of the host's assistant are told apart by their answers,
    // so nothing else is asked for between them.
    if own.is_some() || state.room_steps.running() {
        return own;
    }
    state
        .lobby
        .read_chair_decks()
        .or_else(|| ask_for_the_shelf(state))
        .or_else(|| settle(state))
}

/// The server's decks, for a picker that lists them and a memory that names
/// one of them. Asked once a room.
fn ask_for_the_shelf(state: &mut LobbyState) -> Option<LobbyRequest> {
    let game = host_game(state)?;
    let library = state.lobby.library();
    if state.lobby.busy() || !library.house.is_empty() || library.loading {
        return None;
    }
    let scope = keep::scope(state);
    let memory = &state.ai_decks.memory;
    let wanted = game.seats.iter().filter(|seat| unmanned(seat)).any(|seat| {
        state.room_deck_seat == Some(seat.seat)
            || scope
                .as_ref()
                .zip(ai_of(state, seat))
                .is_some_and(|(scope, ai)| {
                    memory
                        .decks(scope, &ai)
                        .iter()
                        .chain(memory.several(scope, &ai))
                        .any(|id| find(state, id).is_none())
                })
            || state
                .lobby
                .chair_decks(&game.id, seat.seat)
                .iter()
                .filter_map(|deck| deck.deck_id.as_deref())
                .any(|id| find(state, id).is_none())
    });
    let game = game.id.clone();
    state.ai_decks.enter(&game);
    if !wanted || state.ai_decks.shelf_asked {
        return None;
    }
    state.ai_decks.shelf_asked = true;
    state.lobby.browse_house()
}

/// The first chair that is to have decks it has not.
fn settle(state: &mut LobbyState) -> Option<LobbyRequest> {
    if state.lobby.busy()
        || state.lobby.several_decks() != Support::Yes
        || state.lobby.library().loading
        || state.room_deck_seat.is_some()
        || state.chair_sheet.is_some()
    {
        return None;
    }
    let game = host_game(state)?.clone();
    state.ai_decks.enter(&game.id);
    let scope = keep::scope(state);
    for seat in game.seats.iter().filter(|seat| unmanned(seat)) {
        let at = seat.seat;
        let has = !state.lobby.chair_decks(&game.id, at).is_empty();
        let entry = state.ai_decks.chairs.entry(at).or_default();
        if !entry.carried.is_empty() && (seat.kind != SeatKind::Ai || has) {
            let decks = std::mem::take(&mut entry.carried);
            if !has {
                return send_quietly(state, &game.id, at, &decks);
            }
        }
        let Some(ai) = ai_of(state, seat) else {
            // An open chair without decks: whoever comes next is new here.
            if !has {
                state.ai_decks.chairs.remove(&at);
            }
            continue;
        };
        let entry = state.ai_decks.chairs.entry(at).or_default();
        if entry.ai != ai {
            entry.ai.clone_from(&ai);
            entry.looked = false;
        }
        if std::mem::replace(&mut entry.looked, true) || entry.by_hand || (has && !entry.remembered)
        {
            continue;
        }
        // Whose memory it is has not been said yet.
        let Some(scope) = &scope else {
            entry.looked = false;
            continue;
        };
        // A companion that brought its own deck plays it.
        if ai == "mcp" && !has && !seat.deck.is_empty() {
            continue;
        }
        let kept = state.ai_decks.memory.decks(scope, &ai).to_vec();
        let decks = still_there(state, &game, &kept);
        if decks.len() < kept.len() && state.lobby.decks().is_empty() {
            // The player's own decks are not read yet.
            if let Some(entry) = state.ai_decks.chairs.get_mut(&at) {
                entry.looked = false;
            }
            continue;
        }
        if decks.is_empty()
            && let Some(entry) = state.ai_decks.chairs.get_mut(&at)
        {
            // Whatever the chair has was another AI's last choice.
            entry.remembered = false;
        }
        if decks.is_empty() || decks == given(state, &game, at) {
            continue;
        }
        let request = send_quietly(state, &game.id, at, &decks);
        if let Some(entry) = state.ai_decks.chairs.get_mut(&at) {
            entry.remembered = request.is_some();
            entry.looked = request.is_some();
        }
        return request;
    }
    None
}
