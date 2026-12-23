//! Every line tried on a copy of the room, in the order the room takes them.

use super::lines::{Reason, State, What};
use super::proposal::{Proposal, game_of};
use super::route::{Goal, route};
use super::seats::{reseat, seats, spread};
use super::table::{Chair, Kind, LEVEL, Press, Table};
use crate::assistant::TableLoops;
use crate::assistant::steps::{Cannot, GameKind, MAX_START_CARDS, Step};
use baylee_core::preset::{LoopPolicy, RoomSeatSetup, TableFormat, two_headed_giant_teams};
use baylee_protocol::names::GroupNameFault;

const fn policy(loops: TableLoops) -> LoopPolicy {
    match loops {
        TableLoops::Off => LoopPolicy::Off,
        TableLoops::Break => LoopPolicy::RunOnceThenBreak,
        TableLoops::Draw => LoopPolicy::CompRulesDraw,
    }
}

impl Proposal {
    /// Works out every line's state and the way there.
    pub(super) fn judge(&mut self) {
        let mut goal = Goal::stay(self.base.clone());
        let mut order: Vec<usize> = (0..self.lines.len()).collect();
        order.sort_by_key(|&at| self.rank(&self.lines[at].what));
        for at in order {
            let what = self.lines[at].what.clone();
            let mut tried = goal.clone();
            let state = self.try_line(&what, &mut tried);
            if state == State::Can && self.lines[at].on {
                goal = tried;
            }
            self.lines[at].state = state;
        }
        let found = route(&self.base, &goal);
        if found.is_none() {
            for line in self.lines.iter_mut().filter(|line| line.on) {
                if line.state == State::Can {
                    line.state = State::No(Reason::NoWay);
                }
            }
            goal = Goal::stay(self.base.clone());
        }
        self.presses = found.unwrap_or_default();
        self.goal = goal;
    }

    fn try_line(&self, what: &What, goal: &mut Goal) -> State {
        match self.attempt(what, goal) {
            Ok(true) => State::Can,
            Ok(false) => State::Already,
            Err(reason) => State::No(reason),
        }
    }

