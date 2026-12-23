//! From the room as it is to the room as it should be, press by press.

use super::lines::{BanList, Listed};
use super::table::{Kind, LEVEL, Press, Table};
use baylee_core::preset::{AIProfile, RoomSetup};

/// More presses than any proposal needs; a route that is longer goes round
/// in circles.
const MOST: usize = 120;

/// The room as it should be. Chairs are matched by who has them
/// ([`super::Chair::who`]).
#[derive(Clone, Debug)]
pub struct Goal {
    /// People, teams, fixed seats, rules, starts, names and decks.
    pub table: Table,
    /// Players who are removed, with their whole names.
    pub removed: Vec<(u8, String)>,
    /// Chairs the gateway's models are asked for, by who has them now.
    pub models: Vec<(u8, String)>,
    /// The ban list, where it is to change.
    pub list: Option<Option<BanList>>,
    /// Copy the invitation.
    pub invite: bool,
    /// Give the room to whoever this is.
    pub host: Option<u8>,
    /// Start the game.
    pub begin: bool,
}

impl Goal {
    /// The room as it is, nothing asked.
    #[must_use]
    pub const fn stay(table: Table) -> Self {
        Self {
            table,
            removed: Vec::new(),
            models: Vec::new(),
            list: None,
            invite: false,
            host: None,
            begin: false,
        }
    }
}

struct Way {
    table: Table,
    presses: Presses,
}

impl Way {
    fn press(&mut self, press: Press) -> Option<()> {
        if self.presses.len() >= MOST {
            return None;
        }
        self.table.press(&press)?;
        self.presses.push((press, self.table.clone()));
        Some(())
    }

    fn configure(&mut self, chairs: usize, name: &str, setup: &RoomSetup) -> Option<()> {
        if self.table.chairs.len() == chairs
            && self.table.name == name
            && self.table.setup == *setup
        {
            return Some(());
        }
        self.press(Press::Configure {
            chairs,
            name: name.to_owned(),
            setup: Box::new(setup.clone()),
        })
    }

    /// More chairs come first, because somebody may have to sit on them. The
    /// rest of the rules waits until everybody sits, so nothing is asked
    /// about starting positions on the way.
    fn grow(&mut self, goal: &Table) -> Option<()> {
        let chairs = goal.chairs.len();
        if chairs <= self.table.chairs.len() {
            return Some(());
        }
        let mut setup = self.table.setup.clone();
        setup.seats.resize_with(chairs, Default::default);
        let name = self.table.name.clone();
        if setup.validate(chairs).is_ok() {
            return self.configure(chairs, &name, &setup);
        }
        self.configure(chairs, &goal.name, &goal.setup)
    }

    /// Players the host removes go, and AIs come and go, before anybody
    /// moves: a model cannot be moved, and a chair somebody leaves can be
    /// taken.
    fn staff(&mut self, goal: &Goal) -> Option<()> {
        // While they still sit where the host saw them.
        for (who, player) in &goal.removed {
            self.press(Press::Remove {
                seat: self.table.seat_of(*who)?,
                player: player.clone(),
            })?;
        }
        // A chair that goes with a room that shrinks is swapped for one that
        // stays, and a model on it lets nobody sit there.
        for seat in 0..u8::try_from(goal.table.chairs.len()).ok()? {
            let chair = self.table.chair(seat)?;
            if chair.kind == Kind::Model && goal.table.seat_of(chair.who).is_none() {
                self.press(Press::Open { seat })?;
            }
        }
        for next in &goal.table.chairs {
            let Some(seat) = self.table.seat_of(next.who) else {
                continue;
            };
            let now = self.table.chair(seat)?.clone();
            let asked = goal.models.iter().any(|(who, _)| *who == next.who);
            match (now.kind, next.kind) {
                _ if asked => {
                    if now.kind != Kind::Nobody {
                        self.press(Press::Open { seat })?;
                    }
                }
                (Kind::House, Kind::House) if now.level == next.level => {}
                (Kind::Nobody, Kind::Nobody)
                | (Kind::Person, Kind::Person)
                | (Kind::Model, Kind::Model) => {}
                (Kind::House | Kind::Model, Kind::Nobody) => self.press(Press::Open { seat })?,
                (Kind::House | Kind::Model | Kind::Nobody, Kind::House) => {
                    if now.kind == Kind::Model {
                        self.press(Press::Open { seat })?;
                    }
                    let level = next.level.as_deref().unwrap_or(LEVEL);
                    let (level, _) = AIProfile::NAMED.iter().find(|(key, _)| *key == level)?;
                    self.press(Press::House { seat, level })?;
                }
                _ => return None,
            }
        }
        Some(())
    }

