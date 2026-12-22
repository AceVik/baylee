//! A single declaration can name creatures of two controllers (CR 805.10).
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
    pub partner: Option<Box<CombatTax>>,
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
            partner: reach.partner.map(|(p, r)| Box::new(tax(p, r))),
        }
    }

    pub fn payers(&self) -> impl Iterator<Item = &CombatTax> {
        std::iter::once(&self.primary).chain(self.partner.as_deref())
    }

    pub fn of(&self, payer: PlayerId) -> &CombatTax {
        self.partner
            .as_deref()
            .filter(|tax| tax.player == payer)
            .unwrap_or(&self.primary)
    }

    pub fn of_mut(&mut self, payer: PlayerId) -> &mut CombatTax {
        self.partner
            .as_deref_mut()
            .filter(|tax| tax.player == payer)
            .unwrap_or(&mut self.primary)
    }

    pub fn life(&self) -> i32 {
        self.primary
            .life_cost
            .saturating_add(self.partner.as_ref().map_or(0, |t| t.life_cost))
    }

    /// Old games have a single payer and retain the original fingerprint.
    pub fn with_partner_hash(&self, original: u64) -> u64 {
        self.partner.as_ref().map_or(original, |p| {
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
        ManaReach {
            primary: reach(player),
            partner: self.state.other_head(player).map(|p| (p, reach(p))),
        }
    }
}
