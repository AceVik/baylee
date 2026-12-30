//! What only the host may do with a table.

use super::chairs::Chair;
use super::{Answered, Asker, Effect, Judging, Table, Tables};
use baylee_core::preset::{AIProfile, RoomSetup};
use baylee_party_wire::limits::CHAIRS;
use baylee_party_wire::room::{Refusal, SentDeck, TableState};
use baylee_party_wire::table::{Seated, Start, ToTable};
use baylee_protocol::seating::{SeatCommand, SeatLayout, TeamNameCommand, TeamNames};
use uuid::Uuid;

impl Tables {
    /// Another table with that many empty chairs.
    pub fn open(&mut self, chairs: u8, out: &mut Vec<Effect>) -> Result<(), Refusal> {
        if self.full() {
            return Err(Refusal::Full);
        }
        if !(2..=CHAIRS).contains(&usize::from(chairs)) {
            return Err(Refusal::NoChair);
        }
        let taken = |number: &u8| self.0.iter().any(|table| table.number == *number);
        let number = (1..=u8::MAX)
            .find(|number| !taken(number))
            .ok_or(Refusal::Full)?;
        let id = Uuid::now_v7();
        self.0.push(Table {
            id,
            number,
            state: TableState::Gathering,
            chairs: vec![Chair::default(); usize::from(chairs)],
            setup: RoomSetup::default(),
            shared_host: None,
            places: SeatLayout::default(),
            team_names: TeamNames::default(),
            last_deck: 0,
            judged: 0,
            judging: Judging::No,
            starting: None,
        });
        out.push(Effect::Engine(id));
        Ok(())
    }

    /// Takes a table away that is not being played.
    pub fn close(&mut self, table: Uuid, out: &mut Vec<Effect>) -> Result<(), Refusal> {
        let one = self.find(table)?;
        if matches!(one.state, TableState::Playing | TableState::Starting) {
            return Err(Refusal::NotNow);
        }
        for chair in &mut one.chairs {
            if let Some(asker) = chair.interrupted() {
                out.push(Effect::Answer(asker, Err(Refusal::NoTable)));
            }
        }
        self.0.retain(|one| one.id != table);
        out.push(Effect::NoEngine(table));
        Ok(())
    }

    /// Chairs and shared rules.
    pub fn configure(
        &mut self,
        table: Uuid,
        chairs: u8,
        setup: RoomSetup,
        lead: u32,
        out: &mut Vec<Effect>,
    ) -> Result<(), Refusal> {
        let table = self.find(table)?;
        table.gathering()?;
        let chairs = usize::from(chairs);
        baylee_core::preset::GameType::check_hosted(setup.game_type.as_ref())
            .map_err(|_| Refusal::GameType)?;
        setup.validate(chairs).map_err(|_| Refusal::Setup)?;
        if setup.game_type.is_some() && table.chairs.iter().take(chairs).any(|c| c.team.is_some()) {
            return Err(Refusal::GameType);
        }
        if table.chairs.iter().skip(chairs).any(Chair::is_person) {
            return Err(Refusal::Taken);
        }
        let (before, was_giant) = (table.chairs.len(), table.setup.two_headed_giant);
        for chair in table.chairs.split_off(chairs.min(before)) {
            table.forget(chair, out);
        }
        table.chairs.resize_with(chairs, Chair::default);
        table.team_names.configure(
            before,
            was_giant,
            setup.two_headed_giant,
            table.chairs.iter_mut().map(|chair| &mut chair.team),
        );
        table.shared_host = setup.modes.same_deck.then_some(lead);
        table.setup = setup;
        table.places.locked &= u8::MAX >> (CHAIRS - chairs);
        table.changed(lead, out);
        Ok(())
    }

    /// Gives an empty chair or the house's to the house at this level.
    pub fn house(
        &mut self,
        (table, at): (Uuid, u8),
        level: String,
        deck: Option<SentDeck>,
        asker: Asker,
        lead: u32,
        out: &mut Vec<Effect>,
    ) -> Result<Answered, Refusal> {
        let table = self.find(table)?;
        table.gathering()?;
        let chair = table
            .chairs
            .get_mut(usize::from(at))
            .ok_or(Refusal::NoChair)?;
        if chair.is_person() {
            return Err(Refusal::Taken);
        }
        if AIProfile::named(&level).is_none() {
            return Err(Refusal::Setup);
        }
        if table.setup.modes.same_deck && deck.is_some() {
            return Err(Refusal::Setup);
        }
        if deck.as_ref().is_some_and(|deck| deck.measured().is_err()) {
            return Err(Refusal::DeckSize);
        }
        let changed = chair.house(level);
        let answered = match deck {
            Some(deck) => {
                table.read_deck(at, deck, Some(asker), out)?;
                Answered::Later
            }
            None => Answered::Now,
        };
        if changed {
            table.changed(lead, out);
        }
        Ok(answered)
    }

    /// Makes a chair empty: the house's, or one somebody sits in.
    pub fn free_chair(
        &mut self,
        (table, at): (Uuid, u8),
        lead: u32,
        out: &mut Vec<Effect>,
    ) -> Result<(), Refusal> {
        let table = self.find(table)?;
        table.gathering()?;
        if usize::from(at) >= table.chairs.len() {
            return Err(Refusal::NoChair);
        }
        table.empty(at, out);
        table.changed(lead, out);
        Ok(())
    }

