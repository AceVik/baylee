//! LAN parties in the lobby (`docs/play/lan-party.md`): people on one network
//! play together without an account and without the internet.
//!
//! There is one sheet ([`draw`]). It opens a party, asks at an address, and
//! shows whoever hosts what guests type. The room is the one every table has,
//! which [`party`] answers. All of it is there while the client plays
//! offline, and a party ends with that.

mod at_table;
mod draw;
pub(crate) mod party;
mod words;

#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;
use crate::shellkit::focus::{FocusSystems, ShellField, TabOrder};
use baylee_client_core::settings_map;
use baylee_party_client::host::Order;
use baylee_party_client::room::{Ask, Sitter};
use baylee_party_client::{Code, Hosted, Hosting, Lan, Page, Permission, Permitted, Press as Said};
use bevy::input_focus::InputFocus;

/// The sheet's stops.
pub(crate) const ORDER: TabOrder = TabOrder {
    name: "lan-party",
    stops: &[
        "close", "name", "party", "seats", "open", "address", "look", "code", "come-in", "again",
        "allow", "same", "networks", "door", "sit", "house", "people", "leave",
    ],
    modal: true,
};

/// The most characters each field takes.
const NAME: usize = 24;
const PARTY: usize = 48;
/// An IPv4 address with a port.
const ADDRESS: usize = 21;
/// Six digits and a space.
const CODE: usize = 7;

/// The table sizes the sheet offers; the room can change it later.
const SEATS: [u8; 7] = [2, 3, 4, 5, 6, 7, 8];

/// What is typed on the sheet.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Entry {
    /// What this player is called.
    Name,
    /// What the party is called.
    Party,
    /// Where a party is.
    Address,
    /// The six digits its host reads out.
    Code,
}

impl Entry {
    const fn most(self) -> usize {
        match self {
            Self::Name => NAME,
            Self::Party => PARTY,
            Self::Address => ADDRESS,
            Self::Code => CODE,
        }
    }
}

/// A press on the sheet, and the ways to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Act {
    /// Opens the sheet.
    Show,
    /// Puts it away; a party goes on.
    Close,
    /// A press on the sheet itself.
    Nothing,
    /// A press into a field, which the kit gives the caret.
    Type(Entry),
    /// How many chairs a new party's table has.
    Seats(u8),
    /// Opens a party.
    Open,
    /// Asks who is at the address.
    Look,
    /// Comes in with the code.
    ComeIn,
    /// Once more.
    Again,
    /// Lets Windows ask whether guests may come in.
    Allow,
    /// Leaves the party, which ends one's own, or gives up coming in.
    Leave,
    /// Takes a free chair at the table with this number.
    Sit(u8),
    /// Lets nobody else in, or lets people in again.
    Lock(bool),
    /// Makes another code.
    NewCode,
    /// Holds the party on this network, counted as the door lists them.
    Network(u8),
    /// The house plays this chair of the table with this number to the end
    /// of its game.
    LetHousePlay(u8, u8),
    /// Sends somebody away.
    Remove(u32),
    /// Whether a newcomer is somebody from before.
    Same(bool),
}

/// The sheet.
#[derive(Default)]
pub(crate) struct Desk {
    pub(super) open: bool,
    /// Whether it stands over a running game now ([`at_table`]).
    pub(crate) over_table: bool,
    /// What each field holds, kept while the sheet is drawn anew.
    typed: [String; 4],
    /// How many chairs a new party's table has.
    seats: Option<u8>,
    /// What is missing before anything can be asked.
    missing: Option<Phrase>,
    /// Whether others may join here, while the settings show it ([`guests`]).
    guests: Option<Permission>,
}

impl Desk {
    fn typed(&self, entry: Entry) -> &str {
        self.typed[entry as usize].trim()
    }

    fn seats(&self) -> u8 {
        self.seats.unwrap_or(2)
    }

