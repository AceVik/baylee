//! Bind the grip to what the player saw. Resolve a drop into ordinary
//! presses against the live screen, never a request of its own.

use super::{LobbyState, Press, Target};
use crate::buildui::DeckTab;
use crate::lobby::{
    BuildPress as B, Chapter, Phrase, RoomPress, Screen, Zone,
    decks::{
        DecksTab,
        organizer::{self, Group},
    },
    drafting,
    press::subject::Subject,
    room::{self, places},
};
use crate::prefs::Prefs;
use baylee_client_core::deckbuilder::DeckBuilder;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Card {
    Board(baylee_client_core::deckbuilder::board::Card),
    Search(usize),
    Row(usize),
    Leader(usize),
}

impl Card {
    pub(super) fn slot(self, deck: &DeckBuilder) -> Option<usize> {
        match self {
            Self::Board(c) => Some(c.entry(deck)?.slot),
            Self::Search(slot) | Self::Leader(slot) => Some(slot),
            Self::Row(at) => Some(deck.entries(deck.zone()).get(at)?.slot),
        }
    }

    fn from(press: B, board: bool) -> Option<Self> {
        match press {
            B::Board(crate::buildui::board::Action::Select(c)) if c.leader => {
                Some(Self::Leader(c.slot))
            }
            B::Board(crate::buildui::board::Action::Select(c)) => Some(Self::Board(c)),
            B::AddFromPool(..) if !board => None,
            B::AddFromPool(i, _) | B::Inspect(i) | B::PickPrint(i) => Some(Self::Search(i)),
            B::InspectRow(i) | B::PickRowPrint(i) => Some(Self::Row(i)),
            B::InspectCommander(i) | B::PickCommanderPrint(i) => Some(Self::Leader(i)),
            _ => None,
        }
    }

    fn places(self, deck: &DeckBuilder) -> Vec<Target> {
        let mut places = Vec::new();
        let main = Target::Tab(DeckTab::Main);
        let side = Target::Tab(DeckTab::Side);
        let source = match self {
            Self::Board(c) => Some(c.zone),
            Self::Row(_) => Some(deck.zone()),
            _ => None,
        };
        if source != Some(Zone::Main) {
            places.push(main);
        }
        // A draft shares the one-zone layout with Adventure. Its unused
        // stock is the sideboard, so leaving Main returns one copy there.
        if (!deck.adventure() && source != Some(Zone::Side))
            || (deck.drafted() && source == Some(Zone::Main))
        {
            places.push(side);
        }
        if !deck.adventure() && !matches!(self, Self::Leader(_)) {
            places.push(Target::Leader);
        }
        if !matches!(self, Self::Search(_)) && !deck.drafted() {
            places.push(Target::Pool);
        }
        places
    }

    fn promote(self, deck: &DeckBuilder, slot: usize, partner: bool) -> Result<Vec<B>, Phrase> {
        let lead = if partner {
            if !deck.can_partner(slot) {
                return Err(Phrase::BadgeNoLeader);
            }
            B::AddPartner(slot)
        } else {
            if !deck.card(slot).is_some_and(|card| card.commander) {
                return Err(Phrase::BadgeNoLeader);
            }
            B::SetCommander(slot)
        };
        if let Self::Row(at) = self
            && deck.zone() == Zone::Side
        {
            if !deck.can_move_entry(at, Zone::Side, Zone::Main) {
                return Err(Phrase::NoRoomForCopy);
            }
            return Ok(vec![B::MoveRow(at), lead]);
        }
        if let Self::Board(c) = self
            && c.zone == Zone::Side
        {
            if !deck.can_move_entry(c.row, Zone::Side, Zone::Main) {
                return Err(Phrase::NoRoomForCopy);
            }
            return Ok(vec![B::SetTab(DeckTab::Side), B::MoveRow(c.row), lead]);
        }
        if deck.commander_row(slot).is_none() && !deck.can_add(slot, Zone::Main) {
            return Err(Phrase::NoRoomForCopy);
        }
        Ok(vec![lead])
    }

