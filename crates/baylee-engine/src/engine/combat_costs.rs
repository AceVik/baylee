//! A single declaration can name creatures of several controllers (CR 805.10).
//! Mana and permanents are still each controller's own (CR 810.5).

use super::{CardLookup, Engine, PlayerId};
use crate::{combat::ManaReach, state::GameState};
use baylee_core::mana::ManaCost;

#[derive(Clone, Debug)]
pub(super) struct CombatTax {
    pub player: PlayerId,
    pub mana: ManaCost,
    pub life_cost: i32,
    pub reach: u64,
}

impl CombatTax {
    pub fn covered(&self, state: &GameState) -> bool {
        self.mana.is_empty()
            || crate::mana_pay::can_pay(
                &state.players[usize::from(self.player.get())].mana_pool,
                &self.mana,
            )
    }

    pub fn within_reach(&self, state: &GameState) -> bool {
        self.covered(state)
            || (self.reach > 0
                && state.players[usize::from(self.player.get())]
                    .mana_pool
                    .total()
                    .saturating_add(self.reach)
                    >= u64::from(self.mana.cmc()))
    }
}

#[derive(Clone, Debug)]
pub(super) struct CombatTaxes {
    pub primary: CombatTax,
    others: Box<[CombatTax]>,
}

impl CombatTaxes {
    pub fn new(player: PlayerId, reach: ManaReach) -> Self {
        let tax = |player, reach| CombatTax {
            player,
            mana: ManaCost::ZERO,
            life_cost: 0,
            reach,
        };
        Self {
            primary: tax(player, reach.primary),
            others: reach
                .others
                .into_iter()
                .flatten()
                .map(|(p, r)| tax(p, r))
                .collect(),
        }
    }

    pub fn payers(&self) -> impl Iterator<Item = &CombatTax> {
        std::iter::once(&self.primary).chain(self.others.iter())
    }

    pub fn next_unpaid(&self, state: &GameState, current: PlayerId) -> Option<PlayerId> {
        self.payers()
            .skip_while(|t| t.player != current)
            .skip(1)
            .find(|t| !t.covered(state))
            .map(|t| t.player)
    }

    pub fn of(&self, payer: PlayerId) -> &CombatTax {
        self.others
            .iter()
            .find(|tax| tax.player == payer)
            .unwrap_or(&self.primary)
    }

    pub fn of_mut(&mut self, payer: PlayerId) -> &mut CombatTax {
        self.others
            .iter_mut()
            .find(|tax| tax.player == payer)
            .unwrap_or(&mut self.primary)
    }

    pub fn can_pay_life(&self, state: &GameState) -> bool {
        if state.archenemy().is_some() {
            return self
                .payers()
                .all(|t| t.life_cost == 0 || state.can_pay_life(t.player, t.life_cost));
        }
        let total = self
            .primary
            .life_cost
            .saturating_add(self.others.first().map_or(0, |t| t.life_cost));
        state.can_pay_life(self.primary.player, total)
    }

    /// Old games have a single payer and retain the original fingerprint.
    pub fn with_partner_hash(&self, original: u64) -> u64 {
        self.others.iter().fold(original, |original, p| {
            crate::state::structural_fingerprint(&(
                original,
                self.primary.player,
                self.primary.life_cost,
                p.player,
                crate::state::mana_cost_fingerprint(&p.mana),
                p.life_cost,
                p.reach,
            ))
        })
    }
}

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    pub(super) fn combat_mana_reach(&self, player: PlayerId, include_sources: bool) -> ManaReach {
        let reach = |p| {
            if include_sources {
                self.attack_mana_reach(p)
            } else {
                0
            }
        };
        let mut others = [None; 2];
        if self.state.archenemy().is_some() {
            for (slot, p) in others
                .iter_mut()
                .zip(self.state.turn_members(player).filter(|&p| p != player))
            {
                *slot = Some((p, reach(p)));
            }
        } else {
            others[0] = self.state.other_head(player).map(|p| (p, reach(p)));
        }
        ManaReach {
            primary: reach(player),
            others,
        }
    }
}
