//! The steps of an answer as lines a host reads: what each would change in
//! this room, whether it can, and why not.

use super::route::{Goal, route};
use super::table::{Kind, LEVEL, Press, Table};
use super::words::Names;
use crate::assistant::TableLoops;
use crate::assistant::steps::{
    Cannot, Earlier, Fate, GameKind, MAX_EARLIER, MAX_START_CARDS, Past, Step, Steps,
};
use baylee_core::preset::{
    AIProfile, LoopPolicy, RoomSeatSetup, TableFormat, two_headed_giant_teams,
};
use baylee_protocol::names::GroupNameFault;
use std::collections::BTreeMap;

/// One of each basic land.
const LANDS: [&str; 5] = ["Forest", "Island", "Mountain", "Plains", "Swamp"];

/// A deck the host may give.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offered {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Whether it is one of the host's own.
    pub own: bool,
    /// Whether an AI may play it here: at the table as it is, and at one
    /// that takes every format.
    pub fits: [bool; 2],
}

/// What this client knows beside the room.
#[derive(Clone, Debug, Default)]
pub struct Facts {
    /// The host's decks and the server's.
    pub decks: Vec<Offered>,
    /// The ban lists by id and by the name a listing gives them.
    pub lists: Vec<(String, String)>,
    /// The gateway's models that can be asked for now, by id and name.
    pub models: Vec<(String, String)>,
    /// Card names of an answer as this client's cards spell them.
    pub cards: BTreeMap<String, String>,
    /// Whether the server draws an AI's deck from several.
    pub several: bool,
    /// What the client's own choice among decks starts from.
    pub seed: u64,
}

/// Under what a line stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    /// Seats and teams.
    Seats,
    /// AIs and decks.
    Players,
    /// The room's rules and what chairs start with.
    Rules,
    /// Name, ban list, invitation, host and start.
    Room,
}

/// One change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    /// Who sits where: who has each seat afterwards.
    Seats(Vec<u8>),
    /// The teams by turns around the table.
    Spread,
    /// Somebody's team, 0 for none.
    Team {
        /// Who.
        who: u8,
        /// The team.
        team: u8,
    },
    /// Hold somebody to their seat, or let them go.
    Fix {
        /// Who.
        who: u8,
        /// Hold or let go.
        fixed: bool,
    },
    /// How many chairs.
    Chairs(u8),
    /// What is played.
    Game(GameKind),
    /// Starting life.
    Life(u16),
    /// Free mulligans.
    Mulligans(u8),
    /// Endless loops.
    Loops(TableLoops),
    /// What somebody starts with beside the rules.
    Start {
        /// Who.
        who: u8,
        /// Their own life.
        life: Option<u16>,
        /// Permanents, one entry a copy.
        cards: Vec<String>,
        /// A name this client knows no card for.
        unknown: Option<String>,
    },
    /// They start as the rules say.
    ClearStart {
        /// Who.
        who: u8,
    },
    /// They start as another does.
    CopyStart {
        /// Who.
        who: u8,
        /// The other.
        from: u8,
    },
    /// The room's name.
    Name(String),
    /// A team's name; none for its number.
    TeamName {
        /// Which.
        team: u8,
        /// It.
        name: Option<String>,
    },
    /// The ban list by id and name, or none.
    BanList(Option<(String, String)>),
    /// The house AI, at a level where one is named.
    House {
        /// Where: who has the chair now.
        who: u8,
        /// The level's key.
        level: Option<&'static str>,
    },
    /// A model of the gateway's by id and name.
    Model {
        /// Where: who has the chair now.
        who: u8,
        /// Which, where one can be told.
        model: Option<(String, String)>,
    },
    /// An AI leaves.
    Open {
        /// Which.
        who: u8,
    },
    /// Somebody's decks by id and name; none is what an AI plays by itself.
    Decks {
        /// Whose.
        who: u8,
        /// Them.
        decks: Vec<(String, String)>,
    },
    /// Another host.
    Host {
        /// Who.
        who: u8,
    },
    /// Copy the invitation.
    Invite,
    /// The host's own readiness.
    Ready(bool),
    /// Start the game.
    Begin,
    /// What the words asked for and no step can do.
    Cannot(Cannot),
}