    fn lower(slot: usize, deck: &DeckBuilder, target: Target) -> Result<Vec<B>, Phrase> {
        let mut edits = vec![B::RemoveCommander(slot)];
        if target == Target::Tab(DeckTab::Main) {
            return Ok(edits);
        }
        let Some(at) = deck.commander_row(slot) else {
            return Ok(edits);
        };
        if deck.zone() != Zone::Main {
            edits.push(B::SetTab(DeckTab::Main));
        }
        if target == Target::Pool {
            edits.push(B::RemoveRow(at));
        } else if deck.can_move_entry(at, Zone::Main, Zone::Side) {
            edits.push(B::MoveRow(at));
        } else {
            return Err(Phrase::NoRoomForCopy);
        }
        Ok(edits)
    }

    fn edits(self, state: &LobbyState, target: Target) -> Result<Vec<B>, Phrase> {
        let deck = state.lobby.builder();
        let slot = self.slot(deck).ok_or(Phrase::NoRoomForCopy)?;
        if deck.fixed_commander(slot) {
            return Err(Phrase::ExpeditionBuilderFixedCommander);
        }
        if target == Target::Leader {
            return self.promote(deck, slot, state.commander_pick == Some(true));
        }
        let zone = if target == Target::Tab(DeckTab::Main) {
            Zone::Main
        } else {
            Zone::Side
        };
        match self {
            Self::Board(c) if target == Target::Pool => {
                Ok(vec![B::Board(crate::buildui::board::Action::Less(c))])
            }
            Self::Board(c) if deck.can_move_entry(c.row, c.zone, zone) => {
                let tab = if c.zone == Zone::Main {
                    DeckTab::Main
                } else {
                    DeckTab::Side
                };
                Ok(vec![B::SetTab(tab), B::MoveRow(c.row)])
            }
            Self::Search(_) if deck.can_add(slot, zone) => {
                let shown = super::super::editing::target(state, false);
                Ok(vec![B::AddFromPool(slot, zone != shown)])
            }
            Self::Row(at) if target == Target::Pool || deck.drafted() => Ok(vec![B::RemoveRow(at)]),
            Self::Row(at) if deck.can_move_entry(at, deck.zone(), zone) => Ok(vec![B::MoveRow(at)]),
            Self::Leader(_) => Self::lower(slot, deck, target),
            _ => Err(Phrase::NoRoomForCopy),
        }
    }
}

#[derive(PartialEq)]
pub(super) enum Source {
    Card(Card, u64, Subject),
    Pack(drafting::Slot, String, u32),
    Seat(u8, String, u64),
    Deck(usize, Subject),
}

pub(super) struct Grip {
    press: Press,
    session: u64,
    pub source: Source,
    pub preview: Option<crate::lobby::HoverCard>,
    pub name: String,
    pub places: Vec<Target>,
    pub folders: Vec<(usize, Group)>,
}

fn folders_for(state: &LobbyState, prefs: &Prefs, id: &str) -> Vec<(usize, Group)> {
    let current = prefs
        .all()
        .deck_labels
        .get(id)
        .map_or("", |l| l.folder.as_str());
    organizer::groups(state, prefs.all())
        .into_iter()
        .enumerate()
        .filter_map(|(i, (g, _))| match &g {
            Group::Folder(name) if name != current => Some((i, g)),
            Group::Unfiled if !current.is_empty() => Some((i, g)),
            _ => None,
        })
        .collect()
}

impl Grip {
    pub fn slot(&self, state: &LobbyState) -> Option<usize> {
        if let Source::Card(card, ..) = self.source {
            card.slot(state.lobby.builder())
        } else {
            None
        }
    }