    fn unfix(&mut self, seat: u8) -> Option<()> {
        if self.table.pinned(seat) {
            self.press(Press::Fix { seat, fixed: false })?;
        }
        Some(())
    }

    /// Everybody to their seat. An exchange puts one of the two where they
    /// belong for good, so there are fewer of them than seats.
    fn seat(&mut self, goal: &Table) -> Option<()> {
        loop {
            let wrong = goal.chairs.iter().enumerate().find_map(|(to, next)| {
                let from = self.table.seat_of(next.who)?;
                let to = u8::try_from(to).ok()?;
                (next.kind != Kind::Nobody && from != to).then_some((from, to))
            });
            let Some((from, to)) = wrong else {
                return Some(());
            };
            for seat in [from, to] {
                let open = self.table.places.as_ref()?.offers.iter().copied();
                for offer in open.filter(|o| o.involves(seat)).collect::<Vec<_>>() {
                    self.press(Press::Cancel {
                        from: offer.from,
                        to: offer.to,
                    })?;
                }
                self.unfix(seat)?;
            }
            self.press(Press::Place { from, to })?;
            let asks = |table: &Table| {
                table.places.as_ref().is_some_and(|places| {
                    places
                        .offers
                        .iter()
                        .any(|o| (o.from, o.to, o.setup) == (from, to, true))
                })
            };
            if asks(&self.table) {
                self.press(Press::Follow { from, to })?;
            }
        }
    }

    fn sides(&mut self, goal: &Table) -> Option<()> {
        for (at, next) in goal.chairs.iter().enumerate() {
            if self.table.chairs.get(at)?.team != next.team {
                self.press(Press::Team {
                    seat: u8::try_from(at).ok()?,
                    team: next.team,
                })?;
            }
        }
        for team in 1..=8 {
            let name = goal.labels.get(team).unwrap_or_default();
            if self.table.labels.get(team).unwrap_or_default() != name
                && goal.chairs.iter().any(|chair| chair.team == team)
            {
                self.press(Press::TeamName {
                    team,
                    name: name.to_owned(),
                })?;
            }
        }
        Some(())
    }

    fn fix(&mut self, goal: &Table) -> Option<()> {
        for seat in 0..u8::try_from(goal.chairs.len()).ok()? {
            let fixed = goal.pinned(seat);
            let free = matches!(self.table.chair(seat)?.kind, Kind::Nobody | Kind::Model);
            if self.table.pinned(seat) != fixed && !free {
                self.press(Press::Fix { seat, fixed })?;
            }
        }
        Some(())
    }

    fn decks(&mut self, goal: &Goal) -> Option<()> {
        // The host's first: the table is held to its format.
        for own in [true, false] {
            for next in goal.table.chairs.iter().filter(|next| next.you == own) {
                // One empty chair stands for another here: which of them went
                // with a room that shrank is not looked for.
                let Some(decks) = &next.decks else {
                    continue;
                };
                let seat = self.table.seat_of(next.who)?;
                if self.table.chair(seat)?.decks.as_ref() != Some(decks) {
                    self.press(Press::Decks {
                        seat,
                        decks: decks.clone(),
                        format: if own {
                            goal.table.played.clone()
                        } else {
                            String::new()
                        },
                    })?;
                }
            }
        }
        for (who, profile) in &goal.models {
            self.press(Press::Model {
                seat: self.table.seat_of(*who)?,
                profile: profile.clone(),
            })?;
        }
        Some(())
    }
}