    /// Changes `goal` as `what` says; false where it is so already.
    #[allow(clippy::too_many_lines)] // one arm for each line there is
    fn attempt(&self, what: &What, goal: &mut Goal) -> Result<bool, Reason> {
        let table = &mut goal.table;
        let seat_of = |table: &Table, who: u8| {
            table.seat_of(who).ok_or(if who < self.seats {
                Reason::Gone
            } else {
                Reason::NoSeat
            })
        };
        match what {
            What::Seats(order) => {
                if order.iter().any(|who| table.seat_of(*who).is_none()) {
                    let gone = |who: &u8| *who < self.seats && table.seat_of(*who).is_none();
                    return Err(if order.iter().any(gone) {
                        Reason::Gone
                    } else {
                        Reason::NoSeat
                    });
                }
                seats(table, order)
            }
            What::Spread => spread(table),
            What::Team { who, team } => {
                let seat = seat_of(table, *who)?;
                if table.chairs[usize::from(seat)].team == *team {
                    return Ok(false);
                }
                table
                    .press(&Press::Team { seat, team: *team })
                    .map(|()| true)
                    .ok_or(Reason::NoTeam)
            }
            What::Fix { who, fixed } => {
                let seat = seat_of(table, *who)?;
                match table.chairs[usize::from(seat)].kind {
                    Kind::Nobody => return Err(Reason::NobodyThere),
                    Kind::Model => return Err(Reason::ModelStays),
                    Kind::Person | Kind::House => {}
                }
                let places = table.places.as_mut().ok_or(Reason::NoMoves)?;
                if places.pinned(seat) == *fixed {
                    return Ok(false);
                }
                places.locked ^= 1 << seat;
                Ok(true)
            }
            What::Chairs(count) => chairs(table, *count),
            What::Game(game) => play(table, *game),
            What::Life(life) => {
                if table.setup.two_headed_giant && !matches!(life, 30 | 60) {
                    return Err(Reason::GiantLife);
                }
                Ok(change(&mut table.setup.starting_life, i32::from(*life)))
            }
            What::Mulligans(count) => Ok(change(&mut table.setup.free_mulligans, *count)),
            What::Loops(loops) => Ok(change(&mut table.setup.loop_policy, Some(policy(*loops)))),
            What::Start {
                who,
                life,
                cards,
                unknown,
            } => {
                let seat = seat_of(table, *who)?;
                if *unknown {
                    return Err(Reason::UnknownCard);
                }
                if life.is_some() && table.setup.two_headed_giant {
                    return Err(Reason::GiantLife);
                }
                let start = &mut table.setup.seats[usize::from(seat)];
                if start.permanents.len() + cards.len() > MAX_START_CARDS {
                    return Err(Reason::TooManyCards);
                }
                start.permanents.extend_from_slice(cards);
                let new = life.is_some_and(|life| change(&mut start.life, Some(i32::from(life))));
                Ok(new || !cards.is_empty())
            }
            What::ClearStart { who } => {
                let seat = seat_of(table, *who)?;
                Ok(change(
                    &mut table.setup.seats[usize::from(seat)],
                    RoomSeatSetup::default(),
                ))
            }
            What::CopyStart { who, from } => {
                let (seat, from) = (seat_of(table, *who)?, seat_of(table, *from)?);
                let start = table.setup.seats[usize::from(from)].clone();
                Ok(change(&mut table.setup.seats[usize::from(seat)], start))
            }
            What::Name(name) => {
                if !crate::assistant::one_line(name, 60)
                    || baylee_protocol::names::group_name(name) == Err(GroupNameFault::Invisible)
                {
                    return Err(Reason::BadName);
                }
                Ok(change(&mut table.name, name.clone()))
            }
            What::TeamName { team, name } => {
                if !table.chairs.iter().any(|chair| chair.team == *team) {
                    return Err(Reason::NoTeam);
                }
                let before = table.labels.get(*team).map(str::to_owned);
                table
                    .press(&Press::TeamName {
                        team: *team,
                        name: name.clone().unwrap_or_default(),
                    })
                    .ok_or(Reason::BadName)?;
                Ok(table.labels.get(*team) != before.as_deref())
            }
            What::BanList(list) => {
                if let Some(list) = list
                    && !self.facts.lists.iter().any(|known| known.id == list.id)
                {
                    return Err(Reason::Asked(Cannot::Unclear));
                }
                let listed = list.as_ref().map(|list| list.listed.clone());
                if !change(&mut table.list, listed) {
                    return Ok(false);
                }
                goal.list = Some(list.clone());
                Ok(true)
            }
            What::Remove { who, player } => {
                let seat = seat_of(table, *who)?;
                if table.local {
                    return Err(Reason::Local);
                }
                let chair = &table.chairs[usize::from(seat)];
                if chair.you {
                    return Err(Reason::Asked(Cannot::Leave));
                }
                match chair.kind {
                    Kind::Person if chair.name == *player => {}
                    Kind::Nobody => return Err(Reason::NobodyThere),
                    _ => return Err(Reason::Gone),
                }
                if !chair.removable {
                    return Err(Reason::OldServer);
                }
                table
                    .press(&Press::Remove {
                        seat,
                        player: player.clone(),
                    })
                    .ok_or(Reason::NoWay)?;
                goal.removed.push((*who, player.clone()));
                Ok(true)
            }
            What::Open { who } => {
                let seat = seat_of(table, *who)?;
                let chair = &table.chairs[usize::from(seat)];
                match chair.kind {
                    _ if chair.paired => Err(Reason::Asked(Cannot::OwnModel)),
                    Kind::Person => Err(Reason::Asked(Cannot::RemovePlayer)),
                    Kind::Nobody => Ok(false),
                    Kind::House | Kind::Model => table
                        .press(&Press::Open { seat })
                        .map(|()| true)
                        .ok_or(Reason::Local),
                }
            }
            What::House { who, level } => {
                let seat = seat_of(table, *who)?;
                let chair = &table.chairs[usize::from(seat)];
                let level = match (chair.kind, level) {
                    _ if chair.paired => return Err(Reason::Asked(Cannot::OwnModel)),
                    (Kind::Person, _) => return Err(Reason::Taken),
                    (Kind::House, None) => return Ok(false),
                    (Kind::House, Some(level)) if chair.level.as_deref() == Some(*level) => {
                        return Ok(false);
                    }
                    (_, level) => level.unwrap_or(LEVEL),
                };
                table
                    .press(&Press::House { seat, level })
                    .map(|()| true)
                    .ok_or(Reason::NoWay)
            }
            What::Model { who, model } => {
                let seat = seat_of(table, *who)?;
                if table.local {
                    return Err(Reason::Local);
                }
                match &table.chairs[usize::from(seat)] {
                    chair if chair.paired => return Err(Reason::Asked(Cannot::OwnModel)),
                    chair if chair.kind == Kind::Person => return Err(Reason::Taken),
                    _ => {}
                }
                let Some((id, _)) = model else {
                    return Err(if self.facts.models.is_empty() {
                        Reason::NoModel
                    } else {
                        Reason::WhichModel
                    });
                };
                if table.chairs[usize::from(seat)].kind != Kind::Nobody {
                    table.press(&Press::Open { seat }).ok_or(Reason::NoWay)?;
                }
                table
                    .press(&Press::Model {
                        seat,
                        profile: id.clone(),
                    })
                    .ok_or(Reason::NoWay)?;
                goal.models.push((*who, id.clone()));
                Ok(true)
            }
            What::Decks { who, decks } => self.decks(table, *who, decks),
            What::Host { who } => {
                let seat = seat_of(table, *who)?;
                let next = &table.chairs[usize::from(seat)];
                if table.local {
                    return Err(Reason::Local);
                }
                if next.kind != Kind::Person {
                    return Err(Reason::NotAPerson);
                }
                if next.host {
                    return Ok(false);
                }
                goal.host = Some(*who);
                Ok(true)
            }
            What::Invite => {
                if table.local {
                    return Err(Reason::Local);
                }
                goal.invite = true;
                Ok(true)
            }
            // With a deck a host counts as ready, and says so by starting.
            What::Ready(ready) => {
                let deck = table.chairs.iter().any(|chair| chair.you && chair.deck);
                match (ready, deck) {
                    (true, true) => Ok(false),
                    (true, false) => Err(Reason::NoDeck),
                    (false, _) => Err(Reason::HostStarts),
                }
            }
            What::Begin => self.begin(goal),
            What::Cannot(what) => Err(Reason::Asked(*what)),
        }
    }