    /// Whether others may join a party here, for the settings.
    pub(crate) fn guests(&self) -> Option<Permitted> {
        self.guests.as_ref().map(Permission::state)
    }

    /// Lets it stand like this, for a test of the settings.
    #[cfg(test)]
    pub(crate) fn stands(&mut self, guests: Permission) {
        self.guests = Some(guests);
    }

    /// Takes that away. The system asks once.
    pub(crate) fn let_nobody_join(&mut self) {
        if let Some(guests) = &mut self.guests {
            guests.forget();
        }
    }
}

/// Whether this player can have a party now: it is a thing of offline play.
pub(crate) fn offered(state: &LobbyState) -> bool {
    Lan::joining() && state.offline.is_some()
}

/// Whether a party can be opened here, and not only joined.
pub(super) fn hosts() -> bool {
    Lan::hosting() == Hosting::Yes
}

/// The party, if there is one.
fn party(state: &mut LobbyState) -> Option<&mut party::Party> {
    state.offline.as_mut()?.lan.as_mut()
}

/// Whether the room is a LAN party's table.
pub(crate) fn at_a_party(state: &LobbyState) -> bool {
    state
        .offline
        .as_ref()
        .is_some_and(offline::Offline::at_a_party)
}

/// Whether the room is one of this computer alone, where every other chair is
/// the house's.
pub(super) fn alone(state: &LobbyState) -> bool {
    state.offline.is_some() && !at_a_party(state)
}

pub(super) fn press(act: Act, state: &mut LobbyState, mailbox: &Mailbox) {
    if !offered(state) {
        return;
    }
    state.lan.missing = None;
    match act {
        Act::Show => {
            state.header_menu = None;
            state.lan.open = true;
        }
        Act::Close => {
            state.lan.open = false;
            state.lan.over_table = false;
        }
        Act::Nothing | Act::Type(_) => {}
        Act::Seats(seats) => state.lan.seats = Some(seats),
        Act::Open => open(state, mailbox),
        Act::Look => look(state, mailbox),
        Act::Leave => {
            let waiting = at_a_party(state) && state.lobby.awaiting().is_some();
            if let Some(offline) = state.offline.as_mut() {
                offline.lan = None;
            }
            state.lan.typed[Entry::Code as usize].clear();
            leave_the_room(state, mailbox, waiting);
        }
        inside => at_the_party(inside, state),
    }
}

/// Opens a party.
fn open(state: &mut LobbyState, mailbox: &Mailbox) {
    let host = state.lan.typed(Entry::Name).to_owned();
    if host.is_empty() {
        state.lan.missing = Some(Phrase::LanNeedsName);
        return;
    }
    if !hosts() {
        return;
    }
    let party = match state.lan.typed(Entry::Party) {
        "" => Phrase::LanTitle.text(state.lobby.lang()),
        named => named,
    };
    let lan = Lan::host(Hosted {
        party: party.to_owned(),
        host,
        records: baylee_client_table::lan::records(),
    });
    begin(state, mailbox, lan);
}

/// Asks at the address.
fn look(state: &mut LobbyState, mailbox: &Mailbox) {
    let address = state.lan.typed(Entry::Address).to_owned();
    begin(state, mailbox, Lan::knock(address));
}

/// A party takes the place of the table that was being arranged here.
fn begin(state: &mut LobbyState, mailbox: &Mailbox, lan: Lan) {
    let seats = state.lan.seats();
    let waiting = state.lobby.awaiting().is_some();
    if let Some(offline) = state.offline.as_mut() {
        offline.close_table();
        offline.lan = Some(party::Party::new(lan, seats));
    }
    leave_the_room(state, mailbox, waiting);
}

fn leave_the_room(state: &mut LobbyState, mailbox: &Mailbox, waiting: bool) {
    let next = if waiting {
        state.lobby.apply(LobbyEvent::Left)
    } else {
        state.lobby.refresh()
    };
    dispatch(state, mailbox, next);
}