/// Why a line cannot be done in this room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The room has no such control ([`Cannot`]).
    Asked(Cannot),
    /// There is no such seat.
    NoSeat,
    /// A person sits there.
    Taken,
    /// Nobody sits there.
    NobodyThere,
    /// A model stays on its seat.
    ModelStays,
    /// This room does not move people.
    NoMoves,
    /// There are no two teams.
    NoTeams,
    /// A person would lose their chair.
    PersonStays,
    /// Two-Headed Giant has four seats.
    GiantSeats,
    /// Two-Headed Giant starts at 30 or 60 life, the same for everybody.
    GiantLife,
    /// No card of this name.
    UnknownCard(String),
    /// More permanents than a chair starts with.
    TooManyCards,
    /// No deck that fits.
    NoDeck,
    /// This deck does not fit the room.
    DeckRefused(String),
    /// The host's own chair takes one deck.
    OneDeck,
    /// The server is older than this question.
    OldServer,
    /// Several models are offered and none was named.
    WhichModel,
    /// No model is offered.
    NoModel,
    /// Not a name a room or team can have.
    BadName,
    /// No team of this number.
    NoTeam,
    /// Only a person can have the room.
    NotAPerson,
    /// Only a room on a server has this.
    Local,
    /// Somebody still has to say they are ready.
    NotReady,
    /// A seat is still free.
    FreeSeats,
    /// Everybody would be on one side.
    OneSide,
    /// The room gives no way there.
    NoWay,
}

/// How a line stands in the room as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// It can be done.
    Can,
    /// It is so already.
    Already,
    /// It cannot be done.
    No(Reason),
}

/// One line of the proposal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// What it changes.
    pub what: What,
    /// Whether the host wants it.
    pub on: bool,
    /// How it stands.
    pub state: State,
    step: usize,
}

impl Line {
    /// Whether it will be done on Accept.
    #[must_use]
    pub fn counts(&self) -> bool {
        self.on && self.state == State::Can
    }

    /// Under what it stands.
    #[must_use]
    pub const fn group(&self) -> Group {
        match self.what {
            What::Seats(_)
            | What::Spread
            | What::Team { .. }
            | What::Fix { .. }
            | What::Chairs(_)
            | What::TeamName { .. } => Group::Seats,
            What::House { .. } | What::Model { .. } | What::Open { .. } | What::Decks { .. } => {
                Group::Players
            }
            What::Game(_)
            | What::Life(_)
            | What::Mulligans(_)
            | What::Loops(_)
            | What::Start { .. }
            | What::ClearStart { .. }
            | What::CopyStart { .. }
            | What::BanList(_) => Group::Rules,
            What::Name(_)
            | What::Host { .. }
            | What::Invite
            | What::Ready(_)
            | What::Begin
            | What::Cannot(_) => Group::Room,
        }
    }

    /// Whether the host should look twice: no press takes it back.
    #[must_use]
    pub const fn for_good(&self) -> bool {
        matches!(
            self.what,
            What::Host { .. } | What::Begin | What::Model { .. }
        )
    }
}

/// What the assistant proposes, held to the room.
#[derive(Clone, Debug)]
pub struct Proposal {
    base: Table,
    facts: Facts,
    names: Names,
    prompts: Vec<String>,
    steps: Vec<Step>,
    /// The lines in the order they are shown.
    pub lines: Vec<Line>,
    goal: Goal,
    presses: Vec<(Press, Table)>,
}

const fn policy(loops: TableLoops) -> LoopPolicy {
    match loops {
        TableLoops::Off => LoopPolicy::Off,
        TableLoops::Break => LoopPolicy::RunOnceThenBreak,
        TableLoops::Draw => LoopPolicy::CompRulesDraw,
    }
}

/// What a room plays, in the assistant's words.
#[must_use]
pub fn game_of(table: &Table) -> GameKind {
    if table.setup.two_headed_giant {
        GameKind::TwoHeadedGiant
    } else if table.setup.format == TableFormat::Mixed {
        GameKind::Mixed
    } else if table.setup.starting_life == 20 {
        GameKind::Duel
    } else {
        GameKind::Commander
    }
}

