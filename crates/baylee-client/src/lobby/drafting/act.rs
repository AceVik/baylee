//! What every control of the draft does.
use super::desk::{Ask, Desk, InFlight, Reply, SetCode, Slot, Spot, Tab, What};
use super::{build, http};
use crate::lobby::{Field, List, LobbyState, Mailbox, press::Cx};
use baylee_cards::draft::DraftRequest;
use baylee_client_core::lobby::draft::{pick, pool::Order};
use baylee_client_core::social::{Door, Key};
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Action {
    Open,
    Close,
    Refresh,
    /// The door's parts and what is chosen in them.
    Tab(Tab),
    Decade(Option<u16>),
    ClearSearch,
    Set(SetCode),
    Product(Option<baylee_cards::draft::ProductKind>),
    Mix(SetCode),
    RandomSets,
    AllSets,
    Deck(usize),
    Paste,
    Seats(usize),
    CloseSheet,
    Create,
    Join(usize, u64),
    /// Join the locked pod with the password that was typed, or do not.
    Unlock,
    CloseQuestion,
    Start,
    /// A click or a tap on a card of the pack: choose it, and take it when
    /// it was chosen already and the press means so.
    Choose(Slot),
    /// Enter on a card: choose it, then take it.
    Take(Slot),
    /// Space on a card: show it large, or put it down again.
    Look(Slot),
    /// A tap, a click or Enter on a card of a list: show it large, or put it
    /// down again.
    Read(Spot),
    /// The button: take the chosen card.
    Confirm,
    Order(Order),
    Pool(bool),
    /// What the house picked was read.
    Dismiss,
    Ask(Ask),
    /// Ask the gateway at once instead of at the next turn.
    Retry,
    /// Back to the deck being built.
    Build,
    SuggestLands,
    Play(usize),
    Save,
}

pub(super) fn send(
    state: &mut LobbyState,
    request: Option<DraftRequest>,
    cube: Option<String>,
    what: What,
) {
    let reply = Reply::default();
    state.draft.request = Some(InFlight {
        reply: Arc::clone(&reply),
        what,
        age: 0.,
    });
    http::send(state, request, cube, reply);
}

pub(super) fn enter(state: &mut LobbyState, mailbox: &Mailbox, id: &str) {
    if let Some(request) = state.lobby.draft_seat(id) {
        crate::lobby::http::dispatch(state, mailbox, Some(request));
    }
}

/// A friend's invite was accepted: the page opens, and the chair is asked for
/// as soon as nothing else is on its way.
pub(in crate::lobby) fn join_invited(state: &mut LobbyState, id: String, door: Door) {
    if !Desk::reachable(state) {
        return;
    }
    if !state.draft.visible(state) {
        state.draft = std::mem::take(&mut state.draft).reopened(state);
    }
    state.draft.error.clear();
    state.draft.vanished = None;
    if let Door::Ask(name) = door {
        state.draft.door.asks = Some((id, name));
        state.lobby.set_field(Field::RoomPassword, "");
        state.lobby.focus_on(Field::RoomPassword);
        return;
    }
    state.draft.invited = Some((id, door));
}

/// Enter in the password box: the pod it unlocks, or the new one it locks.
pub(in crate::lobby) fn password_entered(state: &mut LobbyState, mailbox: &Mailbox) {
    let action = if state.draft.door.asks.is_some() {
        Action::Unlock
    } else {
        Action::Create
    };
    state.draft.error.clear();
    state.draft.door.refused = None;
    action.ask_the_gateway(state, mailbox);
}

/// Takes the question for a password back, and what was typed.
pub(super) fn close_question(state: &mut LobbyState) {
    state.draft.door.asks = None;
    forget_password(state);
}

/// A typed password is not kept longer than it is needed.
pub(super) fn forget_password(state: &mut LobbyState) {
    if !state.lobby.field(Field::RoomPassword).is_empty() {
        state.lobby.set_field(Field::RoomPassword, "");
    }
    if state.lobby.focus() == Field::RoomPassword {
        state.lobby.park_caret();
    }
}

/// Closes the draft's page for the lobby behind it. The draft goes on, and
/// the lobby shows the way back.
pub(in crate::lobby) fn put_away(state: &mut LobbyState) {
    if state.draft.visible(state) {
        state.draft = std::mem::take(&mut state.draft).closed(state);
        forget_password(state);
    }
}

/// A second press on a card this soon after the first is a double click.
const DOUBLE_CLICK: f32 = 0.45;

