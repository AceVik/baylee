//! Session-local collections, using the ordinary editor.
//! A limited editor never creates a library save request. Its caller owns the
//! authoritative transaction and must validate the exported composition again.
use super::{DeckBuilder, Zone};
use baylee_cardtext::{Problem, Report};
use baylee_core::{deckrow::PrintChoice, ids::CardIndex};
use std::collections::BTreeMap;

mod adventure;
mod draft;

#[cfg(test)]
mod tests;

/// Copies and presentation available in this session, across both deck zones.
#[derive(Clone, Debug)]
pub struct Holding {
    /// Combined limit; basic lands may use `u16::MAX`.
    pub copies: u16,
    /// Frozen presentation, unchanged by edits and moves.
    pub print: PrintChoice,
}

/// Stock and zone capacities shared by scoped editors. Tower adds a single
/// commander requirement. Adventure has a minimum size and no sideboard.
#[derive(Clone, Debug)]
pub struct Commander {
    /// Maximum main-deck size. Tower requires this exact size including its commander.
    pub total: u16,
    /// Maximum sideboard size.
    pub side: u16,
    /// Owned identities. Unlimited copies must be granted explicitly.
    pub stock: BTreeMap<u32, Holding>,
}

/// Scoped sessions share a stock and physical zone capacities. Tower applies
/// the registry's Commander checks. Expedition applies its own copy rules.
#[derive(Clone, Debug)]
pub(super) enum Collection {
    Tower(Commander),
    Adventure { limits: Commander, minimum: u16 },
    Expedition { limits: Commander, extras: u16 },
    Draft(Commander),
}

impl Collection {
    pub(super) const fn limits(&self) -> &Commander {
        match self {
            Self::Tower(limits)
            | Self::Draft(limits)
            | Self::Adventure { limits, .. }
            | Self::Expedition { limits, .. } => limits,
        }
    }

    pub(super) fn check(
        &self,
        main: &[CardIndex],
        side: &[CardIndex],
        leaders: &[CardIndex],
    ) -> Report {
        let limits = self.limits();
        let combined: Vec<_> = main.iter().chain(side).copied().collect();
        let have = u32::try_from(main.len() + leaders.len()).unwrap_or(u32::MAX);
        let mut problems = match self {
            Self::Tower(_) => {
                let mut problems = baylee_cards::formats::check(
                    baylee_cards::formats::Shape::Commander,
                    &combined,
                    leaders,
                );
                problems.retain(|problem| {
                    !matches!(problem, Problem::WrongSize { .. } | Problem::Leaders { .. })
                });
                if have != u32::from(limits.total) {
                    problems.push(Problem::WrongSize {
                        have,
                        need: u32::from(limits.total),
                    });
                }
                problems
            }
            Self::Adventure { minimum, .. } => {
                let mut problems = Vec::new();
                if have < u32::from(*minimum) {
                    problems.push(Problem::TooFew {
                        have,
                        need: u32::from(*minimum),
                    });
                } else if have > u32::from(limits.total) {
                    problems.push(Problem::WrongSize {
                        have,
                        need: u32::from(limits.total),
                    });
                }
                problems
            }
            Self::Draft(_) => {
                let need = u32::try_from(baylee_cards::draft::MIN_MAIN).unwrap_or(u32::MAX);
                if have < need {
                    vec![Problem::TooFew { have, need }]
                } else {
                    Vec::new()
                }
            }
            Self::Expedition { .. } if have != u32::from(limits.total) => {
                vec![Problem::WrongSize {
                    have,
                    need: u32::from(limits.total),
                }]
            }
            Self::Expedition { .. } => Vec::new(),
        };
        if side.len() > usize::from(limits.side) {
            problems.push(Problem::SideboardTooBig {
                have: u32::try_from(side.len()).unwrap_or(u32::MAX),
                limit: u32::from(limits.side),
            });
        }
        if leaders.len() != usize::from(!matches!(self, Self::Adventure { .. } | Self::Draft(_))) {
            problems.push(Problem::Leaders {
                have: u32::try_from(leaders.len()).unwrap_or(u32::MAX),
            });
        }
        let mut held = BTreeMap::<u32, u32>::new();
        for card in combined.iter().chain(leaders) {
            *held.entry(card.get()).or_default() += 1;
        }
        for (card, have) in held {
            let limit = limits
                .stock
                .get(&card)
                .map_or(0, |holding| u32::from(holding.copies));
            if have > limit {
                problems.push(Problem::TooManyCopies { card, have, limit });
            }
        }
        Report {
            problems,
            ..Report::default()
        }
    }
}