/// A small generator for which decks the client picks. A choice of decks is
/// no secret and no part of a game.
struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        let z = usize::try_from((z ^ (z >> 31)) >> 33).unwrap_or(0);
        z % n.max(1)
    }
}

impl Proposal {
    /// The lines of `steps` for the room `base`. `names` says what the
    /// numbers in the picture stood for, `prompts` the host's words that led
    /// here, oldest first.
    #[must_use]
    pub fn new(
        base: Table,
        facts: Facts,
        names: Names,
        prompts: Vec<String>,
        steps: &Steps,
    ) -> Self {
        let mut next = Self {
            goal: Goal::stay(base.clone()),
            base,
            facts,
            names,
            prompts,
            steps: steps.steps.clone(),
            lines: Vec::new(),
            presses: Vec::new(),
        };
        let mut dice = Dice(next.facts.seed);
        let mut dealt = Vec::new();
        for (at, step) in steps.steps.iter().enumerate() {
            for what in next.read(step, &mut dice, &mut dealt) {
                if next.lines.iter().any(|line| line.what == what) {
                    continue;
                }
                next.lines.push(Line {
                    what,
                    on: true,
                    state: State::Can,
                    step: at,
                });
            }
        }
        next.judge();
        // What is so already is no change; it is only said where nothing
        // else is left to say.
        if next.lines.iter().any(|line| line.state != State::Already) {
            next.lines.retain(|line| line.state != State::Already);
        }
        next.lines.sort_by_key(Line::group);
        next
    }

    /// One step as the lines it stands for.
    fn read(&self, step: &Step, dice: &mut Dice, dealt: &mut Vec<String>) -> Vec<What> {
        let who = |seat: &u8| seat.saturating_sub(1);
        let each = |seats: &[u8], line: &dyn Fn(u8) -> What| -> Vec<What> {
            seats.iter().map(|seat| line(who(seat))).collect()
        };
        match step {
            Step::Seating { order } => vec![What::Seats(order.iter().map(who).collect())],
            Step::SpreadTeams {} => vec![What::Spread],
            Step::Teams { teams } => teams
                .iter()
                .enumerate()
                .filter_map(|(at, team)| {
                    let who = u8::try_from(at).ok()?;
                    let now = self.base.chairs.get(at).map_or(0, |chair| chair.team);
                    (now != *team || self.resets_teams()).then_some(What::Team { who, team: *team })
                })
                .collect(),
            Step::Fix { seats, fixed } => each(seats, &|who| What::Fix { who, fixed: *fixed }),
            Step::Chairs { count } => vec![What::Chairs(*count)],
            Step::Rules {
                game,
                life,
                mulligans,
                loops,
            } => [
                game.map(What::Game),
                life.map(What::Life),
                mulligans.map(What::Mulligans),
                loops.map(What::Loops),
            ]
            .into_iter()
            .flatten()
            .collect(),
            Step::Start {
                seats,
                life,
                lands,
                cards,
            } => {
                let mut all: Vec<String> = Vec::new();
                if *lands {
                    all.extend(LANDS.map(str::to_owned));
                }
                let mut unknown = None;
                for name in cards {
                    match self.facts.cards.get(name) {
                        Some(card) => all.push(card.clone()),
                        None => unknown = unknown.or_else(|| Some(name.clone())),
                    }
                }
                each(seats, &|who| What::Start {
                    who,
                    life: *life,
                    cards: all.clone(),
                    unknown: unknown.clone(),
                })
            }
            Step::ClearStart { seats } => each(seats, &|who| What::ClearStart { who }),
            Step::CopyStart { seats, from } => {
                let from = who(from);
                each(seats, &|who| What::CopyStart { who, from })
            }
            Step::Name { name } => vec![What::Name(name.trim().to_owned())],
            Step::TeamName { team, name } => vec![What::TeamName {
                team: *team,
                name: name.clone(),
            }],
            Step::BanList { list } => vec![What::BanList(list.and_then(|at| {
                let id = self.names.lists.get(usize::from(at).checked_sub(1)?)?;
                self.facts
                    .lists
                    .iter()
                    .find(|(list, _)| list == id)
                    .cloned()
            }))],
            Step::House { seats, level } => {
                let level = level.and_then(|at| {
                    let at = usize::from(at).checked_sub(1)?;
                    AIProfile::NAMED.get(at).map(|(key, _)| *key)
                });
                each(seats, &|who| What::House { who, level })
            }
            Step::Model { seat, model } => {
                let model = match model {
                    Some(at) => usize::from(*at)
                        .checked_sub(1)
                        .and_then(|at| self.names.models.get(at))
                        .and_then(|id| self.facts.models.iter().find(|(model, _)| model == id)),
                    None if self.facts.models.len() == 1 => self.facts.models.first(),
                    None => None,
                };
                vec![What::Model {
                    who: who(seat),
                    model: model.cloned(),
                }]
            }
            Step::Open { seats } => each(seats, &|who| What::Open { who }),
            Step::Decks {
                seats,
                named,
                fitting,
            } => seats
                .iter()
                .map(|seat| What::Decks {
                    who: who(seat),
                    decks: self.deal(who(seat), named, *fitting, dice, dealt),
                })
                .collect(),
            Step::Host { seat } => vec![What::Host { who: who(seat) }],
            Step::Invite {} => vec![What::Invite],
            Step::Ready { ready } => vec![What::Ready(*ready)],
            Step::Begin {} => vec![What::Begin],
            Step::Cannot { what } => vec![What::Cannot(*what)],
        }
    }