    /// Puts a chair on a team.
    pub fn team(
        &mut self,
        (table, at): (Uuid, u8),
        team: Option<u8>,
        lead: u32,
        out: &mut Vec<Effect>,
    ) -> Result<(), Refusal> {
        let table = self.find(table)?;
        table.gathering()?;
        if team.is_some() && table.setup.game_type.is_some() {
            return Err(Refusal::GameType);
        }
        if team.is_some_and(|team| !(1..=CHAIRS).contains(&usize::from(team))) {
            return Err(Refusal::Setup);
        }
        let chair = table
            .chairs
            .get_mut(usize::from(at))
            .ok_or(Refusal::NoChair)?;
        if chair.team == team {
            return Ok(());
        }
        chair.team = team;
        table
            .team_names
            .membership_changed(table.chairs.iter().filter_map(|chair| chair.team));
        table.changed(lead, out);
        Ok(())
    }

    /// Calls a team something.
    pub fn name_team(&mut self, table: Uuid, command: &TeamNameCommand) -> Result<(), Refusal> {
        use baylee_protocol::seating::TeamNameFault;
        let table = self.find(table)?;
        table.gathering()?;
        let teams: Vec<u8> = table.chairs.iter().filter_map(|chair| chair.team).collect();
        match table.team_names.rename(command, teams.into_iter()) {
            Ok(_) => Ok(()),
            Err(TeamNameFault::Changed) => Err(Refusal::Changed),
            Err(_) => Err(Refusal::Name),
        }
    }

    /// Changes places with the host's say.
    pub fn places(
        &mut self,
        table: Uuid,
        host: u32,
        command: SeatCommand,
        out: &mut Vec<Effect>,
    ) -> Result<(), Refusal> {
        self.find(table)?
            .change_places(host, true, command, host, out)
    }

    /// Has the engine deal. Answered once it has.
    pub fn start(
        &mut self,
        table: Uuid,
        asker: Asker,
        name: impl Fn(u32) -> String,
        out: &mut Vec<Effect>,
    ) -> Result<(), Refusal> {
        let table = self.find(table)?;
        table.gathering()?;
        baylee_core::preset::GameType::check_hosted(table.setup.game_type.as_ref())
            .map_err(|_| Refusal::GameType)?;
        baylee_core::preset::GameType::validate_room(
            &table.setup,
            table.chairs.len(),
            table.chairs.iter().any(|c| c.team.is_some()),
        )
        .map_err(|_| Refusal::GameType)?;
        if !table.startable() {
            return Err(Refusal::NotReady);
        }
        let chairs = table
            .chairs
            .iter()
            .map(|chair| {
                Some(Seated {
                    deck: table.shared_chair().unwrap_or(chair).deck_number()?,
                    player: chair.player(&name)?,
                    team: chair.team,
                })
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(Refusal::NotReady)?;
        table.state = TableState::Starting;
        table.starting = Some(asker);
        out.push(Effect::Say(
            table.id,
            ToTable::Start(Box::new(Start {
                game: table.id,
                chairs,
                setup: table.setup.clone(),
            })),
        ));
        Ok(())
    }

    /// Lets the house play on for somebody who is not there.
    pub fn let_house_play(
        &mut self,
        (table, at): (Uuid, u8),
        connected: bool,
        out: &mut Vec<Effect>,
    ) -> Result<(), Refusal> {
        let table = self.find(table)?;
        let chair = table.chairs.get(usize::from(at)).ok_or(Refusal::NoChair)?;
        if !chair.is_person() {
            return Err(Refusal::NotSeated);
        }
        if table.state != TableState::Playing || chair.stand_in || connected {
            return Err(Refusal::NotNow);
        }
        table.stand_in(at, out);
        Ok(())
    }

    /// Opens a table again whose game is over, with another engine.
    pub fn again(&mut self, table: Uuid, out: &mut Vec<Effect>) -> Result<(), Refusal> {
        let table = self.find(table)?;
        if !matches!(table.state, TableState::Over | TableState::Broken) {
            return Err(Refusal::NotNow);
        }
        table.state = TableState::Gathering;
        // One game, one id: the records of two are two files.
        let before = std::mem::replace(&mut table.id, Uuid::now_v7());
        out.push(Effect::NoEngine(before));
        out.push(Effect::Engine(table.id));
        // The one before took its answer along.
        table.judging = Judging::No;
        table.places.changed();
        for at in 0..table.chairs.len() {
            let chair = &mut table.chairs[at];
            chair.ready = false;
            let gone = std::mem::take(&mut chair.stand_in);
            let deck = chair.take_deck();
            let Ok(at) = u8::try_from(at) else { continue };
            if gone {
                // The new engine never heard of what this chair had.
                let chair = &mut table.chairs[usize::from(at)];
                *chair = Chair::empty(chair.team);
            } else if let Some(deck) = deck {
                table.read_deck(at, deck, None, out)?;
            }
        }
        Ok(())
    }
}

impl Table {
    /// The table is another one than people said ready to.
    fn changed(&mut self, lead: u32, out: &mut Vec<Effect>) {
        self.nobody_is_ready();
        self.places.changed();
        self.judge(lead, out);
    }
}
