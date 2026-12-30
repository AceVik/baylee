//! A LAN party as the lobby's room: its tables read as the game list's, and
//! what the room asks for said to the party.
//!
//! The waiting room is the one every table has. Offline it asks
//! [`Offline::perform`], and while there is a party the questions about a
//! table are answered here. The party answers later, so each question gets
//! `Moved` at once and what came of it is in the party's next page
//! ([`Party::advance`]).

use super::super::offline::Offline;
use super::words;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::{
    GameListing, GameSeat, GameSummary, LobbyEvent, LobbyRequest, SeatHandover, SeatKind,
};
use baylee_party_client::host::Order;
use baylee_party_client::room::{
    Ask, ChairView, DeckState, Refusal, SentDeck, Sitter, TableState, TableView,
};
use baylee_party_client::{Inside, Lan, LanTable, Page, Press};
use uuid::Uuid;

/// The level of a house chair nobody chose one for.
const LEVEL: &str = "steady";

/// The party this client hosts or joined, and what it has asked it for by
/// itself.
#[allow(clippy::struct_excessive_bools)] // each answers a question of its own
pub(crate) struct Party {
    lan: Lan,
    /// How many chairs its table gets, for whoever hosts it.
    chairs: u8,
    /// The host's table was asked for, and the host's own chair.
    opened: bool,
    sat: bool,
    /// The table asked to be opened again after its game.
    again: Option<Uuid>,
    /// The table this client asked for a chair at, until its deck was brought
    /// there.
    wants: Option<Uuid>,
    /// The chair was given up, and the party does not show it yet.
    standing: bool,
    /// A game that began and waits for this client to sit down.
    ready: Option<LanTable>,
    /// This client is at its table.
    playing: bool,
    /// Something changed here that the page does not say.
    stirred: bool,
    /// The deck sent last, for the row a host complains about.
    sent: Option<SentDeck>,
    /// The refusal said last.
    said: Option<Refusal>,
}

impl Party {
    pub(crate) fn new(lan: Lan, chairs: u8) -> Self {
        Self {
            lan,
            chairs,
            opened: false,
            sat: false,
            again: None,
            wants: None,
            standing: false,
            ready: None,
            playing: false,
            // The first page is news too.
            stirred: true,
            sent: None,
            said: None,
        }
    }

    pub(crate) fn page(&self) -> &Page {
        self.lan.page()
    }

    pub(crate) fn inside(&self) -> Option<&Inside> {
        match self.lan.page() {
            Page::Inside(inside) => Some(inside),
            _ => None,
        }
    }

    pub(crate) fn press(&mut self, press: Press) {
        match &press {
            Press::Ask(Ask::Sit { table, .. }) => self.wants = Some(*table),
            Press::Ask(Ask::Stand { .. }) => self.wants = None,
            _ => {}
        }
        self.lan.press(press);
    }

    /// Takes what is new. Whether anything is.
    pub(super) fn poll(&mut self) -> bool {
        let mut new = self.lan.poll();
        if let Some(table) = self.lan.take_table() {
            self.ready = Some(table);
            new = true;
        }
        std::mem::take(&mut self.stirred) || new
    }

    /// The game that began, for the table's host.
    pub(crate) fn sit_down(&mut self) -> Option<LanTable> {
        let table = self.ready.take()?;
        self.playing = true;
        Some(table)
    }

    /// This client left its table. Nobody waits for a chair at a LAN table by
    /// the clock, so one left in the middle of a game goes to the house.
    pub(crate) fn stood_up(&mut self) {
        if !std::mem::take(&mut self.playing) {
            return;
        }
        self.stirred = true;
        self.ready = None;
        let left = self.inside().and_then(|inside| {
            let (table, _) = mine(inside)?;
            (table.state == TableState::Playing).then_some(table.id)
        });
        if let Some(table) = left {
            self.standing = true;
            self.press(Press::Ask(Ask::Stand { table }));
        }
    }

