//! Booster draft. The coordinator owns unopened packs and the seat
//! assignment stays with its caller. The only wire projection is per chair.

mod bot;
mod packs;
mod sets;
mod wire;

use crate::decks::{DeckCard, LoadedDeck};
use baylee_core::generated::index::{FOREST, ISLAND, MOUNTAIN, PLAINS, SWAMP};
use baylee_core::ids::CardIndex;
pub use packs::DraftSource;
pub use sets::{DraftSet, DraftSets, MISSING_NAMED, PackKind, PackSlot, SlotKind, draft_sets};
pub use wire::{
    DraftAction, DraftLobby, DraftMatch, DraftPhase, DraftProduct, DraftRequest, DraftRoom,
    DraftStanding, DraftStandings, DraftTable, DraftView, MatchResult, ProductKind,
};

#[cfg(test)]
mod tests;

// MTR 7.2 names exactly these five. Snow basics and Wastes must be drafted.
const BASICS: [CardIndex; 5] = [PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST];

/// CR 100.2b, counting only the main deck.
pub const MIN_MAIN: usize = 40;
/// The gateway's per-list bound.
pub const MAX_MAIN: usize = 250;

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
        Self::new_filtered(source, bots, seed, |_| true)
    }

    /// Deal under a gateway's local card restrictions.
    ///
    /// # Errors
    /// As for [`Self::new`], also refuses a blocked land station or a product
    /// that cannot be dealt with the allowed cards.
    pub fn new_filtered(
        source: &DraftSource,
        bots: Vec<bool>,
        seed: u64,
        allowed: impl Fn(CardIndex) -> bool,
    ) -> Result<Self, String> {
        let seats = bots.len();
        if !matches!(seats, 2 | 4 | 6 | 8) {
            return Err("A draft needs two, four, six or eight seats.".into());
        }
        if !BASICS.into_iter().all(&allowed) {
            return Err("A basic land is blocked on this gateway.".into());
        }
        let deal = packs::deal(source, seats, seed, allowed)?;
        Self::open(bots, deal, source.rounds())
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
