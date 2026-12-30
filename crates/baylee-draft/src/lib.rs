//! Booster draft as its host runs it: the print sheets of every set, the pod
//! and the house drafter. The records a client and a host exchange are in
//! `baylee_cards::draft`; a client links those and never this crate, whose
//! catalogue of sheets it has no use for. The coordinator owns unopened packs
//! and the seat assignment stays with its caller. The only wire projection is
//! per chair.

mod bot;
mod packs;
mod sets;

use baylee_cards::decks::{DeckCard, LoadedDeck};
use baylee_cards::draft::{
    BASICS, DraftAction, DraftPhase, DraftSource, DraftView, MAX_MAIN, MIN_MAIN,
};
use baylee_core::ids::CardIndex;
pub use sets::{draft_sets, product, rounds};

#[cfg(test)]
use baylee_cards_pool as _;
#[cfg(test)]
mod limited_tests;
#[cfg(test)]
mod tests;

#[derive(Clone, Debug, Default)]
struct Chair {
    bot: bool,
    ready: bool,
    pool: Vec<CardIndex>,
    main: Vec<CardIndex>,
}

impl Chair {
    // A copy in the pool pays for at most one main-deck copy. There is no
    // Constructed copy limit. Preserve pick order for the remaining copies.
    fn sideboard(&self, main: &[CardIndex]) -> Result<Vec<CardIndex>, String> {
        if !(MIN_MAIN..=MAX_MAIN).contains(&main.len()) {
            return Err(format!(
                "Draft decks must contain {MIN_MAIN} to {MAX_MAIN} cards."
            ));
        }
        let mut unused = self.pool.clone();
        for &card in main {
            if let Some(at) = unused.iter().position(|&copy| copy == card) {
                unused.remove(at);
            } else if !BASICS.contains(&card) {
                return Err("The deck contains a copy you did not draft.".into());
            }
        }
        Ok(unused)
    }

    fn deck(&self) -> Option<LoadedDeck> {
        let side = self.sideboard(&self.main).ok()?;
        Some(LoadedDeck {
            name: "Draft".into(),
            main: self.main.iter().copied().map(DeckCard::plain).collect(),
            sideboard: side.into_iter().map(DeckCard::plain).collect(),
            commanders: Vec::new(),
        })
    }
}

/// An authoritative pod. Never serialize this state or send it to a seat.
#[derive(Clone, Debug)]
pub struct Draft {
    /// Codes drawn for a random Chaos pod, without the seeds.
    drawn: Option<[String; 3]>,
    chairs: Vec<Chair>,
    packs: Vec<Vec<CardIndex>>,
    sealed: std::vec::IntoIter<Vec<CardIndex>>,
    round: u8,
    rounds: u8,
    pick: u8,
    phase: DraftPhase,
}

impl Draft {
    /// Deal a local pod. Each true entry is a house drafter.
    ///
    /// # Errors
    /// Refuses unsupported seat counts, unavailable products and invalid cubes.
    pub fn new(source: &DraftSource, bots: Vec<bool>, seed: u64) -> Result<Self, String> {
        Self::new_filtered(source, bots, packs::seeds(seed), |_| true)
    }

    /// Deal under a gateway's local card restrictions. `seeds` is asked for
    /// each round's own seed: give it the operating system's entropy where
    /// players must not learn anything about packs still sealed.
    ///
    /// # Errors
    /// As for [`Self::new`], also refuses a blocked land station or a product
    /// that cannot be dealt with the allowed cards.
    pub fn new_filtered(
        source: &DraftSource,
        bots: Vec<bool>,
        mut seeds: impl FnMut() -> u64,
        allowed: impl Fn(CardIndex) -> bool,
    ) -> Result<Self, String> {
        let seats = bots.len();
        let sealed = matches!(source, DraftSource::Sealed { .. });
        if !(2..=8).contains(&seats) || (!sealed && !seats.is_multiple_of(2)) {
            return Err("A draft needs two, four, six or eight seats.".into());
        }
        if !BASICS.into_iter().all(&allowed) {
            return Err("A basic land is blocked on this gateway.".into());
        }
        let resolved;
        let source = if matches!(source, DraftSource::Chaos { sets: None }) {
            resolved = DraftSource::Chaos {
                sets: Some(packs::draw_sets(seeds(), &allowed)?),
            };
            &resolved
        } else {
            source
        };
        let deal = packs::deal(source, seats, &mut seeds, allowed)?;
        let mut pod = if sealed {
            let mut pools = vec![Vec::new(); seats];
            for (at, pack) in deal.into_iter().enumerate() {
                pools[at % seats].extend(pack);
            }
            Self {
                drawn: None,
                chairs: bots
                    .into_iter()
                    .zip(pools)
                    .map(|(bot, pool)| Chair {
                        main: bot::build(&pool),
                        pool,
                        bot,
                        ready: false,
                    })
                    .collect(),
                packs: vec![Vec::new(); seats],
                sealed: Vec::new().into_iter(),
                round: 6,
                rounds: 6,
                pick: 0,
                phase: DraftPhase::Building,
            }
        } else {
            return Self::open(bots, deal, rounds(source)).map(|mut draft| {
                if let DraftSource::Chaos { sets } = source {
                    draft.drawn.clone_from(sets);
                }
                draft
            });
        };
        pod.advance(false);
        Ok(pod)
    }

    /// Public description, including the actual sets for a random Chaos pod.
    #[must_use]
    pub fn product(&self, source: &DraftSource) -> baylee_cards::draft::DraftProduct {
        match &self.drawn {
            Some(sets) => product(&DraftSource::Chaos {
                sets: Some(sets.clone()),
            }),
            None => product(source),
        }
    }