    /// What the host's client does by itself: the first table, a chair at it,
    /// and the table again once its game is over.
    fn host(&mut self) {
        let Some(inside) = self.inside().filter(|inside| inside.hosting()) else {
            return;
        };
        let order = match inside.party.tables.first() {
            None if !self.opened => {
                self.opened = true;
                Press::Order(Order::OpenTable {
                    chairs: self.chairs,
                })
            }
            Some(table)
                if table.state == TableState::Gathering
                    && !self.sat
                    && table.chair_of(inside.party.you).is_none() =>
            {
                let table = table.id;
                self.sat = true;
                Press::Ask(Ask::Sit { table, chair: 0 })
            }
            // The room asks its host only to start, and the party wants
            // everybody ready. A refusal is not asked again until it is gone.
            Some(table)
                if !inside.waiting && inside.refused.is_none() && unready(inside, table) =>
            {
                let table = table.id;
                Press::Ask(Ask::Ready { table, ready: true })
            }
            Some(table)
                if matches!(table.state, TableState::Over | TableState::Broken)
                    && !self.playing
                    && self.again != Some(table.id) =>
            {
                let table = table.id;
                self.again = Some(table);
                Press::Order(Order::Again { table })
            }
            _ => return,
        };
        self.press(order);
    }

    /// Goes on from a new page: what the lobby hears of it, in order. `waiting`
    /// is whether the lobby stands in a waiting room, and `deck` the deck its
    /// player has chosen.
    pub(super) fn advance(
        &mut self,
        waiting: bool,
        deck: Option<SentDeck>,
        lang: Lang,
    ) -> Vec<LobbyEvent> {
        let mut events = Vec::new();
        let refused = self.inside().and_then(|inside| inside.refused);
        if self.said != refused {
            self.said = refused;
            if let Some(why) = refused {
                self.wants = None;
                let said = words::refusal(why, self.sent.as_ref(), lang);
                events.push(LobbyEvent::Failed(said));
            }
        }
        self.host();
        let Some(inside) = self.inside() else {
            if waiting {
                events.push(LobbyEvent::Left);
            }
            return events;
        };
        if self.playing || inside.calling {
            return events;
        }
        let seat = mine(inside).map(|(table, chair)| {
            let bare = (!table.setup.modes.same_deck || inside.hosting())
                && table.chairs[usize::from(chair)].deck == DeckState::None;
            (table.id, table.number, table.state, chair, bare)
        });
        match seat {
            None => {
                self.standing = false;
                if waiting {
                    events.push(LobbyEvent::Left);
                }
            }
            Some(_) if self.standing => {}
            Some((table, number, state, chair, bare)) => {
                let gathering = state == TableState::Gathering;
                // A deck goes only where this client asked to sit, and once.
                if self.wants.take_if(|wants| *wants == table).is_some()
                    && gathering
                    && bare
                    && let Some(deck) = deck
                {
                    self.bring(table, deck);
                }
                if !waiting && (gathering || state == TableState::Starting) {
                    events.push(LobbyEvent::Seated(SeatHandover {
                        game_id: name_of(number),
                        seat: chair.into(),
                        seat_token: String::new(),
                        local: true,
                    }));
                }
            }
        }
        events.push(LobbyEvent::Games(self.listing(lang)));
        events
    }

    fn bring(&mut self, table: Uuid, deck: SentDeck) {
        self.sent = Some(deck.clone());
        let deck = Box::new(deck);
        self.press(Press::Ask(Ask::Deck { table, deck }));
    }

    /// The party's tables as the game list has them.
    pub(super) fn listing(&self, lang: Lang) -> GameListing {
        let games = self.inside().map(|inside| {
            let tables = inside.party.tables.iter();
            tables
                .map(|table| self.summary(inside, table, lang))
                .collect()
        });
        GameListing::of(games.unwrap_or_default())
    }

    fn summary(&self, inside: &Inside, table: &TableView, lang: Lang) -> GameSummary {
        let party = &inside.party;
        // A game is played once this client has the way to its seat, which may
        // come a moment after the table says so.
        let playing = match table.state {
            TableState::Playing => self.ready.is_some() || table.chair_of(party.you).is_none(),
            TableState::Gathering
            | TableState::Starting
            | TableState::Over
            | TableState::Broken => false,
        };
        GameSummary {
            id: name_of(table.number),
            shared_deck: table.shared_deck.clone(),
            name: party.name.clone(),
            host: party.person(party.host).map(|host| host.name.clone()),
            yours: inside.hosting(),
            state: if playing { "playing" } else { "waiting" }.into(),
            startable: table.startable,
            setup: table.setup.clone(),
            places: (table.state == TableState::Gathering).then(|| table.places.clone()),
            team_names: Some(table.team_names.clone()),
            seats: (0..)
                .zip(&table.chairs)
                .map(|(at, chair)| seat(inside, at, chair, lang))
                .collect(),
            ..GameSummary::default()
        }
    }
}

/// What the lobby calls the table with this number. Its id is another one for
/// each game; the number stays.
fn name_of(number: u8) -> String {
    format!("lan-{number}")
}

