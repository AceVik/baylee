//! The tables: chairs, decks, settings and how far each game is.
//!
//! Nothing here waits, connects or knows a card. A request changes the tables
//! or is refused, and what has to happen outside comes out as [`Effect`]s in
//! order. So every rule about who may do what is a function of its arguments,
//! and the tests need no socket.

mod chairs;
mod host;
#[cfg(test)]
mod tests;

use baylee_core::preset::{RoomSetup, two_headed_giant_teams};
use baylee_party_wire::limits::TABLES;
use baylee_party_wire::room::{Ask, Refusal, SentDeck, TableState, TableView};
use baylee_party_wire::table::{FromTable, Judged, ToTable};
use baylee_protocol::seating::{SeatLayout, TeamNames};
use chairs::{Chair, Waits};
use uuid::Uuid;

/// Who is told what came of a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Asker {
    /// A guest, by connection and the request's number.
    Guest(u64, u32),
    /// The host's client, by the order's number.
    Host(u32),
}

/// What has to happen outside.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Effect {
    /// Start this table's engine, in place of the one it had.
    Engine(Uuid),
    /// This table needs no engine any more.
    NoEngine(Uuid),
    /// Say this to the table's engine.
    Say(Uuid, ToTable),
    /// Close the connections to this table's seats, or to one of them.
    Unseat(Uuid, Option<u8>),
    /// Tell somebody what came of their request.
    Answer(Asker, Result<(), Refusal>),
}

/// Whether a request is answered now or when the engine has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Answered {
    Now,
    Later,
}

/// Whether the engine is being asked about the decks. One question at a time,
/// however fast people change their minds: each costs it more than it costs them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Judging {
    No,
    Yes,
    /// And the table has changed since: the answer is out of date.
    Again,
}

pub(crate) struct Table {
    id: Uuid,
    number: u8,
    state: TableState,
    chairs: Vec<Chair>,
    setup: RoomSetup,
    /// Whose chair supplies the list, even after a seat swap.
    shared_host: Option<u32>,
    places: SeatLayout,
    team_names: TeamNames,
    /// Numbers for the engine's decks, never used twice at one table.
    last_deck: u32,
    /// The last question about the decks.
    judged: u32,
    judging: Judging,
    /// Who asked for the game that is being dealt.
    starting: Option<Asker>,
}

/// Every table of the party, oldest first.
#[derive(Default)]
pub(crate) struct Tables(Vec<Table>);

impl Tables {
    /// Does what a guest asks. An error changed nothing.
    pub fn ask(
        &mut self,
        person: u32,
        asker: Asker,
        ask: Ask,
        lead: u32,
        out: &mut Vec<Effect>,
    ) -> Result<Answered, Refusal> {
        match ask {
            Ask::Sit { table, chair } => self.find(table)?.sit(person, chair)?,
            Ask::Stand { table } => self.find(table)?.stand(person, lead, out)?,
            Ask::Deck { table, deck } => {
                let table = self.find(table)?;
                table.gathering()?;
                if table.setup.modes.same_deck && person != lead {
                    return Err(Refusal::Setup);
                }
                let chair = table.chair_of(person).ok_or(Refusal::NotSeated)?;
                table.read_deck(chair, *deck, Some(asker), out)?;
                return Ok(Answered::Later);
            }
            Ask::Ready { table, ready } => self.find(table)?.ready(person, ready)?,
            Ask::Places { table, command } => {
                self.find(table)?
                    .change_places(person, false, command, lead, out)?;
            }
        }
        Ok(Answered::Now)
    }

    /// What a table's engine said.
    pub fn heard(&mut self, table: Uuid, said: FromTable, lead: u32, out: &mut Vec<Effect>) {
        if let Ok(table) = self.find(table) {
            table.heard(said, lead, out);
        }
    }

