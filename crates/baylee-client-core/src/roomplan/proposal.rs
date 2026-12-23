//! What the assistant proposes: the answer's steps read as lines, and what
//! the next words are told of them.

use super::lines::{Facts, Line, Offered, State, What};
use super::route::Goal;
use super::table::{Chair, Kind, Press, Table};
use super::words::Names;
use crate::assistant::steps::{
    Cannot, Earlier, Fate, GameKind, MAX_EARLIER, MAX_STEPS, Past, Step, Steps,
};
use baylee_core::preset::{AIProfile, TableFormat};

/// One of each basic land.
const LANDS: [&str; 5] = ["Forest", "Island", "Mountain", "Plains", "Swamp"];

/// What the assistant proposes, held to the room.
#[derive(Clone)]
pub struct Proposal {
    pub(super) base: Table,
    pub(super) facts: Facts,
    names: Names,
    prompts: Vec<String>,
    pub(super) steps: Vec<Step>,
    /// The lines in the order they are shown.
    pub lines: Vec<Line>,
    pub(super) goal: Goal,
    pub(super) presses: Vec<(Press, Table)>,
    /// How many chairs the picture had.
    pub(super) seats: u8,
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
            seats: u8::try_from(base.chairs.len()).unwrap_or(8),
            goal: Goal::stay(base.clone()),
            base,
            facts,
            names,
            prompts,
            steps: steps.steps.clone(),
            lines: Vec::new(),
            presses: Vec::new(),
        };
        for (at, step) in steps.steps.iter().enumerate() {
            for what in next.read(step) {
                next.line(at, what);
            }
        }
        next.judge();
        next.give(&steps.steps);
        next.judge();
        // What is so already is no change; it is only said where nothing
        // else is left to say.
        if next.lines.iter().any(|line| line.state != State::Already) {
            next.lines.retain(|line| line.state != State::Already);
        }
        next.lines.sort_by_key(|line| (line.group(), line.step));
        next
    }

    fn line(&mut self, step: usize, what: What) {
        // The last word on one thing counts.
        if what.once() {
            let kind = std::mem::discriminant(&what);
            self.lines
                .retain(|line| std::mem::discriminant(&line.what) != kind);
        }
        if !self.lines.iter().any(|line| line.what == what) {
            self.lines.push(Line {
                what,
                on: true,
                state: State::Can,
                news: false,
                step,
            });
        }
    }

    /// The lines of the steps that give decks. Which ones fit is only known
    /// at the table all other lines lead to, and once the host has theirs.
    fn give(&mut self, steps: &[Step]) {
        let mut dice = Dice(self.facts.seed);
        let mut dealt = Vec::new();
        let mut table = self.goal.table.clone();
        for own in [true, false] {
            for (at, step) in steps.iter().enumerate() {
                let Step::Decks {
                    seats,
                    named,
                    fitting,
                } = step
                else {
                    continue;
                };
                for who in seats.iter().map(|seat| seat.saturating_sub(1)) {
                    let mine = |chair: &Chair| chair.who == who && chair.you;
                    if table.chairs.iter().any(mine) != own {
                        continue;
                    }
                    let decks =
                        self.deal(table.held(), own, named, *fitting, &mut dice, &mut dealt);
                    let first = decks.first().map(|(id, _)| id);
                    let first = self.facts.decks.iter().find(|deck| Some(&deck.id) == first);
                    if own && let Some(deck) = first {
                        table.played.clone_from(&deck.format);
                    }
                    self.line(at, What::Decks { who, decks });
                }
            }
        }
    }

    /// What each of these chairs starts with.
    fn starts(&self, seats: &[u8], life: Option<u16>, lands: bool, cards: &[String]) -> Vec<What> {
        let mut all: Vec<String> = Vec::new();
        if lands {
            all.extend(LANDS.map(str::to_owned));
        }
        let known = cards.iter().map(|name| self.facts.cards.get(name));
        let unknown = known.clone().any(|card| card.is_none());
        all.extend(known.flatten().cloned());
        let who = seats.iter().map(|seat| seat.saturating_sub(1));
        who.map(|who| What::Start {
            who,
            life,
            cards: all.clone(),
            unknown,
        })
        .collect()
    }

    /// One step as the lines it stands for; decks are given by
    /// [`Self::give`].
    fn read(&self, step: &Step) -> Vec<What> {
        let who = |seat: &u8| seat.saturating_sub(1);
        let each = |seats: &[u8], line: &dyn Fn(u8) -> What| -> Vec<What> {
            seats.iter().map(|seat| line(who(seat))).collect()
        };
        match step {
            Step::Seating { order } => {
                // A room that shrinks may be told as it is then: whoever is
                // not in the list stays.
                let rest = order.len()..self.base.chairs.len();
                let rest = rest.filter_map(|at| u8::try_from(at).ok());
                vec![What::Seats(order.iter().map(who).chain(rest).collect())]
            }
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
            } => self.starts(seats, *life, *lands, cards),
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
            Step::BanList { list: None } => vec![What::BanList(None)],
            Step::BanList { list: Some(at) } => {
                let id = usize::from(*at).checked_sub(1);
                let id = id.and_then(|at| self.names.lists.get(at));
                let list = self.facts.lists.iter().find(|list| Some(&list.id) == id);
                vec![list.map_or(What::Cannot(Cannot::Unclear), |list| {
                    What::BanList(Some(list.clone()))
                })]
            }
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
            Step::RemovePlayer { seat } => {
                let who = who(seat);
                let chair = self.base.chairs.get(usize::from(who));
                vec![What::Remove {
                    who,
                    player: chair.map(|chair| chair.name.clone()).unwrap_or_default(),
                }]
            }
            Step::Open { seats } => each(seats, &|who| What::Open { who }),
            Step::Decks { .. } => Vec::new(),
            Step::Host { seat } => vec![What::Host { who: who(seat) }],
            Step::Invite {} => vec![What::Invite],
            Step::Ready { ready } => vec![What::Ready(*ready)],
            Step::Begin {} => vec![What::Begin],
            Step::Cannot { what } => vec![What::Cannot(*what)],
        }
    }

    /// Whether the room's rules change in a way that takes everybody off
    /// their team, so that a team is news even to those who have it.
    pub(super) fn resets_teams(&self) -> bool {
        self.steps.iter().any(|step| {
            matches!(step, Step::Rules { game: Some(game), .. }
                if (*game == GameKind::TwoHeadedGiant) != self.base.setup.two_headed_giant)
        })
    }

    /// The decks a step names, and as many more that fit a table held to
    /// `format`, the ones nobody here has yet first. The host's own chair
    /// gets one the table goes by already, where there is one.
    fn deal(
        &self,
        format: Option<&str>,
        own: bool,
        named: &[u8],
        fitting: u8,
        dice: &mut Dice,
        dealt: &mut Vec<String>,
    ) -> Vec<(String, String)> {
        let old = self.facts.most <= 1;
        let mut decks: Vec<(String, String)> = named
            .iter()
            .filter_map(|at| {
                let id = self.names.decks.get(usize::from(*at).checked_sub(1)?)?;
                let deck = self.facts.decks.iter().find(|deck| deck.id == *id)?;
                Some((deck.id.clone(), deck.name.clone()))
            })
            .collect();
        let fitting = usize::from(fitting).min(self.facts.most.saturating_sub(decks.len()));
        for _ in 0..fitting {
            let free = |alike: bool| -> Vec<&Offered> {
                let all = self.facts.decks.iter();
                all.filter(|deck| deck.fits(own, format) && (deck.own || !old))
                    .filter(|deck| !alike || deck.fits(false, format))
                    .filter(|deck| !decks.iter().any(|(id, _)| *id == deck.id))
                    .collect()
            };
            let alike = free(true);
            let free = if alike.is_empty() { free(false) } else { alike };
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
        if old && decks.len() > 1 && !own {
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

    /// What the lists of the picture stood for.
    pub(super) const fn names(&self) -> &Names {
        &self.names
    }

    /// What in those words is a player's name and something else as well,
    /// and was taken for no name.
    #[must_use]
    pub fn unsure(&self) -> &[String] {
        &self.names.unsure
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

    /// Holds the lines to the room as it is now. True where it had changed;
    /// the lines that stand otherwise than before then say so.
    pub fn look_again(&mut self, now: Table, facts: Facts) -> bool {
        let now = self.base.follow(now);
        let changed = !self.base.agrees(&now);
        let before: Vec<State> = self.lines.iter().map(|line| line.state.clone()).collect();
        self.base = now;
        self.facts = Facts {
            seed: self.facts.seed,
            cards: std::mem::take(&mut self.facts.cards),
            ..facts
        };
        self.judge();
        for (line, before) in self.lines.iter_mut().zip(before) {
            line.news |= changed && line.state != before;
        }
        changed
    }

    /// Whether the numbers in the steps still are the seats: only then can
    /// the next ask speak of them.
    fn numbered(&self) -> bool {
        usize::from(self.seats) == self.base.chairs.len()
            && (0u8..)
                .zip(&self.base.chairs)
                .all(|(at, chair)| chair.who == at)
    }

    /// The proposal as the next ask tells it.
    #[must_use]
    pub fn earlier(&self, refused: bool) -> Option<Earlier> {
        if !self.numbered() {
            return None;
        }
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
        steps.truncate(MAX_STEPS);
        let mut prompts = self.prompts.clone();
        prompts.drain(..prompts.len().saturating_sub(MAX_EARLIER));
        (!steps.is_empty() && !prompts.is_empty()).then_some(Earlier { prompts, steps })
    }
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
