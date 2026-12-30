//! A roll spends a main-phase opportunity. Use only what the roller can
//! see, including the price of this head's next roll (CR 901.12d).
use crate::{AIProfile, HeuristicAgent};
use baylee_cards_dsl::SpecialActionCost;
use baylee_client_core::{
    decision::resource_player,
    manaplan::{self, Tap},
};
use baylee_core::{
    generated::index,
    ids::{CardIndex, GrantedActionId},
    types::TypeSet,
};
use baylee_engine::choice::{GrantedActionKind, LegalActions, PlayerAction};
use baylee_view::{ObjectStatus, Phase, PlayerView};

pub(crate) fn price(legal: &LegalActions) -> Option<u32> {
    legal
        .granted_actions
        .iter()
        .find_map(|offer| match (offer.effect, offer.cost) {
            (GrantedActionKind::RollPlanarDie, SpecialActionCost::Mana(cost)) => Some(cost.cmc()),
            _ => None,
        })
}

impl HeuristicAgent {
    /// The house and neural seat use the same rule. A paid roll waits
    /// until after combat, behind spells and the mana held for responses.
    /// Where the mana is still in lands, return just the next safe tap.
    #[must_use]
    pub fn planar_roll(&self, view: &PlayerView, legal: &LegalActions) -> Option<PlayerAction> {
        if !self.profile.plays(AIProfile::TABLE_MODES) || view.owed.is_some() {
            return None;
        }
        let cost = price(legal)?;
        let me = resource_player(view);
        let plane = view
            .command
            .iter()
            .flatten()
            .find(|o| o.types.contains(TypeSet::PLANE))?;
        if cost > 2 || !self.wants_roll(view, plane.card?.index) {
            return None;
        }
        let roll = PlayerAction::TakeGrantedAction {
            id: GrantedActionId::PLANAR_ROLL,
        };
        if cost == 0 {
            return Some(roll);
        }
        if view.phase != Phase::SecondMain
            || !legal.castable.is_empty()
            || !legal.lands.is_empty()
            || !legal.payable.is_empty()
        {
            return None;
        }
        let pool = &view.seat(me)?.mana_pool;
        let sources = if self.taps_for_abilities() {
            crate::policy::sources(view, legal)
        } else {
            Vec::new()
        };
        let available = pool.total().saturating_sub(pool.restricted_total())
            + sources.iter().map(|s| u64::from(s.amount)).sum::<u64>();
        if available < u64::from(cost) + u64::from(self.reserve(view, true)) {
            return None;
        }
        let plan = manaplan::plan_frozen(
            &baylee_core::mana::ManaCost::from_symbol_generic(cost),
            pool,
            &sources,
        )?;
        Some(match plan.steps.first() {
            None => roll,
            Some(step) => match step.tap {
                Tap::Intrinsic => PlayerAction::ActivateManaAbility {
                    source: step.source,
                },
                Tap::Ability(ability_index) => PlayerAction::ActivateAbility {
                    source: step.source,
                    ability_index,
                },
            },
        })
    }

    fn wants_roll(&self, view: &PlayerView, plane: CardIndex) -> bool {
        let me = resource_player(view);
        let creatures = |hostile| {
            view.battlefield
                .iter()
                .filter(|o| {
                    o.types.contains(TypeSet::CREATURE) && self.hostile(o.controller, me) == hostile
                })
                .count()
        };
        let mine = || view.battlefield_of(me);
        let grave = || {
            view.graveyards
                .get(usize::from(me.get()))
                .into_iter()
                .flatten()
        };
        // Most chaos abilities give the controller a resource or an
        // opponent a setback. Avoid the symmetric and conditional ones
        // when they would help the other side more.
        match plane {
            index::ACADEMY_AT_TOLARIA_WEST => view.hand.len() <= 1,
            index::SANCTUM_OF_SERRA => {
                view.seat(me).is_some_and(|s| s.life < 15) || creatures(true) > creatures(false)
            }
            index::THE_EON_FOG => mine().any(|o| o.status.contains(ObjectStatus::TAPPED)),
            index::THE_AETHER_FLUES => view
                .hand
                .iter()
                .any(|c| c.types.contains(TypeSet::CREATURE)),
            index::GRIXIS => view
                .graveyards
                .iter()
                .flatten()
                .any(|o| o.types.contains(TypeSet::CREATURE)),
            index::THE_MAELSTROM => grave().any(|o| o.types.is_permanent()),
            index::MINAMO => grave().next().is_some(),
            index::BANT
            | index::NAYA
            | index::FEEDING_GROUNDS
            | index::THE_GREAT_FOREST
            | index::VELIS_VEL
            | index::IMMERSTURM => creatures(false) > 0,
            index::SOKENZAN | index::LLANOWAR => mine().any(|o| {
                o.types.contains(TypeSet::CREATURE) && o.status.contains(ObjectStatus::TAPPED)
            }),
            index::ISLE_OF_VESUVA | index::THE_HIPPODROME => creatures(true) > 0,
            index::IZZET_STEAM_MAZE => view
                .hand
                .iter()
                .any(|c| c.types.contains(TypeSet::INSTANT) || c.types.contains(TypeSet::SORCERY)),
            index::THE_DARK_BARONY => view
                .seats
                .iter()
                .any(|s| self.hostile(s.player, me) && s.hand_count != 0),
            index::PANOPTICON | index::TURRI_ISLAND => {
                view.seat(me).is_some_and(|s| s.library_count > 3)
            }
            index::MURASA => mine().any(|o| o.types.contains(TypeSet::LAND)),
            _ => true,
        }
    }
}