/// The table this player sits at, and their chair.
fn mine(inside: &Inside) -> Option<(&TableView, u8)> {
    let you = inside.party.you;
    let mut tables = inside.party.tables.iter();
    tables.find_map(|table| Some((table, table.chair_of(you)?)))
}

/// Whether this player's chair has all it needs but the word.
fn unready(inside: &Inside, table: &TableView) -> bool {
    let chair = table.chair_of(inside.party.you);
    let chair = chair.and_then(|chair| table.chairs.get(usize::from(chair)));
    table.state == TableState::Gathering
        && chair.is_some_and(|chair| {
            !chair.ready
                && if table.setup.modes.same_deck {
                    table.shared_deck.is_some()
                } else {
                    matches!(chair.deck, DeckState::Chosen { .. })
                }
        })
}

fn seat(inside: &Inside, at: u32, chair: &ChairView, lang: Lang) -> GameSeat {
    let party = &inside.party;
    let (kind, person, ai) = match &chair.sitter {
        Sitter::Nobody => (SeatKind::Human, None, None),
        Sitter::Person(id) => (SeatKind::Human, Some(*id), None),
        Sitter::House(level) => (SeatKind::Ai, None, Some(level.clone())),
    };
    let (deck, format, deck_warning) = match &chair.deck {
        DeckState::None => (String::new(), String::new(), None),
        DeckState::Checking => (Phrase::VeilWorking.text(lang).into(), String::new(), None),
        DeckState::Chosen {
            name,
            format,
            warning,
            ..
        } => (name.clone(), format.clone(), warning.clone()),
    };
    GameSeat {
        seat: at,
        kind,
        ai,
        taken: person.is_some(),
        player: person.map(|id| match party.person(id) {
            Some(person) if person.here => person.name.clone(),
            Some(person) => Phrase::LanAway.fill(lang, &[&person.name]),
            None => String::new(),
        }),
        you: person == Some(party.you),
        host: person == Some(party.host),
        deck,
        format,
        deck_warning,
        ready: chair.ready,
        team: chair.team,
        ..GameSeat::default()
    }
}

impl Offline {
    /// Whether there is a party, and the room is one of its tables.
    pub(crate) fn at_a_party(&self) -> bool {
        self.lan.is_some()
    }

    /// Answers a question about a table while there is a party. `None` is one
    /// that has nothing to do with it.
    pub(in crate::lobby) fn at_the_party(
        &mut self,
        request: &LobbyRequest,
        lang: Lang,
    ) -> Option<LobbyEvent> {
        let party = self.lan.as_ref()?;
        let game = match request {
            LobbyRequest::ListGames(_) => return Some(LobbyEvent::Games(party.listing(lang))),
            LobbyRequest::CreateGame { .. } => {
                return Some(LobbyEvent::Failed(Phrase::LanLeaveFirst.text(lang).into()));
            }
            // Whoever asks all the same, as the table's assistant may: not here.
            LobbyRequest::ChooseRoomRules { .. } => {
                return Some(LobbyEvent::Failed(
                    Phrase::ListNeedsGateway.text(lang).into(),
                ));
            }
            LobbyRequest::ConfigureRoom { game_id, .. }
            | LobbyRequest::Seating { game_id, .. }
            | LobbyRequest::RenameTeam { game_id, .. }
            | LobbyRequest::SetSeat { game_id, .. }
            | LobbyRequest::SetChairDecks { game_id, .. }
            | LobbyRequest::SetReady { game_id, .. }
            | LobbyRequest::StartGame { game_id }
            | LobbyRequest::LeaveGame { game_id }
            | LobbyRequest::JoinGame { game_id, .. } => game_id,
            _ => return None,
        };
        let gone = || LobbyEvent::Failed(Phrase::LanRefusedChanged.text(lang).into());
        let Some(inside) = party.inside() else {
            return Some(gone());
        };
        let mut tables = inside.party.tables.iter();
        let Some(table) = tables.find(|table| name_of(table.number) == *game).cloned() else {
            return Some(gone());
        };
        let (host, you) = (inside.hosting(), table.chair_of(inside.party.you));
        let presses = self.presses(request, &table, host, you);
        if presses.is_empty() {
            return Some(gone());
        }
        let left = matches!(request, LobbyRequest::LeaveGame { .. });
        let party = self.lan.as_mut()?;
        party.standing |= left;
        for press in presses {
            if let Press::Ask(Ask::Deck { deck, .. }) = &press {
                party.sent = Some((**deck).clone());
            }
            party.press(press);
        }
        Some(if left {
            LobbyEvent::Left
        } else {
            LobbyEvent::Moved
        })
    }