    /// Whether the room's rules change in a way that takes everybody off
    /// their team, so that a team is news even to those who have it.
    fn resets_teams(&self) -> bool {
        self.steps.iter().any(|step| {
            matches!(step, Step::Rules { game: Some(game), .. }
                if (*game == GameKind::TwoHeadedGiant) != self.base.setup.two_headed_giant)
        })
    }

    /// Which of [`Offered::fits`] holds once the steps are done.
    fn takes(&self) -> usize {
        let game = self.steps.iter().find_map(|step| match step {
            Step::Rules { game, .. } => *game,
            _ => None,
        });
        usize::from(game.unwrap_or_else(|| game_of(&self.base)) == GameKind::Mixed)
    }

    /// The decks a step names, and as many more that fit, the ones nobody
    /// here has yet first.
    fn deal(
        &self,
        who: u8,
        named: &[u8],
        fitting: u8,
        dice: &mut Dice,
        dealt: &mut Vec<String>,
    ) -> Vec<(String, String)> {
        let own = self
            .base
            .chairs
            .get(usize::from(who))
            .is_some_and(|c| c.you);
        let takes = self.takes();
        let mut decks: Vec<(String, String)> = named
            .iter()
            .filter_map(|at| {
                let id = self.names.decks.get(usize::from(*at).checked_sub(1)?)?;
                let deck = self.facts.decks.iter().find(|deck| deck.id == *id)?;
                Some((deck.id.clone(), deck.name.clone()))
            })
            .collect();
        for _ in 0..fitting {
            let free: Vec<&Offered> = self
                .facts
                .decks
                .iter()
                .filter(|deck| deck.fits[takes] && (deck.own || !own))
                .filter(|deck| !decks.iter().any(|(id, _)| *id == deck.id))
                .collect();
            let fresh: Vec<&&Offered> = free
                .iter()
                .filter(|deck| !dealt.contains(&deck.id))
                .collect();
            let pick = if fresh.is_empty() {
                free.get(dice.below(free.len())).copied()
            } else {
                fresh.get(dice.below(fresh.len())).copied().copied()
            };
            let Some(pick) = pick else { break };
            dealt.push(pick.id.clone());
            decks.push((pick.id.clone(), pick.name.clone()));
        }
        if !self.facts.several && decks.len() > 1 && !own {
            // An older server gives a chair one deck: one of these is drawn
            // now, and the line says which.
            let at = dice.below(decks.len());
            decks = vec![decks.swap_remove(at)];
        }
        decks
    }

    /// The room the lines are about.
    #[must_use]
    pub const fn base(&self) -> &Table {
        &self.base
    }