/// The presses that need a party.
fn at_the_party(act: Act, state: &mut LobbyState) {
    let name = state.lan.typed(Entry::Name).to_owned();
    let code = state.lan.typed(Entry::Code).to_owned();
    if act == Act::ComeIn && name.is_empty() {
        state.lan.missing = Some(Phrase::LanNeedsName);
        return;
    }
    let Some(party) = party(state) else { return };
    let inside = party.inside();
    let said = match act {
        Act::ComeIn => Some(Said::ComeIn {
            name,
            code: Code(code),
        }),
        Act::Again => Some(Said::Again),
        Act::Allow => Some(Said::Allow),
        Act::Lock(true) => Some(Said::Order(Order::Lock)),
        Act::Lock(false) => Some(Said::Order(Order::Unlock)),
        Act::NewCode => Some(Said::Order(Order::NewCode)),
        Act::Remove(person) => Some(Said::Order(Order::Remove { person })),
        Act::LetHousePlay(number, chair) => inside.and_then(|inside| {
            let mut tables = inside.party.tables.iter();
            let table = tables.find(|table| table.number == number)?.id;
            Some(Said::Order(Order::LetHousePlay { table, chair }))
        }),
        Act::Network(at) => inside
            .and_then(|inside| inside.door.as_ref()?.networks.get(usize::from(at)))
            .map(|network| {
                Said::Order(Order::Network {
                    address: network.address,
                })
            }),
        Act::Same(yes) => inside
            .and_then(|inside| inside.same.as_ref())
            .map(|same| Said::Same {
                person: same.person,
                was: same.was,
                yes,
            }),
        Act::Sit(number) => inside.and_then(|inside| {
            let mut tables = inside.party.tables.iter();
            let table = tables.find(|table| table.number == number)?;
            let mut chairs = (0..).zip(&table.chairs);
            let (chair, _) = chairs.find(|(_, chair)| chair.sitter == Sitter::Nobody)?;
            Some(Said::Ask(Ask::Sit {
                table: table.id,
                chair,
            }))
        }),
        Act::Show
        | Act::Close
        | Act::Nothing
        | Act::Type(_)
        | Act::Seats(_)
        | Act::Open
        | Act::Look
        | Act::Leave => None,
    };
    if let Some(said) = said {
        party.press(said);
    }
}

/// Asks the party for news once a frame, during a game too, and tells the
/// lobby.
pub(super) fn follow(mut state: ResMut<LobbyState>, mailbox: Res<Mailbox>) {
    let Some(party) = party(state.bypass_change_detection()) else {
        return;
    };
    if !party.poll() {
        return;
    }
    let state = &mut *state;
    let lang = state.lobby.lang();
    let waiting = state.lobby.awaiting().is_some();
    let chosen = state.lobby.selected();
    let chosen = chosen.and_then(|deck| state.lobby.decks().get(deck));
    let chosen = chosen.map(|deck| deck.id.clone());
    let Some(offline) = state.offline.as_mut() else {
        return;
    };
    let hosting = offline
        .lan
        .as_ref()
        .and_then(party::Party::inside)
        .is_some_and(baylee_party_client::Inside::hosting);
    // A host without a choice plays the first deck. A guest chooses.
    let deck = chosen
        .or_else(|| hosting.then(|| offline.own_deck(0)).flatten())
        .and_then(|deck| offline.sent_deck(&deck));
    let Some(party) = offline.lan.as_mut() else {
        return;
    };
    let events = party.advance(waiting, deck, lang);
    let over = matches!(party.page(), Page::Over(_));
    let inside = party.inside().is_some();
    if inside {
        // The way in is behind them: the code need not stand anywhere.
        state.lan.typed[Entry::Code as usize].clear();
    }
    if over {
        state.lan.open = true;
    }
    for event in events {
        // A guest who sits down goes to the table; the host still has a code
        // to read out.
        if matches!(event, LobbyEvent::Seated(_)) && !hosting {
            state.lan.open = false;
        }
        let next = state.lobby.apply(event);
        dispatch(state, &mailbox, next);
    }
}