    /// What the party is asked for one of the room's requests.
    fn presses(
        &self,
        request: &LobbyRequest,
        table: &TableView,
        host: bool,
        you: Option<u8>,
    ) -> Vec<Press> {
        let id = table.id;
        let one = |press| vec![press];
        match request {
            LobbyRequest::ConfigureRoom { update, .. } => {
                let Ok(chairs) = u8::try_from(update.chairs) else {
                    return Vec::new();
                };
                one(Press::Order(Order::Configure {
                    table: id,
                    chairs,
                    setup: Box::new(update.setup.clone()),
                }))
            }
            LobbyRequest::Seating { command, .. } => one(if host {
                Press::Order(Order::Places {
                    table: id,
                    command: *command,
                })
            } else {
                Press::Ask(Ask::Places {
                    table: id,
                    command: *command,
                })
            }),
            LobbyRequest::RenameTeam { command, .. } => one(Press::Order(Order::NameTeam {
                table: id,
                command: command.clone(),
            })),
            LobbyRequest::SetReady { ready, .. } => one(Press::Ask(Ask::Ready {
                table: id,
                ready: *ready,
            })),
            LobbyRequest::StartGame { .. } => one(Press::Order(Order::Start { table: id })),
            LobbyRequest::LeaveGame { .. } => one(Press::Ask(Ask::Stand { table: id })),
            LobbyRequest::JoinGame { .. } => {
                let mut chairs = (0..).zip(&table.chairs);
                chairs
                    .find(|(_, chair)| chair.sitter == Sitter::Nobody)
                    .map(|(chair, _)| Press::Ask(Ask::Sit { table: id, chair }))
                    .into_iter()
                    .collect()
            }
            LobbyRequest::SetChairDecks { seat, decks, .. } => {
                // One of several is drawn now: the party has one deck a chair.
                let deck = decks.get(super::super::offline::even_index(decks.len()));
                let deck = deck.and_then(|deck| self.sent_deck(deck));
                let chair = u8::try_from(*seat).unwrap_or(u8::MAX);
                deck.map(|deck| house(table, chair, None, Some(deck)))
                    .into_iter()
                    .collect()
            }
            LobbyRequest::SetSeat {
                seat,
                kind,
                ai,
                deck_id,
                team,
                ..
            } => {
                let chair = u8::try_from(*seat).unwrap_or(u8::MAX);
                let deck = deck_id.as_ref().and_then(|deck| self.sent_deck(deck));
                let mut presses = Vec::new();
                if let Some(team) = team {
                    presses.push(Press::Order(Order::Team {
                        table: id,
                        chair,
                        team: (*team != 0).then_some(*team),
                    }));
                }
                if you == Some(chair) {
                    presses.extend(deck.map(|deck| {
                        let deck = Box::new(deck);
                        Press::Ask(Ask::Deck { table: id, deck })
                    }));
                } else if *kind == Some(SeatKind::Human) {
                    presses.push(Press::Order(Order::Free { table: id, chair }));
                } else if kind.is_some() || ai.is_some() || deck.is_some() {
                    let bare = table
                        .chairs
                        .get(usize::from(chair))
                        .is_some_and(|chair| chair.deck == DeckState::None);
                    let deck = if table.setup.modes.same_deck {
                        None
                    } else {
                        deck.or_else(|| {
                            let own = bare.then(|| self.own_deck(usize::from(chair)))??;
                            self.sent_deck(&own)
                        })
                    };
                    presses.push(house(table, chair, ai.clone(), deck));
                }
                presses
            }
            _ => Vec::new(),
        }
    }
}

/// A chair for the house, at this level or the one it has.
fn house(table: &TableView, chair: u8, level: Option<String>, deck: Option<SentDeck>) -> Press {
    let had = table.chairs.get(usize::from(chair));
    let had = had.and_then(|chair| match &chair.sitter {
        Sitter::House(level) => Some(level.clone()),
        Sitter::Nobody | Sitter::Person(_) => None,
    });
    Press::Order(Order::House {
        table: table.id,
        chair,
        level: level.or(had).unwrap_or_else(|| LEVEL.into()),
        deck: deck.map(Box::new),
    })
}

#[cfg(test)]
impl Party {
    /// Turns to another ready-made page.
    pub(in crate::lobby) fn turn(&mut self, page: Page) {
        self.lan = Lan::shown(page);
        self.stirred = true;
    }

    /// What was asked of a ready-made page.
    pub(in crate::lobby) fn pressed(&mut self) -> Vec<Press> {
        self.lan.pressed()
    }
}