impl DeckBuilder {
    /// Restricts a populated editor to an isolated collection and its printings.
    pub fn limit_to(&mut self, limits: Commander) {
        if self.adventure() {
            return;
        }
        for entry in self.main.iter_mut().chain(&mut self.side) {
            if let Some(card) = self.pool.get(entry.slot)
                && let Some(holding) = limits.stock.get(&card.index)
            {
                entry.print = holding.print.clone();
            }
        }
        self.limited = Some(Collection::Tower(limits));
        self.recheck();
    }

    /// Whether the caller, rather than the normal deck library, owns this session.
    #[must_use]
    pub const fn limited(&self) -> Option<&Commander> {
        match &self.limited {
            Some(collection) => Some(collection.limits()),
            None => None,
        }
    }

    pub(super) fn limited_add(&self, slot: usize, zone: Zone) -> bool {
        let Some(limits) = self.limited() else {
            return true;
        };
        let Some(card) = self.pool.get(slot) else {
            return false;
        };
        let Some(holding) = limits.stock.get(&card.index) else {
            return false;
        };
        !self.expedition_copy_limit(slot)
            && self.limited_room(zone)
            && u32::from(self.count_of(slot, Zone::Main))
                + u32::from(self.count_of(slot, Zone::Side))
                < u32::from(holding.copies)
    }

    pub(super) fn limited_room(&self, zone: Zone) -> bool {
        let Some(limits) = self.limited() else {
            return true;
        };
        let counts = self.counts();
        let (have, limit) = match zone {
            Zone::Main => (counts.main, limits.total),
            Zone::Side => (counts.side, limits.side),
        };
        have < u32::from(limit)
    }

    /// Export the same identities the shared legality overview checks. A leader
    /// is removed from the main list exactly once, never duplicated in the game.
    #[must_use]
    pub fn composition(&self) -> (Vec<CardIndex>, Vec<CardIndex>, Vec<CardIndex>) {
        self.cards()
    }

    /// Updates an unused card's owned copy count in a limited collection after
    /// an authoritative server sale, removing it from the pool when `remaining`
    /// reaches zero while preserving all slot references across the working
    /// deck, sideboard, commanders, and open card window.
    pub fn sync_limited_card_copies(&mut self, card_index: u32, remaining: u16) -> bool {
        if !matches!(self.limited, Some(Collection::Tower(_))) {
            return false;
        }
        let Some(&slot) = self.slots.get(&card_index) else {
            return false;
        };
        if self.pool.get(slot).is_none_or(|c| c.basic_land) {
            return false;
        }
        let in_use = self
            .count_of(slot, Zone::Main)
            .saturating_add(self.count_of(slot, Zone::Side));
        if remaining < in_use || (remaining == 0 && self.is_commander(slot)) {
            return false;
        }
        if remaining > 0 {
            if let Some(Collection::Tower(limits)) = &mut self.limited
                && let Some(holding) = limits.stock.get_mut(&card_index)
            {
                holding.copies = remaining;
            }
            self.pool_revision = self.pool_revision.wrapping_add(1);
            self.recheck();
            return true;
        }
        if let Some(Collection::Tower(limits)) = &mut self.limited {
            limits.stock.remove(&card_index);
        }
        self.pool.remove(slot);
        if slot < self.keys.len() {
            self.keys.remove(slot);
        }
        self.slots = self
            .pool
            .iter()
            .enumerate()
            .map(|(at, card)| (card.index, at))
            .collect();
        let shift = |s: &mut usize| {
            if *s > slot {
                *s -= 1;
            }
        };
        for entry in self.main.iter_mut().chain(&mut self.side) {
            shift(&mut entry.slot);
        }
        for leader in &mut self.commanders {
            shift(leader);
        }
        self.last_added.retain(|&s| s != slot);
        for s in &mut self.last_added {
            shift(s);
        }
        if let Some(picker) = &mut self.picker {
            if picker.slot == slot {
                self.picker = None;
            } else {
                shift(&mut picker.slot);
                if let Some(replacing) = &mut picker.replacing {
                    shift(&mut replacing.slot);
                }
            }
        }
        self.pool_revision = self.pool_revision.wrapping_add(1);
        self.recheck();
        true
    }
}
