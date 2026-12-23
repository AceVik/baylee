//! Damage whose recipient follows from an attack or from what is lethal.

#[allow(clippy::wildcard_imports)] // family modules share the resolve vocabulary
use super::*;
use baylee_cards_dsl::KeywordSet;

/// "To the player or planeswalker it's attacking"
/// (`Effect::DealDamageToAttackedBy`).
pub(super) fn to_attacked(
    state: &GameState,
    res: &Resolution,
    attacker: TargetSlot,
    by_attacker: bool,
    amount: &Amount,
) -> Vec<Assignment> {
    let Some(attacker) = super::super::subjects::slot(state, res, attacker) else {
        return Vec::new();
    };
    let Some(to) = crate::combat::attacked_player_or_planeswalker(state, attacker) else {
        return Vec::new();
    };
    let n = amount2(amount, state, res.controller, res);
    if by_attacker {
        let mut dealt = assignment(state, res, attacker.object, to, n);
        dealt.source_version = Some(attacker.version);
        vec![dealt]
    } else {
        vec![assignment(state, res, res.source, to, n)]
    }
}

/// "Excess damage is dealt to that creature's controller instead"
/// (`Effect::DealDamageExcessToController`).
pub(super) fn excess_to_controller(
    state: &GameState,
    res: &Resolution,
    dealer: TargetSlot,
    to: TargetSlot,
    amount: &Amount,
    only_with_trample: bool,
) -> Vec<Assignment> {
    let source = if dealer == TargetSlot::This {
        Some(res.source)
    } else {
        fighting(state, slot_object(state, res, dealer))
    };
    let (Some(source), Some(target)) = (source, slot_object(state, res, to)) else {
        return Vec::new();
    };
    let Some(controller) = state
        .object(target)
        .filter(|o| o.zone == crate::zone::Zone::Battlefield)
        .map(|o| o.controller)
    else {
        return Vec::new();
    };
    let version = (dealer == TargetSlot::This)
        .then(|| source_version(state, res))
        .flatten();
    let keywords = state
        .damage_source(source, version)
        .map_or(KeywordSet::EMPTY, |o| o.characteristics().keywords);
    let n = amount2(amount, state, res.controller, res);
    let stays = if only_with_trample && !keywords.contains(KeywordSet::TRAMPLE) {
        n
    } else {
        let lethal = crate::damage::initial_excess_threshold(
            state,
            target,
            keywords.contains(KeywordSet::DEATHTOUCH),
        );
        lethal.map_or(n, |lethal| n.min(lethal))
    };
    [
        (DamageTarget::Object(target), stays),
        (DamageTarget::Player(controller), n - stays),
    ]
    .into_iter()
    .filter(|&(_, n)| n > 0)
    .map(|(to, n)| assignment(state, res, source, to, n))
    .collect()
}