    fn decks(
        &self,
        table: &mut Table,
        who: u8,
        decks: &[(String, String)],
    ) -> Result<bool, Reason> {
        let seat = table.seat_of(who).ok_or(if who < self.seats {
            Reason::Gone
        } else {
            Reason::NoSeat
        })?;
        let held = table.held().map(str::to_owned);
        let chair = &mut table.chairs[usize::from(seat)];
        if chair.kind == Kind::Person && !chair.you {
            return Err(Reason::Asked(Cannot::PlayerDeck));
        }
        for (id, name) in decks {
            let deck = self.facts.decks.iter().find(|deck| deck.id == *id);
            let deck = deck.ok_or(Reason::NoDeck)?;
            if !deck.fits(chair.you, held.as_deref()) {
                return Err(Reason::DeckRefused(name.clone()));
            }
            if chair.you {
                table.played.clone_from(&deck.format);
            }
            if self.facts.most <= 1 && !deck.own {
                return Err(Reason::OldServer);
            }
        }
        if decks.len() > self.facts.most.max(1) && !chair.you {
            return Err(Reason::TooManyDecks);
        }
        if chair.you && decks.len() != 1 {
            return Err(if decks.is_empty() {
                Reason::NoDeck
            } else {
                Reason::OneDeck
            });
        }
        let asked = self.steps.iter().any(|step| {
            matches!(step, Step::Decks { seats, named, fitting }
                if seats.contains(&(who + 1)) && (!named.is_empty() || *fitting > 0))
        });
        if decks.is_empty() {
            if asked {
                return Err(Reason::NoDeck);
            }
            if self.facts.most <= 1 {
                return Err(Reason::OldServer);
            }
        }
        chair.deck = true;
        let ids = decks.iter().map(|(id, _)| id.clone()).collect();
        Ok(change(&mut chair.decks, Some(ids)))
    }

    /// Whether the game could start once the rest is done. Everybody but the
    /// host has to say so again after a change, so with other people in the
    /// room the start waits for them.
    fn begin(&self, goal: &mut Goal) -> Result<bool, Reason> {
        let table = &goal.table;
        if table.chairs.iter().any(|chair| chair.kind == Kind::Nobody) {
            return Err(Reason::FreeSeats);
        }
        let teams = || table.chairs.iter().map(|c| (c.team > 0).then_some(c.team));
        let first = table.chairs.first().map_or(0, |chair| chair.team);
        if table.setup.two_headed_giant && !two_headed_giant_teams(teams())
            || first > 0 && table.chairs.iter().all(|chair| chair.team == first)
        {
            return Err(Reason::OneSide);
        }
        let unsettled = unsettles(&self.base, table);
        let others = |chair: &&Chair| chair.kind == Kind::Person && !chair.you;
        if table
            .chairs
            .iter()
            .filter(others)
            .any(|chair| unsettled || !chair.ready)
            || goal.host.is_some()
        {
            return Err(Reason::NotReady);
        }
        let me = table.chairs.iter().find(|chair| chair.you);
        if !me.is_some_and(|me| me.deck) {
            return Err(Reason::NoDeck);
        }
        goal.begin = true;
        Ok(true)
    }
}