    pub fn new(state: &LobbyState, prefs: &Prefs, press: Press) -> Option<Self> {
        let lobby = &state.lobby;
        if state.confirmation.is_some()
            || state.menu.is_some()
            || state.header_menu.is_some()
            || state.about_open
            || state.settings != super::super::SettingsPane::Closed
        {
            return None;
        }
        let mut folders = Vec::new();
        let (source, name, places) = match press {
            Press::Build(action) if matches!(lobby.screen(), Screen::Build) => {
                let card = Card::from(action, state.build.board.active)?;
                let deck = lobby.builder();
                if deck.picker().is_some()
                    || deck.inspecting().is_some()
                    || deck.import_review().is_some()
                    || state.build.menu.is_some()
                {
                    return None;
                }
                let slot = card.slot(deck)?;
                if matches!(card, Card::Leader(_)) && !deck.is_commander(slot) {
                    return None;
                }
                let subject = Subject::of(state, prefs, press)?;
                (
                    Source::Card(card, deck.visit(), subject),
                    deck.card(slot)?.name.clone(),
                    card.places(deck),
                )
            }
            Press::Draft(drafting::Action::Choose(slot)) => {
                let (room, card, name) = drafting::offered(state, slot)?;
                (Source::Pack(slot, room, card), name, vec![Target::Pick])
            }
            Press::Room(RoomPress::Places(
                places::Action::Inspect(from)
                | places::Action::Source(from)
                | places::Action::Destination(from),
            )) => {
                let game = room::host_game(state)?;
                if state.room_away
                    || state.room_detail.is_some()
                    || state.room_target.is_some()
                    || state.room_setup_seat.is_some()
                    || state.room_deck_seat.is_some()
                    || state.mcp_sheet_open()
                {
                    return None;
                }
                let seat = game.seats.get(usize::from(from))?;
                if seat.open() {
                    return None;
                }
                let places = (0..u8::try_from(game.seats.len()).ok()?)
                    .filter(|&i| i != from)
                    .map(Target::Seat)
                    .collect();
                (
                    Source::Seat(from, game.id.clone(), game.places.as_ref()?.revision),
                    if seat.you {
                        Phrase::You.text(lobby.lang()).to_owned()
                    } else {
                        places::occupant(seat, lobby.lang())
                    },
                    places,
                )
            }
            Press::Decks(super::super::DecksPress::Filing(organizer::Action::File(at)))
                if state.reads(Chapter::Decks)
                    && state.decks.tab == DecksTab::Mine
                    && state.decks.filing.editing.is_none()
                    && !super::super::over::covers_the_page(state) =>
            {
                let subject = Subject::of(state, prefs, state.as_meant(press)?)?;
                let Subject::Id(id) = &subject else {
                    return None;
                };
                let deck = lobby.decks().iter().find(|deck| deck.id == *id)?;
                folders = folders_for(state, prefs, id);
                if folders.is_empty() {
                    return None;
                }
                let places = folders.iter().map(|(i, _)| Target::Folder(*i)).collect();
                (Source::Deck(at, subject), deck.name.clone(), places)
            }
            _ => return None,
        };
        Some(Self {
            press,
            source,
            preview: None,
            name,
            session: lobby.session_serial(),
            places,
            folders,
        })
    }

    pub fn current(&self, state: &LobbyState, prefs: &Prefs) -> bool {
        self.session == state.lobby.session_serial()
            && Self::new(state, prefs, self.press).is_some_and(|now| {
                self.source == now.source
                    && self.places == now.places
                    && self.folders == now.folders
            })
    }

    pub fn resolve(&self, state: &LobbyState, target: Target) -> Option<Target> {
        let target = match target {
            Target::Body => Target::Tab(state.build.tab),
            Target::Pool if state.lobby.builder().drafted() => Target::Tab(DeckTab::Side),
            other => other,
        };
        self.places.contains(&target).then_some(target)
    }

    pub fn actions(&self, state: &LobbyState, target: Target) -> Result<Vec<Press>, Phrase> {
        match (&self.source, target) {
            (Source::Card(card, ..), _) => Ok(card
                .edits(state, target)?
                .into_iter()
                .map(Press::Build)
                .collect()),
            (Source::Seat(from, _, revision), Target::Seat(to)) => {
                places::assign(state, *from, to, *revision).map(|p| vec![p])
            }
            (Source::Pack(slot, ..), Target::Pick) => drafting::pick(state, *slot),
            (Source::Deck(at, _), Target::Folder(i)) => {
                Ok(vec![organizer::Action::Into(*at, i).press()])
            }
            _ => Err(Phrase::GuardNotOffered),
        }
    }
}
