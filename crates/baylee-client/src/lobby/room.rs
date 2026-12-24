//! A dedicated waiting room: host rules beside each player's own deck choice.
use super::menus::ShellMenu;
use super::press::Cx;
#[allow(clippy::wildcard_imports)]
use super::*;
use super::{FieldLook, Masked, button, heading, note, row, text_field};
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::surfaces::{self, MenuItem};
use crate::shellkit::{Frame as ShellFrame, Role, px_fixed, tokens};
use baylee_client_core::lobby::room::Adjustment;
use baylee_client_core::social::ChatPhrase;
pub(super) mod aidecks;
pub(super) mod assist;
mod cards;
mod hosted;
use hosted::hosted_sheet;
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub(super) mod api;
mod chair;
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub(super) mod mcp;
#[cfg(test)]
pub(crate) use page::testing as page_testing;
mod page;
pub(super) mod panes;
pub(super) mod places;
pub(super) mod presets;
mod rules;
mod seat;
pub(super) mod table_rules;
pub(super) use seat::fit_set_faces;
#[cfg(not(target_arch = "wasm32"))]
pub(super) use seat::install_deck_frames;
pub(super) use seat::motion;
pub(super) use seat::reasons;
pub(super) mod teams;
pub(super) use page::draw;

fn starting_cards(seat: &baylee_core::preset::RoomSeatSetup) -> String {
    use std::fmt::Write as _;
    let mut text = String::new();
    for (at, card) in seat.permanents.iter().enumerate() {
        text.push_str("  ·  ");
        text.push_str(card);
        if let Some(counters) = seat.counters.get(at) {
            for c in counters {
                let _ = write!(text, " ({} ×{})", c.kind, c.amount);
            }
        }
    }
    text
}

pub(super) fn host_game(state: &LobbyState) -> Option<&GameSummary> {
    let ticket = state.lobby.awaiting()?;
    state
        .lobby
        .games()
        .iter()
        .find(|g| g.id == ticket.game_id && g.state == "waiting" && g.yours)
}

fn panel(commands: &mut Commands, parent: Entity, kit: Kit, accent: Color) -> Entity {
    let pane = section(commands, kit, accent);
    commands.entity(parent).add_child(pane);
    pane
}

fn section(commands: &mut Commands, kit: Kit, accent: Color) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(10.),
                padding: UiRect::all(kit.m.px(14.)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(tokens::PANEL.with_alpha(0.94)),
            BackgroundGradient::from(LinearGradient::to_right(vec![
                ColorStop::new(accent.with_alpha(0.09), percent(0)),
                ColorStop::new(Color::NONE, percent(90)),
            ])),
            BorderColor::all(accent.with_alpha(0.48)),
            surfaces::elevation_card(),
            Pickable::IGNORE,
        ))
        .id()
}

/// Mirror the gateway: a host chooses for automated and open chairs,
/// while a person keeps control of their own deck.
fn can_pick_deck(game: &GameSummary, seat: &client_core::lobby::GameSeat, offline: bool) -> bool {
    game.state == "waiting"
        && (seat.you
            || (game.yours
                && (offline
                    || seat.kind == SeatKind::Ai
                    || !seat.taken
                    || seat.delegated_by.is_some()
                    || seat
                        .hosted
                        .as_ref()
                        .is_some_and(client_core::lobby::hosted::HostedChair::standing))))
}

/// The room's deck picker for one chair, over whatever is open there.
fn open_deck_picker(state: &mut LobbyState, mailbox: &Mailbox, scrolled: &mut Scrolled, seat: u32) {
    presets::close(state);
    state.room_setup_seat = None;
    state.room_card_edit = None;
    state.room_deck_seat = Some(seat);
    super::deck_picker::begin(state, scrolled, super::deck_picker::State::default());
    if state.lobby.decks().is_empty() && !state.lobby.busy() {
        let request = state.lobby.refresh();
        dispatch(state, mailbox, request);
    }
}