    /// The table's engine is gone, and nobody asked it to go.
    pub fn engine_gone(&mut self, table: Uuid, out: &mut Vec<Effect>) {
        let Ok(table) = self.find(table) else { return };
        table.state = TableState::Broken;
        for chair in &mut table.chairs {
            if let Some(asker) = chair.interrupted() {
                out.push(Effect::Answer(asker, Err(Refusal::Engine)));
            }
        }
        if let Some(asker) = table.starting.take() {
            out.push(Effect::Answer(asker, Err(Refusal::Engine)));
        }
        out.push(Effect::Unseat(table.id, None));
    }

    /// Somebody was removed: their chairs are empty, or the house's.
    pub fn removed(&mut self, person: u32, lead: u32, out: &mut Vec<Effect>) {
        for table in &mut self.0 {
            if table.chair_of(person).is_some() {
                table.lose(person, lead, out);
            }
        }
    }

    /// Whether somebody has a chair at any table.
    pub fn sits(&self, person: u32) -> bool {
        self.0.iter().any(|table| table.chair_of(person).is_some())
    }

    /// `was` is now `person`, wherever they sat.
    pub fn hand_over(&mut self, was: u32, person: u32) {
        for table in &mut self.0 {
            if table.shared_host == Some(was) {
                table.shared_host = Some(person);
                table.nobody_is_ready();
            }
            if let Some(at) = table.chair_of(was) {
                table.chairs[usize::from(at)].seat(person);
            }
        }
    }

    /// The chair at which `person` may connect to this table's game.
    pub fn seat(&self, table: Uuid, person: u32) -> Option<u8> {
        let table = self.0.iter().find(|one| one.id == table)?;
        if table.state != TableState::Playing {
            return None;
        }
        let seat = table.chair_of(person)?;
        (!table.chairs[usize::from(seat)].stand_in).then_some(seat)
    }

    /// The tables as `person` sees them.
    pub fn view(&self, person: u32, host: u32) -> Vec<TableView> {
        self.0
            .iter()
            .map(|table| table.view(person, host))
            .collect()
    }

    fn find(&mut self, table: Uuid) -> Result<&mut Table, Refusal> {
        self.0
            .iter_mut()
            .find(|one| one.id == table)
            .ok_or(Refusal::NoTable)
    }

    fn full(&self) -> bool {
        self.0.len() >= TABLES
    }
}

impl Table {
    fn gathering(&self) -> Result<(), Refusal> {
        match self.state {
            TableState::Gathering => Ok(()),
            _ => Err(Refusal::NotNow),
        }
    }

    fn chair_of(&self, person: u32) -> Option<u8> {
        self.chairs
            .iter()
            .position(|chair| chair.is(person))
            .and_then(|at| u8::try_from(at).ok())
    }

    fn sit(&mut self, person: u32, at: u8) -> Result<(), Refusal> {
        self.gathering()?;
        if self.chair_of(person).is_some() {
            return Err(Refusal::NotNow);
        }
        let chair = self
            .chairs
            .get_mut(usize::from(at))
            .ok_or(Refusal::NoChair)?;
        if !chair.is_free() {
            return Err(Refusal::Taken);
        }
        chair.seat(person);
        self.places.changed();
        Ok(())
    }

    fn stand(&mut self, person: u32, lead: u32, out: &mut Vec<Effect>) -> Result<(), Refusal> {
        let at = self.chair_of(person).ok_or(Refusal::NotSeated)?;
        if self.state == TableState::Starting || self.chairs[usize::from(at)].stand_in {
            return Err(Refusal::NotNow);
        }
        self.lose(person, lead, out);
        Ok(())
    }

    /// `person` is not at this table any more. In a running game their chair
    /// is the house's from now on; otherwise it is empty.
    fn lose(&mut self, person: u32, lead: u32, out: &mut Vec<Effect>) {
        let Some(at) = self.chair_of(person) else {
            return;
        };
        match self.state {
            TableState::Playing | TableState::Starting => self.stand_in(at, out),
            TableState::Gathering | TableState::Over | TableState::Broken => {
                self.empty(at, out);
                self.judge(lead, out);
            }
        }
    }

