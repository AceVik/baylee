//! Teamwork N (`CostPart::Teamwork`): when tapping creatures for a better
//! spell is worth it, and which creatures to tap.
//!
//! The bonus costs no card and no mana, only what the tapped creatures would
//! still have done before they untap. So the creatures that count are the idle
//! ones: past the attack or block they could still make, or not needed for it.
//! A creature that makes mana is none of them: its tap is mana, and the same
//! cast may be waiting for it. A cast that named it and then cannot be paid is
//! reversed as a whole (CR 734.1), and the seat would only begin it again.

use baylee_cards_dsl::KeywordSet;
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::types::TypeSet;
use baylee_engine::choice::{CardTotal, Measure};
use baylee_view::{Phase, PlayerView, PublicObject, Step};

/// Whether tapping `object` now costs its controller nothing before it untaps.
///
/// On another player's turn that is so once the blocks are made. On its
/// controller's own turn it is so for a creature that attacks no more this
/// turn, while the creatures across the table are no danger: until its next
/// untap step it will not block either.
fn idle(view: &PlayerView, object: &PublicObject) -> bool {
    let has = |keyword: KeywordSet| object.keywords & keyword.bits() != 0;
    let owner = object.controller;
    if !view.is_active(owner) {
        return matches!(
            view.step,
            Step::DeclareBlockers | Step::CombatDamageFirst | Step::CombatDamage | Step::CombatEnd
        ) || matches!(view.phase, Phase::SecondMain | Phase::Ending);
    }
    let attacks_no_more = matches!(view.phase, Phase::SecondMain | Phase::Ending)
        || has(KeywordSet::DEFENDER)
        || object.summoning_sick && !has(KeywordSet::HASTE);
    attacks_no_more && !in_danger(view, owner)
}

/// Whether the creatures other players control could take half of `player`'s
/// life in one attack that nobody blocks. A teammate's count too, which errs
/// towards keeping blockers back.
fn in_danger(view: &PlayerView, player: PlayerId) -> bool {
    let life = view.seat(player).map_or(0, |seat| seat.life);
    let power = view
        .battlefield
        .iter()
        .filter(|object| object.types.contains(TypeSet::CREATURE) && object.controller != player)
        .map(|object| i32::from(object.power.unwrap_or(0)).max(0))
        .fold(0_i32, i32::saturating_add);
    power.saturating_mul(2) >= life
}

/// Whether `player`'s idle untapped creatures reach a total power of `total`
/// without one that makes mana.
pub(crate) fn worth_paying(view: &PlayerView, player: PlayerId, total: u8) -> bool {
    view.battlefield_of(player)
        .filter(|object| {
            object.types.contains(TypeSet::CREATURE)
                && !object.status.contains(baylee_view::ObjectStatus::TAPPED)
                && !object.status.is_phased_out()
                && idle(view, object)
                && !crate::worth::makes_mana(object)
        })
        .map(|object| i32::from(object.power.unwrap_or(0)).max(0))
        .fold(0_i32, i32::saturating_add)
        >= i32::from(total)
}

/// The creatures to tap for a stated total power: the fewest idle ones that
/// reach it, and where they do not, the fewest that make no mana. `None` where
/// neither reaches it, or the total counts something else.
pub(crate) fn idle_payers(
    view: &PlayerView,
    options: &[ObjectId],
    min: u8,
    max: u8,
    total: &CardTotal,
) -> Option<Vec<ObjectId>> {
    if total.of != Measure::Power {
        return None;
    }
    let spare = |object: &PublicObject| !crate::worth::makes_mana(object);
    let among = |counts: &dyn Fn(&PublicObject) -> bool| {
        let (options, weights): (Vec<ObjectId>, Vec<i32>) = options
            .iter()
            .zip(&total.weights)
            .filter(|(id, _)| view.object(**id).is_some_and(counts))
            .map(|(id, weight)| (*id, *weight))
            .unzip();
        crate::policy::reach_total(
            &options,
            min,
            max,
            &CardTotal {
                weights,
                ..total.clone()
            },
        )
    };
    among(&|object| spare(object) && idle(view, object)).or_else(|| among(&spare))
}