/// Resolve a deck press against the current chair, including its ownership.
pub(super) fn deck_request(
    state: &mut LobbyState,
    index: usize,
    chair: u32,
    deck: usize,
) -> Option<LobbyRequest> {
    let game = state.lobby.games().get(index)?;
    let seat = game.seats.iter().find(|seat| seat.seat == chair)?;
    if !can_pick_deck(game, seat, super::lan::alone(state))
        || !state.lobby.decks().get(deck)?.blocked.is_empty()
    {
        return None;
    }
    let (game, yours) = (game.id.clone(), seat.you);
    state.lobby.seat_deck_at(&game, chair, deck, yours)
}

/// Why Start does nothing yet, said where the host looks: the chairs not
/// ready by name, the rules not applied, the gateway without a game host.
fn start_reason(state: &LobbyState, game: &GameSummary, lang: Lang) -> Option<String> {
    let lobby = &state.lobby;
    if !game.yours {
        return None;
    }
    if state.team_batch.is_some() {
        return Some(Phrase::ArrangingTable.text(lang).into());
    }
    if game
        .places
        .as_ref()
        .is_some_and(|p| p.offers.iter().any(|o| o.setup))
    {
        return Some(Phrase::RoomResolveSeats.text(lang).into());
    }
    if let Some(conflict) = teams::conflict(game) {
        return Some(conflict.text(lang).into());
    }
    if !lobby.games_can_start() {
        return Some(Phrase::PlayNoHost.text(lang).to_string());
    }
    if lobby.room_dirty() {
        return Some(Phrase::RoomDraft.text(lang).to_string());
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    if state.online_mcp.waiting(&game.id) {
        return Some(Phrase::RoomMcpOnlineWaiting.text(lang).into());
    }
    let open = game.seats.iter().filter(|s| s.open()).count();
    if open > 0 {
        return Some(Phrase::RoomOpenSeats.fill_count(lang, open, &[]));
    }
    let waiting: Vec<String> = game
        .seats
        .iter()
        .filter(|s| !s.host && s.kind == SeatKind::Human && s.taken && !s.ready)
        .filter_map(|s| s.player.clone())
        .collect();
    if !waiting.is_empty() {
        return Some(Phrase::RoomWaitingFor.fill(lang, &[&waiting.join(", ")]));
    }
    // The start itself turns such a deck away: say so before the press does.
    if let Some(seat) = game.seats.iter().find(|seat| seat.off_list) {
        let number = seat.seat.saturating_add(1).to_string();
        return Some(format!(
            "{} · {}",
            Phrase::SeatNumbered.fill(lang, &[&number]),
            Phrase::RoomOffList.text(lang)
        ));
    }
    if !game.startable {
        return Some(Phrase::RoomNotStartable.text(lang).to_string());
    }
    if lobby.busy() {
        return Some(Phrase::VeilTalking.text(lang).to_string());
    }
    None
}

/// The press `Ctrl/Cmd+Enter` makes in a room: Start, for its host.
pub(super) fn start_press(state: &LobbyState) -> Option<Press> {
    let handover = state.lobby.awaiting()?;
    let index = state
        .lobby
        .games()
        .iter()
        .position(|g| g.id == handover.game_id && g.state == "waiting")?;
    let game = &state.lobby.games()[index];
    (game.yours && start_reason(state, game, state.lobby.lang()).is_none())
        .then_some(Press::Room(RoomPress::StartRoom(index)))
}

/// A seat `⋯`'s items, per chair kind (§5): a person — Make host, Team,
/// Life and starting position; the house or a language model — the same
/// two, and Make it an open seat.
fn seat_menu(state: &LobbyState, index: usize, seat: u8) -> Vec<MenuItem<'static, Press>> {
    let lobby = &state.lobby;
    let lang = lobby.lang();
    let Some(game) = lobby.games().get(index) else {
        return Vec::new();
    };
    let Some(chair) = game.seats.iter().find(|s| s.seat == u32::from(seat)) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    if super::lan::alone(state) && game.yours && !chair.you && seat != 0 && game.state == "waiting"
    {
        let api = state
            .offline
            .as_ref()
            .and_then(|o| o.mcp()?.pairing(seat)?.api)
            .is_some();
        mcp::menu(&mut items, lang, seat, chair.kind, index, api);
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    let mcp_owned = mcp::online::menu(&mut items, state, game, chair, seat, lang);
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    let mcp_owned = false;
    if !game.yours {
        return items;
    }
    // A hosted model on its way is not a person to hand the room to.
    let hosted = chair
        .hosted
        .as_ref()
        .is_some_and(client_core::lobby::hosted::HostedChair::standing);
    let person =
        chair.kind == SeatKind::Human && chair.taken && chair.delegated_by.is_none() && !hosted;
    if person && !chair.you && state.offline.is_none() {
        items.push(super::menus::item(
            Phrase::RoomMakeHost.text(lang),
            Press::Room(RoomPress::HandOver(index, chair.seat)),
        ));
    }
    if game.seats.iter().any(|s| s.team.is_some()) {
        let next = chair.team.map_or(1, |t| {
            if usize::from(t) >= game.seats.len() {
                0
            } else {
                t + 1
            }
        });
        items.push(super::menus::item(
            Phrase::RoomNextTeam.text(lang),
            Press::Room(RoomPress::SeatTeam(index, chair.seat, next)),
        ));
    }
    if !game.setup.two_headed_giant {
        items.push(super::menus::item(
            Phrase::RoomLifeOverride.text(lang),
            Press::Room(RoomPress::LifeOverride(seat)),
        ));
    }
    items.push(super::menus::item(
        Phrase::RoomStartingPosition.text(lang),
        Press::Room(RoomPress::RoomSetup(seat)),
    ));
    if !person && !super::lan::alone(state) && !mcp_owned && !chair.open() {
        items.push(super::menus::danger(
            Phrase::RoomMakeOpen.text(lang),
            Press::Room(RoomPress::SeatKind(index, chair.seat, SeatKind::Human)),
        ));
    }
    if chair.removable {
        items.push(super::menus::danger(
            Phrase::RoomRemovePlayer.text(lang),
            Press::Room(RoomPress::RemovePlayer(index, chair.seat)),
        ));
    }
    items
}
fn add_heading(commands: &mut Commands, parent: Entity, fonts: &UiFonts, m: Metrics, text: &str) {
    let e = heading(commands, fonts, m, text);
    commands.entity(parent).add_child(e);
}
fn add_note(commands: &mut Commands, parent: Entity, fonts: &UiFonts, m: Metrics, text: &str) {
    let e = note(commands, fonts, m, text);
    commands.entity(parent).add_child(e);
}
#[allow(clippy::too_many_arguments)] // standard field with room ownership
fn field(
    commands: &mut Commands,
    parent: Entity,
    state: &LobbyState,
    fonts: &UiFonts,
    m: Metrics,
    label: &str,
    field: Field,
    secret: bool,
) {
    let e = text_field(
        commands,
        fonts,
        m,
        label,
        &FieldLook {
            buffer: state.lobby.buffer(field),
            focused: state.lobby.focus() == field,
            mask: secret.then_some(Masked {
                field: Some(field),
                shown: state.lobby.showing(field),
            }),
            press: Press::Shared(SharedPress::Focus(field)),
            lead: None,
            hint: None,
            tail: None,
        },
    );
    // The drawer's two boxes are the room's last stops.
    let id = match field {
        Field::RoomCounter => "counter",
        Field::TeamName => "team-name",
        _ => "board",
    };
    super::orders::field(commands, e, &super::orders::ROOM, id);
    commands.entity(parent).add_child(e);
}

/// A control of a waiting room: its rules, its chairs and the board a
/// chair starts with.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum RoomPress {
    Places(places::Action),
    Inspect(u8),
    TeamTarget(u8),
    SaveTeamName,
    ResetTeamName,
    Options,
    CloseDetail,
    Preset(presets::Action),
    /// The assistant's proposal for the whole room.
    Assist(assist::Press),
    Balance(u8),
    /// The decks of an AI's chair, and the picker that chooses them.
    AiDecks(aidecks::Press),
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    Mcp(mcp::Press),
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    McpOffer(u8, client_core::lobby::McpOfferAction),
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    Api(api::Press),
    /// A control of the chair sheet (a language model's adapter, model,
    /// effort and deck, its key box, Seat): the room's index.
    Chair(usize, crate::tableseats::ChairPress),
    /// Edit the local room draft.
    RoomAdjust(baylee_client_core::lobby::room::Adjustment),
    /// Apply the host draft; true explicitly removes the password.
    SaveRoom(bool),
    /// Apply a chosen deck directly to this seat.
    RoomDeck(usize, u32, usize),
    #[cfg(not(target_arch = "wasm32"))]
    PreviewSeat(u32),
    /// Open the host's choice of formats and ban lists.
    OpenLists,
    /// Put it away.
    CloseLists,
    /// A press on it.
    Rules(table_rules::RulesTap),
    /// Send what it says of this room.
    ApplyRules,
    /// Hold the room at this place, which this player hosts, to the list at
    /// that one, or to none.
    ChooseList(usize, Option<usize>),
    /// Read the list of the table at this place, for the admitted format at
    /// that one.
    ReadList(usize, Option<usize>),
    /// Put the table's list away.
    CloseList,
    /// Toggle the deck choices for a seat.
    RoomDeckPicker(u32),
    /// Keep what a chair's deck is warned about in view, or put it away.
    DeckReasons(u32),
    /// Expand or collapse a seat's optional starting-position editor.
    RoomSetup(u8),
    Position(u8),
    RoomCardAdd(u8, usize, bool),
    RoomCardRemove(u8, usize),
    RoomCardEdit(u8, usize),
    RoomCardPrint(u8, usize),
    RoomCounterAdd(u8, usize),
    RoomCounterStep(u8, usize, usize, i16),
    /// Give up a chair. The room outlives it.
    LeaveTable(usize),
    /// Say whether this player is ready at a listed table.
    Ready(usize, bool),
    /// Start a room this account hosts.
    StartRoom(usize),
    /// Hand the room to the player in a chair.
    HandOver(usize, u32),
    /// Ask whether the player in a chair is to leave the table.
    RemovePlayer(usize, u32),
    /// Make a chair a person's or the AI's.
    SeatKind(usize, u32, SeatKind),
    /// Move a chair onto a side. `0` puts it back on its own.
    SeatTeam(usize, u32, u8),
    /// `‹ Play`: step away from the room, keeping the seat (M-7).
    StepAway,
    /// Copy "table · gateway · password set" for a friend (§4).
    CopyInvite(usize),
    /// The Create-table sheet over the room, with Apply.
    EditRules,
    /// Teams on (sides 1 and 2 by turns) or off again.
    SetTeams,
    /// An open chair to the house, at a difficulty, in one request.
    SeatAiOpen(usize, u32, &'static str),
    /// The chair sheet: a language model for this chair (desktop builds).
    OpenChair(usize, u32),
    /// Open an existing local adapter draft. Does not launch anything.
    OpenAdapter(usize, u32, usize),
    /// Close the chair sheet.
    CloseChair,
    /// The chair sheet listing the gateway's hosted models for a chair.
    HostedOpen(usize, u32),
    HostedRefresh,
    /// Order the hosted model at this row of the sheet's offer.
    HostedOrder(usize, u32, usize),
    /// Take a hosted chair back before the game.
    HostedCancel(usize, u32),
    /// An unavailable row: nothing to order.
    HostedNothing,
    /// A seat's own starting life: the same drawer as its starting position.
    LifeOverride(u8),
    /// Toggle the card-query syntax help under the room's starting-board search.
    ToggleBoardSyntax,
    /// Insert a card-query syntax example into `Field::RoomBoard(seat)`.
    InsertBoardSyntax(u8, usize),
}

/// Leaves the listed table at `index`: the host's Leave hands the table on
/// or closes it, so it is asked first.
fn leave_table(state: &mut LobbyState, mailbox: &Mailbox, index: usize) {
    let game = state.lobby.games().get(index);
    if let Some(game) = game.filter(|g| g.yours) {
        state.confirmation = Some(super::confirm::Destructive::LeaveHosting(game.id.clone()));
    } else if let Some(game) = game.map(|g| g.id.clone()) {
        let request = state.lobby.leave_table(&game);
        dispatch(state, mailbox, request);
    }
}

impl RoomPress {
    /// What a click on this control does.
    pub(super) fn handle(self, cx: Cx<'_, '_, '_, '_, '_>) {
        if crate::buildui::reader::room_slot(cx.state).is_some() {
            return;
        }
        // A separate click resolves the reviewed proposal against the
        // current room before it can enter the normal control handler.
        let action = if self == Self::Preset(presets::Action::Confirm) {
            let Some(action) = presets::confirm(cx.state) else {
                return;
            };
            action
        } else {
            self
        };
        let Cx {
            state,
            mailbox,
            scrolled,
            ..
        } = cx;
        action.act(state, mailbox, scrolled);
    }

    /// What the control does, for a press and for a step the host accepted
    /// from the assistant ([`assist`]).
    #[allow(clippy::too_many_lines)] // one flat match, read top to bottom
    fn act(self, state: &mut ResMut<LobbyState>, mailbox: &Mailbox, scrolled: &mut Scrolled) {
        match self {
            RoomPress::Places(action) => places::handle(action, state, mailbox, scrolled),
            RoomPress::Inspect(at) => {
                let Some(ticket) = state.lobby.awaiting() else {
                    return;
                };
                state.room_detail = state
                    .lobby
                    .games()
                    .iter()
                    .find(|g| g.id == ticket.game_id)
                    .and_then(|g| Some((g.id.clone(), g.seats.get(usize::from(at))?.clone())));
                state.room_target = None;
                scrolled.set(List::ChairSheet, 0.);
            }
            RoomPress::TeamTarget(team) => {
                teams::open(state, team, scrolled);
            }
            RoomPress::SaveTeamName => teams::save(state, mailbox, false),
            RoomPress::ResetTeamName => teams::save(state, mailbox, true),
            RoomPress::CloseDetail => panes::close(state),
            RoomPress::Options => {
                state.room_options = !state.room_options;
                scrolled.set(List::Table, 0.);
            }
            RoomPress::Preset(action) => presets::handle(action, state, mailbox, scrolled),
            RoomPress::Assist(press) => assist::handle(press, state, scrolled),
            RoomPress::Balance(count) => teams::arrange(state, mailbox, count),
            RoomPress::AiDecks(press) => aidecks::handle(press, state, mailbox, scrolled),
            #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
            RoomPress::Mcp(press) => mcp::handle(press, state, mailbox, scrolled),
            #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
            RoomPress::McpOffer(seat, command) => {
                let request = state.lobby.mcp_offer(seat, command);
                dispatch(state, mailbox, request);
            }
            #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
            RoomPress::Api(press) => api::handle(press, state, scrolled),
            RoomPress::RoomCardAdd(seat, slot, printing) => {
                let count = state
                    .lobby
                    .room_draft()
                    .and_then(|d| d.setup.seats.get(usize::from(seat)))
                    .map_or(0, |s| s.permanents.len());
                state.lobby.room_add_card(seat, slot);
                if printing {
                    let request = state.lobby.room_pick_print(seat, count);
                    dispatch(state, mailbox, request);
                }
            }
            RoomPress::RoomCardRemove(seat, at) => {
                state.room_card_edit = None;
                state.lobby.room_remove_card(seat, at);
            }
            RoomPress::RoomCardEdit(seat, at) => {
                state.room_card_edit = if state.room_card_edit == Some((seat, at)) {
                    None
                } else {
                    Some((seat, at))
                };
            }
            RoomPress::RoomCardPrint(seat, at) => {
                let request = state.lobby.room_pick_print(seat, at);
                dispatch(state, mailbox, request);
            }
            RoomPress::RoomCounterAdd(seat, at) => state.lobby.room_add_counter(seat, at),
            RoomPress::RoomCounterStep(seat, at, counter, delta) => {
                state.lobby.room_counter_step(seat, at, counter, delta);
            }
            RoomPress::DeckReasons(seat) => reasons::press(&mut state.room_reasons, seat),
            RoomPress::RoomDeckPicker(seat) => {
                if state.room_deck_seat == Some(seat) {
                    aidecks::close(state);
                } else {
                    open_deck_picker(state, mailbox, scrolled, seat);
                    aidecks::open(state, seat, None);
                }
            }
            RoomPress::RoomSetup(seat) | RoomPress::Position(seat) => {
                scrolled.set(List::ChairSheet, 0.);
                presets::close(state);
                if state.room_deck_seat.is_some() {
                    super::deck_picker::finish(state);
                }
                state.room_deck_seat = None;
                let request = state.lobby.pool_for_the_table();
                dispatch(state, mailbox, request);
                state.room_setup_seat = (state.room_setup_seat != Some(seat)).then_some(seat);
                state.room_card_edit = None;
                state.room_board_syntax = false;
                // Collapsing or switching editors must not leave a hidden
                // card search (or counter field) receiving keyboard input.
                if matches!(
                    state.lobby.focus(),
                    Field::RoomBoard(_) | Field::RoomCounter
                ) {
                    // No name box stands in the room (WP2): the caret goes
                    // where nothing is typed into.
                    state.lobby.focus_on(Field::Search);
                }
            }
            RoomPress::RoomAdjust(change) => state.lobby.adjust_room(change),
            RoomPress::SaveRoom(remove_password) => {
                let request = state.lobby.save_room(remove_password);
                dispatch(state, mailbox, request);
            }
            #[cfg(not(target_arch = "wasm32"))]
            RoomPress::PreviewSeat(seat) => {
                if state.room_deck_seat == Some(seat)
                    && state.lobby.awaiting().is_some_and(|h| h.seat == seat)
                {
                    super::ranked::native::request_room_rating(state);
                }
            }
            RoomPress::RoomDeck(index, seat, deck) => {
                let unmanned = state
                    .lobby
                    .games()
                    .get(index)
                    .and_then(|game| game.seats.iter().find(|chair| chair.seat == seat))
                    .is_some_and(aidecks::unmanned);
                if unmanned {
                    if let Some(id) = state.lobby.decks().get(deck).map(|deck| deck.id.clone()) {
                        aidecks::choose(state, mailbox, seat, &[id]);
                    }
                    return;
                }
                aidecks::close(state);
                let request = deck_request(state, index, seat, deck);
                dispatch(state, mailbox, request);
            }
            RoomPress::LeaveTable(index) => leave_table(state, mailbox, index),
            RoomPress::Ready(index, ready) => {
                let game = state.lobby.games().get(index).map(|g| g.id.clone());
                if let Some(game) = game {
                    let request = state.lobby.set_ready(&game, ready);
                    dispatch(state, mailbox, request);
                }
            }
            RoomPress::StartRoom(index) => {
                if state.team_batch.is_some()
                    || state
                        .lobby
                        .games()
                        .get(index)
                        .and_then(teams::conflict)
                        .is_some()
                {
                    return;
                }
                #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
                if state
                    .lobby
                    .games()
                    .get(index)
                    .is_some_and(|game| state.online_mcp.waiting(&game.id))
                {
                    return;
                }
                let game = state.lobby.games().get(index).map(|g| g.id.clone());
                if let Some(game) = game {
                    let request = state.lobby.start_room(&game);
                    dispatch(state, mailbox, request);
                }
            }
            RoomPress::HandOver(index, seat) => {
                let game = state.lobby.games().get(index).map(|g| g.id.clone());
                if let Some(game) = game {
                    let request = state.lobby.hand_over(&game, seat);
                    dispatch(state, mailbox, request);
                }
            }
            RoomPress::RemovePlayer(index, seat) => {
                let game = state.lobby.games().get(index);
                let asked = game.and_then(|game| {
                    let chair = game.seats.iter().find(|chair| chair.seat == seat)?;
                    let player = chair.player.clone().filter(|_| chair.removable)?;
                    Some(super::confirm::Destructive::RemovePlayer {
                        game: game.id.clone(),
                        seat,
                        player,
                    })
                });
                if asked.is_some() {
                    state.confirmation = asked;
                }
            }
            RoomPress::Chair(index, press) => chair::press(state, mailbox, index, press),
            RoomPress::SeatKind(index, seat, kind) => {
                let game = state.lobby.games().get(index).map(|g| g.id.clone());
                if let Some(game) = game {
                    // Open or the house's: no language model of ours here.
                    state.llm.unplan(seat);
                    let request = state.lobby.set_seat(&game, seat, Some(kind), None);
                    dispatch(state, mailbox, request);
                }
            }
            RoomPress::SeatTeam(index, seat, team) => {
                if state.team_batch.is_some()
                    || state.lobby.busy()
                    || state
                        .room_target
                        .as_ref()
                        .is_some_and(|editor| editor.team != team || !editor.current(state))
                {
                    return;
                }
                let Some(game) = host_game(state) else { return };
                if state
                    .lobby
                    .games()
                    .get(index)
                    .is_none_or(|g| g.id != game.id)
                    || !game
                        .seats
                        .iter()
                        .any(|s| s.seat == seat && s.team.unwrap_or(0) != team)
                    || (usize::from(team) > game.seats.len()
                        && !(team <= 8 && game.seats.iter().any(|s| s.team == Some(team))))
                {
                    return;
                }
                let game = game.id.clone();
                state.room_target = None;
                state.room_detail = None;
                state.lobby.park_caret();
                let request = state.lobby.seat_team(&game, seat, team);
                dispatch(state, mailbox, request);
            }
            RoomPress::StepAway => {
                state.room_away = true;
                state.hub = Hub::Play;
            }
            RoomPress::ToggleBoardSyntax => {
                state.room_board_syntax = !state.room_board_syntax;
            }
            RoomPress::InsertBoardSyntax(seat, i) => {
                if let Some((example, _)) = crate::buildui::pool::SYNTAX.get(i) {
                    let current = state.lobby.field(Field::RoomBoard(seat)).trim().to_string();
                    let next = if current.is_empty() {
                        (*example).to_string()
                    } else {
                        format!("{current} {example}")
                    };
                    state.lobby.set_field(Field::RoomBoard(seat), &next);
                    state.lobby.focus_on(Field::RoomBoard(seat));
                }
                state.room_board_syntax = false;
            }
            RoomPress::CopyInvite(index) => {
                if let Some(game) = state.lobby.games().get(index) {
                    let lang = state.lobby.lang();
                    let gateway = state
                        .gateway_name()
                        .unwrap_or_else(|| state.gateway.clone());
                    let mut text = format!(
                        "{} · {gateway}",
                        client_core::lobby::strips::table_name(game)
                    );
                    if game.locked {
                        text.push_str(" · ");
                        text.push_str(Phrase::RoomPasswordSet.text(lang));
                    }
                    state.clipboard_out = Some(text);
                    state.invite_copied = true;
                }
            }
            RoomPress::EditRules => {
                if let Some(draft) = state.lobby.room_as_draft() {
                    super::play::open_sheet(
                        state,
                        scrolled,
                        draft,
                        true,
                        crate::shellkit::focus::Stop::new(orders::ROOM.name, "edit-rules"),
                    );
                }
            }
            RoomPress::SetTeams => {
                state.room_options = false;
                presets::close(state);
                state.place_picker = None;
                state.room_setup_seat = None;
                state.room_card_edit = None;
                state.room_deck_seat = None;
                state.lobby.park_caret();
                state.teams_edit = !state.teams_edit;
                scrolled.set(List::Table, 0.);
            }
            RoomPress::SeatAiOpen(index, seat, profile) => {
                let game = state.lobby.games().get(index).map(|g| g.id.clone());
                if let Some(game) = game {
                    state.llm.unplan(seat);
                    let request = state.lobby.set_seat(
                        &game,
                        seat,
                        Some(SeatKind::Ai),
                        Some(profile.to_string()),
                    );
                    dispatch(state, mailbox, request);
                }
            }
            RoomPress::OpenChair(_, seat) | RoomPress::OpenAdapter(_, seat, _) => {
                state.chair_sheet = Some(seat);
                state.hosted_sheet = false;
                scrolled.set(List::ChairSheet, 0.0);
                // Which hosted models this account may seat, afresh: the
                // entry shows once the list holds one.
                let request = state.lobby.list_hosted();
                dispatch(state, mailbox, request);
                // The sheet opens on a draft: what the chair plays, else
                // the file's first choice. Nothing is planned and no bridge
                // starts until Seat.
                state.llm.open_draft(seat);
                if let Self::OpenAdapter(_, _, at) = self {
                    state
                        .llm
                        .draft_press(crate::tableseats::ChairPress::Adapter(at));
                }
            }
            RoomPress::OpenLists => {
                scrolled.set(List::Check, 0.);
                table_rules::open(state, mailbox);
            }
            RoomPress::CloseLists => table_rules::close(state),
            RoomPress::Rules(tap) => table_rules::press(state, tap),
            RoomPress::ApplyRules => table_rules::apply(state, mailbox),
            RoomPress::ChooseList(index, at) => {
                let ours = state.lobby.games().get(index).is_some_and(|g| g.yours);
                let draft = state.lobby.room_as_draft().filter(|_| ours);
                let request = draft.and_then(|mut draft| {
                    let list = at.and_then(|at| state.lobby.builder().lists().get(at));
                    draft.hold_to(list);
                    state.lobby.apply_rules(&draft)
                });
                dispatch(state, mailbox, request);
            }
            RoomPress::ReadList(index, at) => {
                let request = state.lobby.games().get(index).map(|game| {
                    let rules = game.rules.all();
                    let one = at.and_then(|at| rules.formats.get(at));
                    LobbyRequest::LoadRoomList {
                        game_id: game.id.clone(),
                        format: one.map(|one| one.format.clone()),
                    }
                });
                dispatch(state, mailbox, request);
            }
            RoomPress::CloseList => state.lobby.close_room_list(),
            RoomPress::CloseChair => state.close_chair(),
            RoomPress::HostedOpen(_, seat) => {
                state.close_chair();
                state.chair_sheet = Some(seat);
                state.hosted_sheet = true;
                let request = state.lobby.list_hosted();
                dispatch(state, mailbox, request);
            }
            RoomPress::HostedRefresh => {
                if state.hosted_sheet {
                    let request = state.lobby.list_hosted();
                    dispatch(state, mailbox, request);
                }
            }
            RoomPress::HostedOrder(index, seat, row) => {
                let game = state.lobby.games().get(index).map(|g| g.id.clone());
                let offer = state.lobby.hosted_offer(super::parts::local_offset());
                let profile = offer.get(row).filter(|r| r.available).map(|r| r.id.clone());
                if let (Some(game), Some(profile)) = (game, profile) {
                    // Not ours to run: no bridge of this client's here.
                    let request = state.lobby.order_hosted(&game, seat, &profile);
                    if request.is_some() {
                        state.llm.unplan(seat);
                        state.chair_sheet = None;
                        state.hosted_sheet = false;
                    }
                    dispatch(state, mailbox, request);
                }
            }
            RoomPress::HostedCancel(index, seat) => {
                let game = state.lobby.games().get(index).map(|g| g.id.clone());
                if let Some(game) = game {
                    let request = state.lobby.cancel_hosted(&game, seat);
                    dispatch(state, mailbox, request);
                }
            }
            RoomPress::HostedNothing => {}
            RoomPress::LifeOverride(seat) => {
                if state.room_setup_seat != Some(seat) {
                    state.room_setup_seat = Some(seat);
                    state.room_card_edit = None;
                }
            }
        }
    }
}