impl Action {
    pub(in crate::lobby) fn handle(self, cx: Cx<'_, '_, '_, '_, '_>) {
        let state = &mut **cx.state;
        if self == Self::Open {
            if Desk::reachable(state) {
                state.draft = std::mem::take(&mut state.draft).reopened(state);
                forget_password(state);
                // A match that waits, or the draft at the place it stands.
                state.hub = crate::lobby::Hub::Play;
                cx.scrolled.set(List::Draft, 0.);
                // Back to the deck, where one is being built.
                build::open(state);
                if !state.draft.sending() {
                    send(state, None, None, What::Read);
                }
            }
            return;
        }
        if !state.draft.visible(state) {
            return;
        }
        if self == Self::Close {
            put_away(state);
            return;
        }
        let desk = &mut state.draft;
        if let Self::Choose(_) = self
            && desk.held
        {
            // Letting go of a card that was only looked at.
            desk.held = false;
            return;
        }
        desk.error.clear();
        desk.unreached = false;
        desk.vanished = None;
        desk.door.refused = None;
        if !matches!(self, Self::Look(_)) {
            desk.look = false;
        }
        let reading = desk.reading.take();
        match self {
            Self::Open | Self::Close => {}
            Self::Tab(_)
            | Self::Decade(_)
            | Self::ClearSearch
            | Self::Set(_)
            | Self::Product(_)
            | Self::Mix(_)
            | Self::RandomSets
            | Self::AllSets
            | Self::Deck(_)
            | Self::Paste
            | Self::Seats(_)
            | Self::CloseSheet => self.at_the_door(state, cx.scrolled),
            Self::Choose(slot) | Self::Take(slot) | Self::Look(slot) => {
                self.on_a_card(state, slot);
            }
            Self::Read(spot) => desk.reading = (reading != Some(spot)).then_some(spot),
            Self::Confirm => take(state),
            Self::Order(order) => desk.order = order,
            Self::Pool(open) => desk.pool_open = open,
            Self::Dismiss => desk.journey.dismiss(),
            Self::Ask(Ask::Suggest) if !desk.edit.changed() => build::suggest(state),
            Self::Ask(ask) => {
                state.confirmation = Some(crate::lobby::confirm::Destructive::Draft(ask));
            }
            Self::Build => build::open(state),
            Self::SuggestLands => build::lands(state),
            Self::Save => build::save(state, cx.mailbox),
            Self::CloseQuestion => close_question(state),
            Self::Retry | Self::Refresh => {
                if desk.shelf_side.failed {
                    desk.shelf_side = super::desk::Side::default();
                }
                if desk.request.is_none() {
                    send(state, None, None, What::Read);
                }
            }
            Self::Create | Self::Join(..) | Self::Unlock | Self::Start | Self::Play(_) => {
                self.ask_the_gateway(state, cx.mailbox);
            }
        }
    }

    fn at_the_door(self, state: &mut LobbyState, scrolled: &mut crate::lobby::Scrolled) {
        // One column shows a set's pod in a sheet; two have it beside the
        // list.
        let door = &mut state.draft.door;
        match self {
            Self::Tab(tab) => {
                *door = super::desk::Door {
                    tab,
                    seats: door.seats,
                    decade: door.decade,
                    ..Default::default()
                };
                scrolled.set(List::Draft, 0.);
            }
            Self::Decade(decade) => {
                door.decade = decade;
                door.more = 0;
                state.menu = None;
                scrolled.set(List::Draft, 0.);
            }
            Self::ClearSearch => {
                door.decade = None;
                state.lobby.set_field(Field::DraftSearch, "");
                scrolled.set(List::Draft, 0.);
            }
            Self::Set(code) => {
                door.chosen = Some(code);
                door.sheet = true;
            }
            Self::Product(kind) => {
                door.product = kind;
                door.chaos.clear();
            }
            Self::RandomSets => door.chaos.clear(),
            Self::Mix(code) => {
                if door.chaos.contains(&code) {
                    door.chaos.retain(|chosen| *chosen != code);
                } else if door.chaos.len() < 3 {
                    door.chaos.push(code);
                }
                if door.chaos.len() < 3 {
                    door.sheet = false;
                }
            }
            Self::AllSets => {
                door.chosen = None;
                door.sheet = true;
            }
            Self::Deck(at) => {
                let id = state.lobby.decks().get(at).map(|deck| deck.id.clone());
                let door = &mut state.draft.door;
                door.deck = id;
                door.cube.clear();
            }
            Self::Paste => state.draft.paste = true,
            Self::Seats(n) => door.seats = Some(n),
            _ => door.sheet = false,
        }
    }

    fn on_a_card(self, state: &mut LobbyState, slot: Slot) {
        let desk = &mut state.draft;
        let stands = desk.picking().is_some_and(|view| {
            (view.round, view.pick) == (slot.round, slot.pick) && slot.index < view.pack.len()
        });
        // While a pick is on its way its card stays the chosen one. The page
        // says so: the button, and the other cards in the shade.
        if !stands || (desk.sending() && !matches!(self, Self::Look(_))) {
            return;
        }
        let chosen = desk.card == Some(slot.index);
        match self {
            Self::Look(_) if desk.sending() && !chosen => {}
            Self::Look(_) => {
                desk.look = !(chosen && desk.look);
                desk.card = Some(slot.index);
            }
            Self::Choose(_) if chosen && !desk.touch && desk.since > DOUBLE_CLICK => {
                desk.since = 0.;
            }
            _ if chosen => take(state),
            _ => {
                desk.card = Some(slot.index);
                desk.since = 0.;
                desk.moved = false;
            }
        }
    }