    /// The house plays this chair from now on, whoever sat in it.
    fn stand_in(&mut self, at: u8, out: &mut Vec<Effect>) {
        let chair = &mut self.chairs[usize::from(at)];
        if chair.stand_in {
            return;
        }
        chair.stand_in = true;
        // A table still being dealt hears it once it can (`heard`).
        if self.state == TableState::Playing {
            out.push(Effect::Unseat(self.id, Some(at)));
            out.push(Effect::Say(
                self.id,
                ToTable::Detached {
                    seat: at,
                    left: true,
                },
            ));
        }
    }

    /// Takes everything out of a chair but its team.
    fn empty(&mut self, at: u8, out: &mut Vec<Effect>) {
        let at = usize::from(at);
        let Some(chair) = self.chairs.get_mut(at) else {
            return;
        };
        let team = chair.team;
        let chair = std::mem::replace(chair, Chair::empty(team));
        self.forget(chair, out);
        self.places.vacate(at);
    }

    /// The engine forgets the decks of a chair that is gone.
    fn forget(&self, chair: Chair, out: &mut Vec<Effect>) {
        let (decks, asker) = chair.into_decks();
        out.extend(decks.map(|deck| Effect::Say(self.id, ToTable::Forget { deck })));
        out.extend(asker.map(|asker| Effect::Answer(asker, Err(Refusal::NotSeated))));
    }

    fn shared_chair(&self) -> Option<&Chair> {
        let at = self.chair_of(self.shared_host?)?;
        self.chairs
            .get(usize::from(at))
            .filter(|chair| chair.has_deck())
    }

    fn ready(&mut self, person: u32, ready: bool) -> Result<(), Refusal> {
        self.gathering()?;
        let at = self.chair_of(person).ok_or(Refusal::NotSeated)?;
        let deck = if self.setup.modes.same_deck {
            self.shared_chair().is_some()
        } else {
            self.chairs[usize::from(at)].has_deck()
        };
        let chair = &mut self.chairs[usize::from(at)];
        if ready && !deck {
            return Err(Refusal::NoDeck);
        }
        chair.ready = ready;
        Ok(())
    }

    fn nobody_is_ready(&mut self) {
        for chair in &mut self.chairs {
            chair.ready = false;
        }
    }

    /// Sends a deck to the engine for a chair. The one it had stays until the
    /// new one is read. One at a time: whoever sends decks faster than they are
    /// read must not pile them up here.
    fn read_deck(
        &mut self,
        at: u8,
        sent: SentDeck,
        asker: Option<Asker>,
        out: &mut Vec<Effect>,
    ) -> Result<(), Refusal> {
        sent.measured().map_err(|_| Refusal::DeckSize)?;
        let table = self.id;
        let chair = self
            .chairs
            .get_mut(usize::from(at))
            .ok_or(Refusal::NoChair)?;
        if chair.waits.is_some() {
            return Err(Refusal::Checking);
        }
        self.last_deck += 1;
        let deck = self.last_deck;
        chair.ready = false;
        chair.waits = Some(Waits {
            deck,
            sent: sent.clone(),
            asker,
        });
        out.push(Effect::Say(
            table,
            ToTable::Read {
                deck,
                sent: Box::new(sent),
            },
        ));
        Ok(())
    }