/// The presses that turn `now` into `goal`, each with the room it leaves.
/// None where the room cannot be brought there.
#[must_use]
pub fn route(now: &Table, goal: &Goal) -> Option<Presses> {
    let mut way = Way {
        table: now.clone(),
        presses: Vec::new(),
    };
    let to = &goal.table;
    way.grow(to)?;
    way.staff(goal)?;
    way.seat(to)?;
    way.configure(to.chairs.len(), &to.name, &to.setup)?;
    if let Some(list) = &goal.list {
        way.press(Press::BanList { list: list.clone() })?;
    }
    way.sides(to)?;
    way.decks(goal)?;
    // A fixed seat is let go when its chair changes hands, so this is last.
    way.fix(to)?;
    if goal.invite {
        way.press(Press::Invite)?;
    }
    if let Some(who) = goal.host {
        way.press(Press::Host {
            seat: way.table.seat_of(who)?,
        })?;
    } else if goal.begin {
        way.press(Press::Begin)?;
    }
    Some(way.presses)
}

/// What a press cannot take back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stay {
    /// A player the host has removed.
    Player,
    /// A model that has left its chair.
    Model,
    /// Decks this client never knew.
    Decks,
    /// The host's own deck, which this client could not tell or which was
    /// their first.
    OwnDeck,
    /// A ban list this client cannot name.
    BanList,
    /// Who had said they are ready.
    Ready,
}

/// Presses, each with the room it leaves.
pub type Presses = Vec<(Press, Table)>;

/// The presses that bring back `before` from `now`, and what they leave as it
/// is. `list` finds a ban list as a listing says it.
#[must_use]
pub fn undo(
    now: &Table,
    before: &Table,
    list: impl Fn(&Listed) -> Option<BanList>,
) -> Option<(Presses, Vec<Stay>)> {
    let mut goal = Goal::stay(before.clone());
    let mut stay = Vec::new();
    let mut added = now.next_who();
    for (seat, chair) in goal.table.chairs.iter_mut().enumerate() {
        let present = now.chairs.iter().find(|c| c.who == chair.who);
        // The host's word brings neither back: their chair is free again.
        for (kind, gone) in [(Kind::Person, Stay::Player), (Kind::Model, Stay::Model)] {
            if chair.kind == kind && present.is_none_or(|present| present.kind != kind) {
                if chair.you {
                    return None;
                }
                chair.kind = Kind::Nobody;
                if kind == Kind::Person {
                    chair.name.clear();
                    chair.deck = false;
                    // Nobody is left whose seat it would be.
                    if let Some(places) = &mut goal.table.places {
                        places.vacate(seat);
                    }
                }
                stay.push(gone);
            }
        }
        let Some(present) = present else {
            // A chair that was taken away comes back as an added one.
            chair.who = added;
            added += 1;
            continue;
        };
        if chair.you {
            if chair.decks.is_none() && present.decks.is_some() {
                stay.push(Stay::OwnDeck);
            }
        } else if chair.kind == Kind::House || chair.kind == Kind::Nobody {
            if chair.decks.is_none() && present.decks.is_some() && chair.deck {
                stay.push(Stay::Decks);
            }
        } else {
            chair.decks = None;
        }
        if chair.kind == Kind::Person && !chair.you && chair.ready && !present.ready {
            stay.push(Stay::Ready);
        }
    }
    if now.list != before.list {
        match &before.list {
            None => goal.list = Some(None),
            Some(listed) => match list(listed) {
                Some(list) => goal.list = Some(Some(list)),
                None => stay.push(Stay::BanList),
            },
        }
    }
    stay.sort_unstable();
    stay.dedup();
    Some((route(now, &goal)?, stay))
}