    fn ask_the_gateway(self, state: &mut LobbyState, mailbox: &Mailbox) {
        // A read may be replaced by a press. A mutation must finish first.
        if state.draft.sending() {
            return;
        }
        let password = state.lobby.field(Field::RoomPassword).to_owned();
        let desk = &mut state.draft;
        let mut what = What::Act;
        let mut cube = None;
        let request = match self {
            Self::Create => {
                let Some((source, name, id)) = state.draft.product(state) else {
                    return;
                };
                cube = id;
                state.draft.key_asked = Key::of(&password);
                DraftRequest::Create {
                    name,
                    seats: state.draft.seats(),
                    source,
                    // A gateway from before passwords refuses the word.
                    password: if state.draft.data.doors {
                        password
                    } else {
                        String::new()
                    },
                }
            }
            Self::Join(index, version) => {
                let Some(room) = desk
                    .data
                    .rooms
                    .get(index)
                    .filter(|_| version == desk.version)
                else {
                    return;
                };
                if room.locked {
                    desk.door.asks = Some((room.id.clone(), room.name.clone()));
                    state.lobby.set_field(Field::RoomPassword, "");
                    state.lobby.focus_on(Field::RoomPassword);
                    return;
                }
                what = What::Join(room.id.clone());
                DraftRequest::Join {
                    id: room.id.clone(),
                    password: None,
                    invite: None,
                }
            }
            Self::Unlock => {
                let Some((id, _)) = desk.door.asks.clone() else {
                    return;
                };
                if password.is_empty() {
                    return;
                }
                what = What::Join(id.clone());
                desk.key_asked = Key::of(&password);
                DraftRequest::Join {
                    id,
                    password: Some(password),
                    invite: None,
                }
            }
            _ => {
                let Some(table) = desk.data.current.as_ref() else {
                    return;
                };
                let id = table.room.id.clone();
                match self {
                    Self::Start => DraftRequest::Start { id },
                    Self::Play(round) if round == table.round => {
                        if let Some(game) = table.game_id.clone() {
                            enter(state, mailbox, &game);
                            return;
                        }
                        DraftRequest::Play { id, round }
                    }
                    _ => return,
                }
            }
        };
        send(state, Some(request), cube, what);
    }
}

/// Carries out what the player confirmed.
pub(in crate::lobby) fn answer(state: &mut LobbyState, ask: Ask) {
    if state.draft.sending() {
        return;
    }
    // What the last one was refused for is no word about this one.
    state.draft.error.clear();
    let request = match ask {
        Ask::Suggest => {
            build::suggest(state);
            return;
        }
        Ask::Ready => state.draft.edit.submit(),
        Ask::Leave => state
            .draft
            .data
            .current
            .as_ref()
            .map(|table| DraftRequest::Leave {
                id: table.room.id.clone(),
            }),
    };
    if let Some(request) = request {
        let what = if ask == Ask::Leave {
            What::Leave
        } else {
            What::Deck
        };
        send(state, Some(request), None, what);
    }
}

/// Takes the chosen card from the pack that is shown. One pick is sent at a
/// time, and never again by itself: a pack that moved on has other cards in
/// it.
fn take(state: &mut LobbyState) {
    let desk = &mut state.draft;
    if desk.line_down() || desk.sending() {
        return;
    }
    let (Some(index), Some(table)) = (desk.card, desk.data.current.as_ref()) else {
        return;
    };
    let Some(view) = table.view.as_ref() else {
        return;
    };
    let (Some(&card), Some(request)) = (view.pack.get(index), pick(table, index)) else {
        return;
    };
    desk.journey.sent(view, card);
    desk.pool_open = false;
    send(state, Some(request), None, What::Pick);
}

/// The keys that belong to the page and to no control on it: Esc takes back
/// the last step and P opens the pool. Answers whether the key was used.
pub(in crate::lobby) fn escape(
    codes: &bevy::input::ButtonInput<bevy::input::keyboard::KeyCode>,
    state: &mut bevy::prelude::ResMut<LobbyState>,
) -> bool {
    use bevy::input::keyboard::KeyCode;
    if state.confirmation.is_some() || state.settings_open() {
        return false;
    }
    if codes.just_pressed(KeyCode::KeyP) && state.draft.single && state.draft.picking().is_some() {
        let desk = &mut state.draft;
        desk.pool_open = !desk.pool_open;
        return true;
    }
    if !codes.just_pressed(KeyCode::Escape) {
        return false;
    }
    if state.draft.door.asks.is_some() {
        close_question(state);
        return true;
    }
    if state.lobby.typing_here() && state.lobby.focus() == Field::RoomPassword {
        state.lobby.park_caret();
        return true;
    }
    let typing = state.lobby.typing_here() && state.draft.searches(state);
    if typing {
        // The field takes its own Esc.
        return false;
    }
    let desk = &mut state.draft;
    if desk.sheet_up() {
        desk.door.sheet = false;
    } else if desk.pool_up() {
        desk.pool_open = false;
    } else if desk.reading.is_some() {
        desk.reading = None;
    } else if desk.look {
        desk.look = false;
    } else if desk.card.is_some() {
        desk.card = None;
    } else {
        state.draft = std::mem::take(&mut state.draft).closed(state);
        forget_password(state);
    }
    true
}