/// Looks whether others may join here for as long as the settings show it.
fn guests(mut state: ResMut<LobbyState>) {
    let row = settings_map::Row::LanGuests;
    let shown = Permission::HERE
        && state.settings.is_open()
        && state.settings_section() == settings_map::of(row).section;
    let guests = &mut state.bypass_change_detection().lan.guests;
    let news = match guests {
        Some(guests) if shown => guests.poll(),
        Some(_) => {
            *guests = None;
            false
        }
        None if shown => guests.insert(Permission::look()).state() != Permitted::Looking,
        None => false,
    };
    if news {
        state.set_changed();
    }
}

/// Keeps what is typed, within its bound.
fn keep(
    mut state: ResMut<LobbyState>,
    mut fields: Query<(&mut ShellField, &Entry), Changed<ShellField>>,
) {
    for (mut field, entry) in &mut fields {
        let most = entry.most();
        if field.value.chars().count() > most {
            field.value = field.value.chars().take(most).collect();
        }
        let typed = &mut state.bypass_change_detection().lan.typed[*entry as usize];
        if *typed != field.value {
            typed.clone_from(&field.value);
        }
    }
}

/// Whether the sheet has the keys. `Esc` puts it away. Asked every frame, so
/// the state comes in its wrapper: a plain borrow would mark it changed.
pub(super) fn keys(codes: &ButtonInput<KeyCode>, state: &mut ResMut<LobbyState>) -> bool {
    if !state.lan.open {
        return false;
    }
    if codes.just_pressed(KeyCode::Escape) {
        state.lan.open = false;
    }
    true
}

/// Enter in a field presses the button beside it.
fn enter(
    codes: Option<Res<ButtonInput<KeyCode>>>,
    focus: Option<Res<InputFocus>>,
    entries: Query<&Entry>,
    mut state: ResMut<LobbyState>,
    mailbox: Res<Mailbox>,
) {
    if !state.lan.open || !codes.is_some_and(|codes| codes.just_pressed(KeyCode::Enter)) {
        return;
    }
    let field = focus.as_deref().and_then(InputFocus::get);
    let act = match field.and_then(|field| entries.get(field).ok()) {
        Some(Entry::Party) => Act::Open,
        Some(Entry::Address) => Act::Look,
        Some(Entry::Code) => Act::ComeIn,
        Some(Entry::Name) | None => return,
    };
    press(act, &mut state, &mailbox);
}

/// Puts one of the ready-made pages on the sheet, for a picture of it. Whether there is
/// one of that name, and an offline lobby to stand in.
#[cfg(feature = "dev-control")]
pub(crate) fn stage(state: &mut LobbyState, name: &str) -> bool {
    let mut pages = baylee_party_client::samples::every().into_iter();
    let page = pages.find(|(of, _)| *of == name).map(|(_, page)| page);
    let (Some(page), Some(offline)) = (page, state.offline.as_mut()) else {
        return false;
    };
    offline.lan = Some(party::Party::new(Lan::shown(page), 2));
    state.lan.open = true;
    true
}

/// The sheet alone, for a test that lays it out.
#[cfg(test)]
pub(super) fn install_sheet(app: &mut App) {
    app.add_systems(Update, draw::draw);
}

/// Installs the sheet and what follows a party.
pub(super) fn install(app: &mut App) {
    app.add_systems(
        Update,
        (
            follow.after(super::systems::poll),
            guests,
            at_table::call.after(follow).before(draw::draw),
            at_table::escape.before(super::keyboard::keyboard),
            keep.after(FocusSystems).before(enter),
            enter.after(FocusSystems),
            draw::draw
                .after(follow)
                .after(enter)
                .run_if(resource_exists::<UiFonts>),
        ),
    );
}