/// Whether what changed takes back everybody's word that they are ready.
fn unsettles(before: &Table, after: &Table) -> bool {
    before.setup != after.setup
        || before.list != after.list
        || before.chairs.len() != after.chairs.len()
        || before
            .chairs
            .iter()
            .zip(&after.chairs)
            .any(|(a, b)| (a.who, a.kind, a.team, &a.level) != (b.who, b.kind, b.team, &b.level))
}

impl Proposal {
    /// The order lines are worked out in: chairs before those who sit on them,
    /// rules that reset teams before the teams, and the host's deck, which says
    /// the table's format, before the AIs'.
    fn rank(&self, what: &What) -> u8 {
        let chairs = &self.base.chairs;
        match what {
            What::Game(GameKind::TwoHeadedGiant) => 5,
            What::Game(_) => 0,
            What::Chairs(count) if usize::from(*count) > chairs.len() => 1,
            What::Remove { .. } => 1,
            What::Decks { who, .. } if chairs.iter().any(|c| c.who == *who && c.you) => 13,
            What::Open { .. } | What::House { .. } | What::Model { .. } => 2,
            What::Seats(_) => 3,
            What::Chairs(_) => 4,
            What::Life(_) | What::Mulligans(_) | What::Loops(_) => 6,
            What::Team { .. } => 7,
            What::Spread => 8,
            What::Fix { .. } => 9,
            What::ClearStart { .. } => 10,
            What::Start { .. } => 11,
            What::CopyStart { .. } => 12,
            What::Name(_) | What::TeamName { .. } | What::BanList(_) | What::Decks { .. } => 14,
            What::Invite => 15,
            What::Ready(_) => 16,
            What::Host { .. } => 17,
            What::Begin => 18,
            What::Cannot(_) => 19,
        }
    }
}

fn change<T: PartialEq>(place: &mut T, value: T) -> bool {
    let new = *place != value;
    *place = value;
    new
}

fn chairs(table: &mut Table, count: u8) -> Result<bool, Reason> {
    let count = usize::from(count);
    if count == table.chairs.len() {
        return Ok(false);
    }
    if table.setup.two_headed_giant && count != 4 {
        return Err(Reason::GiantSeats);
    }
    // Whoever sits on a chair that goes takes a free one that stays, people
    // before AIs.
    let mut going: Vec<usize> = (count..table.chairs.len())
        .filter(|&at| table.chairs[at].kind != Kind::Nobody)
        .collect();
    going.sort_by_key(|&at| table.chairs[at].kind != Kind::Person);
    for at in going {
        let free = (0..count).find(|&to| table.chairs[to].kind == Kind::Nobody);
        match free {
            Some(to) if table.places.is_some() && table.movable(&table.chairs[at]) => {
                let mut order: Vec<u8> = table.chairs.iter().map(|chair| chair.who).collect();
                order.swap(at, to);
                reseat(table, &order).ok_or(Reason::NoWay)?;
            }
            _ if table.chairs[at].kind == Kind::Person => return Err(Reason::PersonStays),
            _ if table.chairs[at].kind == Kind::Model => return Err(Reason::ModelStays),
            _ => {}
        }
    }
    let (name, mut setup) = (table.name.clone(), table.setup.clone());
    setup.seats.resize_with(count, RoomSeatSetup::default);
    table
        .press(&Press::Configure {
            chairs: count,
            name,
            setup: Box::new(setup),
        })
        .map(|()| true)
        .ok_or(Reason::NoWay)
}

/// The life a game starts with where the words name none.
#[must_use]
pub fn life_of(table: &Table, game: GameKind) -> i32 {
    match game {
        GameKind::Commander => 40,
        GameKind::Duel => 20,
        GameKind::TwoHeadedGiant => 30,
        GameKind::Mixed if table.setup.two_headed_giant => 40,
        GameKind::Mixed => table.setup.starting_life,
    }
}

fn play(table: &mut Table, game: GameKind) -> Result<bool, Reason> {
    if game_of(table) == game {
        return Ok(false);
    }
    let giant = game == GameKind::TwoHeadedGiant;
    let mut setup = table.setup.clone();
    if giant && table.chairs.len() != 4 {
        chairs(table, 4).map_err(|_| Reason::GiantSeats)?;
        setup = table.setup.clone();
    }
    setup.starting_life = life_of(table, game);
    setup.two_headed_giant = giant;
    setup.format = if game == GameKind::Mixed {
        TableFormat::Mixed
    } else {
        TableFormat::Host
    };
    if giant {
        for seat in &mut setup.seats {
            seat.life = None;
        }
    }
    let (count, name) = (table.chairs.len(), table.name.clone());
    table
        .press(&Press::Configure {
            chairs: count,
            name,
            setup: Box::new(setup),
        })
        .map(|()| true)
        .ok_or(Reason::NoWay)
}