    /// The room as the lines that count would leave it.
    #[must_use]
    pub const fn after(&self) -> &Table {
        &self.goal.table
    }

    /// The presses of the lines that count.
    #[must_use]
    pub fn presses(&self) -> &[(Press, Table)] {
        &self.presses
    }

    /// The host's words that led here.
    #[must_use]
    pub fn prompts(&self) -> &[String] {
        &self.prompts
    }

    /// Whether Accept has anything to do.
    #[must_use]
    pub fn ready(&self) -> bool {
        !self.presses.is_empty()
    }

    /// The seats whose occupant changes, with who sits there before and after.
    pub fn moves(&self) -> impl Iterator<Item = (u8, u8, u8)> + '_ {
        let empty = |table: &Table, who: u8| {
            table
                .chairs
                .iter()
                .find(|chair| chair.who == who)
                .is_some_and(|chair| chair.kind == Kind::Nobody)
        };
        self.base
            .chairs
            .iter()
            .zip(&self.goal.table.chairs)
            .enumerate()
            .filter(move |(_, (a, b))| {
                a.who != b.who
                    && !(empty(&self.goal.table, a.who) && empty(&self.goal.table, b.who))
            })
            .filter_map(|(seat, (a, b))| Some((u8::try_from(seat).ok()?, a.who, b.who)))
    }

    /// Takes a line in or out, and works the rest out again.
    pub fn toggle(&mut self, at: usize) {
        if let Some(line) = self.lines.get_mut(at) {
            line.on = !line.on;
            self.judge();
        }
    }

    /// Holds the lines to the room as it is now. True where it had changed.
    /// The people a line names must be the ones it was made for: where one
    /// of them left or somebody took their place, the numbers in the steps
    /// mean nobody any more.
    pub fn look_again(&mut self, now: Table, facts: Facts) -> Option<bool> {
        let same = self.base.chairs.len() == now.chairs.len()
            && self.base.id == now.id
            && self
                .base
                .chairs
                .iter()
                .zip(&now.chairs)
                .all(|(a, b)| (a.kind, &a.name, a.you) == (b.kind, &b.name, b.you));
        if !same {
            return None;
        }
        let changed = !self.base.agrees(&now);
        self.base = now;
        self.facts = Facts {
            seed: self.facts.seed,
            cards: std::mem::take(&mut self.facts.cards),
            ..facts
        };
        self.judge();
        Some(changed)
    }

    /// The proposal as the next ask tells it.
    #[must_use]
    pub fn earlier(&self, refused: bool) -> Option<Earlier> {
        let mut steps = Vec::new();
        for (at, step) in self.steps.iter().enumerate() {
            let fate = |line: &Line| match line.state {
                _ if refused || !line.on => Fate::Refused,
                State::No(_) => Fate::Impossible,
                State::Can | State::Already => Fate::Open,
            };
            let mine: Vec<&Line> = self.lines.iter().filter(|line| line.step == at).collect();
            for wanted in [Fate::Open, Fate::Refused, Fate::Impossible] {
                let some: Vec<&&Line> = mine.iter().filter(|line| fate(line) == wanted).collect();
                if !some.is_empty()
                    && let Some(step) = part(step, &self.base, &some, some.len() == mine.len())
                {
                    steps.push(Past { step, fate: wanted });
                }
            }
        }
        steps.truncate(crate::assistant::steps::MAX_STEPS);
        let mut prompts = self.prompts.clone();
        if prompts.len() > MAX_EARLIER {
            prompts.drain(..prompts.len() - MAX_EARLIER);
        }
        (!steps.is_empty() && !prompts.is_empty()).then_some(Earlier { prompts, steps })
    }

    /// Works out every line's state and the way there.
    fn judge(&mut self) {
        let mut goal = Goal::stay(self.base.clone());
        let mut order: Vec<usize> = (0..self.lines.len()).collect();
        let grows = |count: u8| usize::from(count) > self.base.chairs.len();
        order.sort_by_key(|&at| rank(&self.lines[at].what, &grows));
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
        match what {
            What::Seats(order) => seats(table, order),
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
                if let Some(name) = unknown {
                    return Err(Reason::UnknownCard(name.clone()));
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
                let name = list.as_ref().map(|(_, name)| name.clone());
                if !change(&mut table.list, name) {
                    return Ok(false);
                }
                goal.list = Some(list.clone());
                Ok(true)
            }
            What::Open { who } => {
                let seat = seat_of(table, *who)?;
                match table.chairs[usize::from(seat)].kind {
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
                if table.chairs[usize::from(seat)].kind == Kind::Person {
                    return Err(Reason::Taken);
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
            What::Ready(ready) => {
                let me = table.chairs.iter().find(|chair| chair.you);
                let me = me.ok_or(Reason::NobodyThere)?;
                if *ready && !me.deck {
                    return Err(Reason::NoDeck);
                }
                if me.ready == *ready && !unsettles(&self.base, table) {
                    return Ok(false);
                }
                goal.ready = Some(*ready);
                Ok(true)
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
        let seat = seat_of(table, who)?;
        let chair = &mut table.chairs[usize::from(seat)];
        if chair.kind == Kind::Person && !chair.you {
            return Err(Reason::Asked(Cannot::PlayerDeck));
        }
        let takes = self.takes();
        for (id, name) in decks {
            let deck = self.facts.decks.iter().find(|deck| deck.id == *id);
            let deck = deck.ok_or(Reason::NoDeck)?;
            if chair.you && !deck.own || !chair.you && !deck.fits[takes] {
                return Err(Reason::DeckRefused(name.clone()));
            }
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
            if !self.facts.several {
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
        let others = |chair: &&super::table::Chair| chair.kind == Kind::Person && !chair.you;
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
        goal.ready = Some(true);
        goal.begin = true;
        Ok(true)
    }
}

/// Whether what changed takes back everybody's word that they are ready.
fn unsettles(before: &Table, after: &Table) -> bool {
    before.setup != after.setup
        || before.chairs.len() != after.chairs.len()
        || before
            .chairs
            .iter()
            .zip(&after.chairs)
            .any(|(a, b)| (a.who, a.kind, a.team, &a.level) != (b.who, b.kind, b.team, &b.level))
}

/// The order lines are worked out in: chairs before those who sit on them,
/// rules that reset teams before the teams.
fn rank(what: &What, grows: &dyn Fn(u8) -> bool) -> u8 {
    match what {
        What::Game(GameKind::TwoHeadedGiant) => 5,
        What::Game(_) => 0,
        What::Chairs(count) if grows(*count) => 1,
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
        What::Name(_) | What::TeamName { .. } | What::BanList(_) | What::Decks { .. } => 13,
        What::Invite => 14,
        What::Ready(_) => 15,
        What::Host { .. } => 16,
        What::Begin => 17,
        What::Cannot(_) => 18,
    }
}

fn change<T: PartialEq>(place: &mut T, value: T) -> bool {
    let new = *place != value;
    *place = value;
    new
}

fn seat_of(table: &Table, who: u8) -> Result<u8, Reason> {
    table.seat_of(who).ok_or(Reason::NoSeat)
}

/// Seats everybody as `order` says by who they are; they take their team,
/// what they start with and their fixed seat along.
fn reseat(table: &mut Table, order: &[u8]) -> Option<()> {
    let from: Vec<usize> = order
        .iter()
        .map(|who| table.seat_of(*who).map(usize::from))
        .collect::<Option<_>>()?;
    let mut seen = from.clone();
    seen.sort_unstable();
    if !seen.iter().copied().eq(0..table.chairs.len()) {
        return None;
    }
    let chairs = from.iter().map(|&at| table.chairs[at].clone()).collect();
    table.setup.seats = from
        .iter()
        .map(|&at| table.setup.seats.get(at).cloned().unwrap_or_default())
        .collect();
    if let Some(places) = &mut table.places {
        let before = places.locked;
        places.locked = from
            .iter()
            .enumerate()
            .filter(|(_, at)| before & (1 << **at) != 0)
            .fold(0, |bits, (to, _)| bits | 1 << to);
    }
    table.chairs = chairs;
    Some(())
}

/// Whether two arrangements differ in more than which empty chair is which.
fn moves(table: &Table, order: &[u8]) -> bool {
    table.chairs.iter().zip(order).any(|(now, next)| {
        let empty = |who: u8| {
            table
                .chairs
                .iter()
                .any(|chair| chair.who == who && chair.kind == Kind::Nobody)
        };
        now.who != *next && !(empty(now.who) && empty(*next))
    })
}

fn seats(table: &mut Table, order: &[u8]) -> Result<bool, Reason> {
    // Chairs added beside the seating keep their place at the end.
    let mut order = order.to_vec();
    for chair in &table.chairs {
        if !order.contains(&chair.who) {
            order.push(chair.who);
        }
    }
    if order.len() != table.chairs.len() {
        return Err(Reason::NoSeat);
    }
    if !moves(table, &order) {
        return Ok(false);
    }
    if table.places.is_none() {
        return Err(Reason::NoMoves);
    }
    let stays = |who: u8| {
        table
            .chairs
            .iter()
            .any(|chair| chair.who == who && !table.movable(chair))
    };
    if table
        .chairs
        .iter()
        .zip(&order)
        .any(|(now, next)| now.who != *next && (stays(now.who) || stays(*next)))
    {
        return Err(Reason::ModelStays);
    }
    reseat(table, &order).map(|()| true).ok_or(Reason::NoSeat)
}

fn chairs(table: &mut Table, count: u8) -> Result<bool, Reason> {
    let count = usize::from(count);
    if count == table.chairs.len() {
        return Ok(false);
    }
    if table.setup.two_headed_giant && count != 4 {
        return Err(Reason::GiantSeats);
    }
    // Whoever sits on a chair that goes takes a free one that stays.
    for at in count..table.chairs.len() {
        if table.chairs[at].kind == Kind::Nobody {
            continue;
        }
        let free = (0..count).find(|&to| table.chairs[to].kind == Kind::Nobody);
        match free {
            Some(to) if table.places.is_some() && table.movable(&table.chairs[at]) => {
                let mut order: Vec<u8> = table.chairs.iter().map(|chair| chair.who).collect();
                order.swap(at, to);
                reseat(table, &order).ok_or(Reason::NoWay)?;
            }
            _ if table.chairs[at].kind == Kind::Person => return Err(Reason::PersonStays),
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
    let left = setup.two_headed_giant;
    setup.two_headed_giant = giant;
    setup.format = if game == GameKind::Mixed {
        TableFormat::Mixed
    } else {
        TableFormat::Host
    };
    match game {
        GameKind::Commander => setup.starting_life = 40,
        GameKind::Duel => setup.starting_life = 20,
        GameKind::Mixed if left => setup.starting_life = 40,
        GameKind::Mixed => {}
        GameKind::TwoHeadedGiant => {
            setup.starting_life = 30;
            for seat in &mut setup.seats {
                seat.life = None;
            }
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

/// The players of the teams by turns around the table: of all ways to lay
/// the teams out, one where the fewest teammates sit side by side and their
/// seats are the most even, the first team first. Within a team everybody
/// keeps their order. Empty chairs stay where they are, and so does whoever
/// the room does not move.
fn spread(table: &mut Table) -> Result<bool, Reason> {
    let seated: Vec<usize> = (0..table.chairs.len())
        .filter(|&at| table.chairs[at].kind != Kind::Nobody)
        .collect();
    // Somebody without a team is a side of their own.
    let side = |at: usize| match table.chairs[at].team {
        0 => 100 + table.chairs[at].who,
        team => team,
    };
    let mut sides: Vec<u8> = seated.iter().map(|&at| side(at)).collect();
    let mut kinds = sides.clone();
    kinds.sort_unstable();
    kinds.dedup();
    if kinds.len() < 2 || kinds.len() == seated.len() {
        return Err(Reason::NoTeams);
    }
    let held: Vec<Option<u8>> = seated
        .iter()
        .map(|&at| (!table.movable(&table.chairs[at])).then(|| side(at)))
        .collect();
    let now = sides.clone();
    sides.sort_unstable();
    let mut best: Option<((usize, usize), Vec<u8>)> = None;
    loop {
        if held
            .iter()
            .zip(&sides)
            .all(|(held, side)| held.is_none_or(|h| h == *side))
        {
            let score = unevenness(&sides);
            if best.as_ref().is_none_or(|(least, _)| score < *least) {
                best = Some((score, sides.clone()));
            }
        }
        if !next_order(&mut sides) {
            break;
        }
    }
    let (_, sides) = best.ok_or(Reason::ModelStays)?;
    if sides == now {
        return Ok(false);
    }
    if table.places.is_none() {
        return Err(Reason::NoMoves);
    }
    let mut waiting: Vec<(u8, u8)> = seated
        .iter()
        .filter(|&&at| table.movable(&table.chairs[at]))
        .map(|&at| (side(at), table.chairs[at].who))
        .collect();
    let mut order: Vec<u8> = table.chairs.iter().map(|chair| chair.who).collect();
    for ((&at, next), held) in seated.iter().zip(&sides).zip(&held) {
        if held.is_none() {
            let first = waiting.iter().position(|(side, _)| side == next);
            order[at] = waiting.remove(first.ok_or(Reason::NoWay)?).1;
        }
    }
    reseat(table, &order).map(|()| true).ok_or(Reason::NoWay)
}

/// How many teammates sit side by side around the table, then how unequal
/// the ways between teammates are.
fn unevenness(sides: &[u8]) -> (usize, usize) {
    let n = sides.len();
    let (mut beside, mut gaps) = (0, 0);
    for (at, side) in sides.iter().enumerate() {
        let gap = (1..=n)
            .find(|step| sides[(at + step) % n] == *side)
            .unwrap_or(n);
        beside += usize::from(gap == 1);
        gaps += gap * gap;
    }
    (beside, gaps)
}

/// The next arrangement in order; false after the last.
fn next_order(sides: &mut [u8]) -> bool {
    let Some(at) = (1..sides.len()).rev().find(|&i| sides[i - 1] < sides[i]) else {
        return false;
    };
    let last = (at..sides.len())
        .rev()
        .find(|&i| sides[i] > sides[at - 1])
        .unwrap_or(at);
    sides.swap(at - 1, last);
    sides[at..].reverse();
    true
}

/// The part of a step that `lines` are; the step itself where they are all
/// of it.
fn part(step: &Step, base: &Table, lines: &[&&Line], whole: bool) -> Option<Step> {
    if whole {
        return Some(step.clone());
    }
    let mine: Vec<u8> = lines
        .iter()
        .filter_map(|line| match &line.what {
            What::Team { who, .. }
            | What::Fix { who, .. }
            | What::Start { who, .. }
            | What::ClearStart { who }
            | What::CopyStart { who, .. }
            | What::House { who, .. }
            | What::Open { who }
            | What::Decks { who, .. } => Some(who + 1),
            _ => None,
        })
        .collect();
    let mut step = step.clone();
    match &mut step {
        Step::Fix { seats, .. }
        | Step::Start { seats, .. }
        | Step::ClearStart { seats }
        | Step::CopyStart { seats, .. }
        | Step::House { seats, .. }
        | Step::Open { seats }
        | Step::Decks { seats, .. } => {
            if mine.is_empty() {
                return None;
            }
            *seats = mine;
        }
        Step::Rules {
            game,
            life,
            mulligans,
            loops,
        } => {
            let has = |test: fn(&What) -> bool| lines.iter().any(|line| test(&line.what));
            *game = game.filter(|_| has(|what| matches!(what, What::Game(_))));
            *life = life.filter(|_| has(|what| matches!(what, What::Life(_))));
            *mulligans = mulligans.filter(|_| has(|what| matches!(what, What::Mulligans(_))));
            *loops = loops.filter(|_| has(|what| matches!(what, What::Loops(_))));
        }
        Step::Teams { teams } => {
            for (at, team) in teams.iter_mut().enumerate() {
                if !mine.iter().any(|seat| usize::from(*seat) == at + 1) {
                    *team = base.chairs.get(at).map_or(0, |chair| chair.team);
                }
            }
        }
        _ => {}
    }
    Some(step)
}