    fn open(bots: Vec<bool>, deal: Vec<Vec<CardIndex>>, rounds: usize) -> Result<Self, String> {
        let seats = bots.len();
        if !(1..=6).contains(&rounds)
            || deal.len() != rounds * seats
            || !deal.chunks_exact(seats).all(|round| {
                let size = round[0].len();
                (1..=20).contains(&size) && round.iter().all(|pack| pack.len() == size)
            })
        {
            return Err("Each draft round needs equal packs.".into());
        }
        let mut sealed = deal.into_iter();
        let mut draft = Self {
            drawn: None,
            chairs: bots
                .into_iter()
                .map(|bot| Chair {
                    bot,
                    ..Chair::default()
                })
                .collect(),
            packs: sealed.by_ref().take(seats).collect(),
            sealed,
            round: 1,
            rounds: rounds as u8,
            pick: 1,
            phase: DraftPhase::Picking,
        };
        draft.advance(false);
        Ok(draft)
    }

    /// The current decision, or completion once all decks are frozen.
    #[must_use]
    pub const fn phase(&self) -> DraftPhase {
        self.phase
    }

    /// Timer key. A late answer from another chair never resets the deadline
    /// unless it moves the whole pod on to another decision.
    #[must_use]
    pub const fn step(&self) -> (DraftPhase, u8, u8) {
        (self.phase, self.round, self.pick)
    }

    /// Only call for the authenticated player's own chair.
    #[must_use]
    pub fn view(&self, seat: usize) -> Option<DraftView> {
        let chair = self.chairs.get(seat)?;
        Some(DraftView {
            seat,
            seats: self.chairs.len(),
            round: self.round,
            rounds: self.rounds,
            pick: self.pick,
            phase: self.phase,
            ready: self.chairs.iter().map(|c| c.ready).collect(),
            pack: if chair.ready {
                Vec::new()
            } else {
                self.packs[seat].clone()
            },
            pool: chair.pool.clone(),
            main: chair.main.clone(),
            basics: BASICS,
        })
    }

    /// Commit a single answer and pass only after the whole pod has answered.
    ///
    /// # Errors
    /// Refuses stale or duplicate answers, invalid chairs, unavailable cards
    /// and invalid decks without changing any chair's view.
    pub fn act(&mut self, seat: usize, action: DraftAction) -> Result<(), String> {
        let chair = self.chairs.get_mut(seat).ok_or("Unknown draft seat.")?;
        if chair.bot || chair.ready {
            return Err("This seat is not awaiting a decision.".into());
        }
        match (self.phase, action) {
            (DraftPhase::Picking, DraftAction::Pick { round, pick, index }) => {
                if (round, pick) != (self.round, self.pick) || index >= self.packs[seat].len() {
                    return Err("This pick is no longer available.".into());
                }
                chair.pool.push(self.packs[seat].remove(index));
            }
            (DraftPhase::Building, DraftAction::Submit { main }) => {
                chair.sideboard(&main)?;
                chair.main = main;
            }
            (DraftPhase::Building, DraftAction::AutoBuild) => {}
            _ => return Err("This is not the current draft step.".into()),
        }
        chair.ready = true;
        self.advance(false);
        Ok(())
    }

    /// Let the house answer only outstanding decisions for the expired step.
    /// The caller owns the deadline. Humans resume control on the next pick.
    pub fn timeout(&mut self) {
        self.advance(true);
    }

    /// Fill a vacated chair permanently, keeping earlier answers intact.
    pub fn replace_with_bot(&mut self, seat: usize) {
        if let Some(chair) = self.chairs.get_mut(seat) {
            chair.bot = true;
            self.advance(false);
        }
    }

    /// Registered decks in chair order for the game host, once complete.
    #[must_use]
    pub fn decks(&self) -> Option<Vec<LoadedDeck>> {
        if self.phase != DraftPhase::Complete {
            return None;
        }
        self.chairs.iter().map(Chair::deck).collect()
    }

    fn advance(&mut self, mut timed_out: bool) {
        while self.phase != DraftPhase::Complete {
            for (chair, pack) in self.chairs.iter_mut().zip(&mut self.packs) {
                if !chair.ready && (chair.bot || timed_out) {
                    if self.phase == DraftPhase::Picking {
                        let at = bot::pick(&chair.pool, pack);
                        chair.pool.push(pack.remove(at));
                    }
                    chair.ready = true;
                }
            }
            if !self.chairs.iter().all(|chair| chair.ready) {
                return;
            }
            if self.phase == DraftPhase::Building {
                self.phase = DraftPhase::Complete;
                return;
            }
            timed_out = false;
            for chair in &mut self.chairs {
                chair.ready = false;
            }
            self.pass();
        }
    }

    // Seat i's left neighbour is i+1. Moving pack i there rotates the
    // vector to the right. MTR 7.7 reverses direction after each booster.
    fn pass(&mut self) {
        if !self.packs[0].is_empty() {
            self.pick += 1;
            if self.round.is_multiple_of(2) {
                self.packs.rotate_left(1);
            } else {
                self.packs.rotate_right(1);
            }
        } else if self.round < self.rounds {
            self.round += 1;
            self.pick = 1;
            self.packs = self.sealed.by_ref().take(self.chairs.len()).collect();
        } else {
            self.phase = DraftPhase::Building;
            for chair in &mut self.chairs {
                chair.main = bot::build(&chair.pool);
            }
        }
    }
}