    fn heard(&mut self, said: FromTable, lead: u32, out: &mut Vec<Effect>) {
        match said {
            FromTable::Hello(_) => {}
            FromTable::Read { deck, cards } => {
                // Nobody waits for it: its chair changed its mind, and said so.
                if let Some(chair) = self.chairs.iter_mut().find(|chair| chair.waits_for(deck)) {
                    let (before, asker) = chair.read(cards);
                    if self.setup.modes.same_deck {
                        self.nobody_is_ready();
                    }
                    out.extend(before.map(|deck| Effect::Say(self.id, ToTable::Forget { deck })));
                    out.extend(asker.map(|asker| Effect::Answer(asker, Ok(()))));
                    self.judge(lead, out);
                }
            }
            FromTable::Unread { deck, why } => {
                if let Some(chair) = self.chairs.iter_mut().find(|chair| chair.waits_for(deck)) {
                    let asker = chair.waits.take().and_then(|waits| waits.asker);
                    out.extend(asker.map(|asker| Effect::Answer(asker, Err(why))));
                }
            }
            FromTable::Judged { round, warnings } => {
                if round != self.judged {
                    return;
                }
                if std::mem::replace(&mut self.judging, Judging::No) == Judging::Again {
                    self.judge(lead, out);
                } else {
                    for (chair, warning) in self.chairs.iter_mut().zip(warnings) {
                        chair.warn(warning);
                    }
                }
            }
            FromTable::Dealt => {
                if self.state == TableState::Starting {
                    self.state = TableState::Playing;
                    out.extend(
                        self.starting
                            .take()
                            .map(|asker| Effect::Answer(asker, Ok(()))),
                    );
                    // Whoever left while it was dealt.
                    for (seat, chair) in (0..).zip(&self.chairs) {
                        if chair.stand_in {
                            out.push(Effect::Say(self.id, ToTable::Detached { seat, left: true }));
                        }
                    }
                }
            }
            FromTable::NotDealt { why } => {
                if self.state == TableState::Starting {
                    self.state = TableState::Gathering;
                    out.extend(
                        self.starting
                            .take()
                            .map(|asker| Effect::Answer(asker, Err(why))),
                    );
                    self.give_up_stand_ins(out);
                }
            }
            FromTable::Over => {
                self.state = TableState::Over;
                out.push(Effect::Unseat(self.id, None));
                out.push(Effect::NoEngine(self.id));
            }
        }
    }

    /// Chairs the house held for somebody who is gone are empty again.
    fn give_up_stand_ins(&mut self, out: &mut Vec<Effect>) {
        for at in 0..self.chairs.len() {
            if self.chairs[at].stand_in
                && let Ok(at) = u8::try_from(at)
            {
                self.empty(at, out);
            }
        }
    }

    /// Asks what is wrong with the decks as the table stands now.
    fn judge(&mut self, lead: u32, out: &mut Vec<Effect>) {
        if self.state != TableState::Gathering {
            return;
        }
        if self.judging != Judging::No {
            self.judging = Judging::Again;
            return;
        }
        self.judging = Judging::Yes;
        self.judged = self.judged.wrapping_add(1);
        out.push(Effect::Say(
            self.id,
            ToTable::Judge {
                round: self.judged,
                chairs: self
                    .chairs
                    .iter()
                    .map(|chair| Judged {
                        deck: self.shared_chair().unwrap_or(chair).deck_number(),
                        team: chair.team,
                    })
                    .collect(),
                setup: Box::new(self.setup.clone()),
                lead: self.chair_of(lead),
            },
        ));
    }

    /// Whether everybody is ready and the chairs make a game.
    fn startable(&self) -> bool {
        self.state == TableState::Gathering
            && if self.setup.modes.same_deck {
                self.shared_chair().is_some()
                    && self
                        .chairs
                        .iter()
                        .all(|chair| !chair.is_free() && (chair.ready || chair.is_house()))
            } else {
                self.chairs.iter().all(Chair::settled)
            }
            && !self.places.offers.iter().any(|offer| offer.setup)
            && (!self.setup.two_headed_giant
                || two_headed_giant_teams(self.chairs.iter().map(|chair| chair.team)))
    }

    fn view(&self, person: u32, host: u32) -> TableView {
        TableView {
            id: self.id,
            shared_deck: self
                .chair_of(person)
                .and_then(|_| self.shared_chair()?.shared_list()),
            number: self.number,
            state: self.state,
            chairs: self
                .chairs
                .iter()
                .map(|chair| {
                    let mut row = chair.view();
                    if self.setup.modes.same_deck {
                        row.deck = self
                            .shared_chair()
                            .map_or(baylee_party_wire::room::DeckState::None, |host| {
                                host.view().deck
                            });
                    }
                    row
                })
                .collect(),
            setup: self.setup.clone(),
            places: self
                .places
                .visible(self.chair_of(person).unwrap_or(u8::MAX), person == host),
            team_names: self.team_names.clone(),
            startable: self.startable(),
        }
    }
}
