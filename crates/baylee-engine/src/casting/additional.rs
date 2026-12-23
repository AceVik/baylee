//! Distinct cards pay distinct additional costs; maximize usable escape fodder.
use crate::{engine::cast_wizard::CostChoice, state::GameState, zone::ZoneLocation};
use baylee_cards_dsl::{CostPart, FaceDef, Filter};
use baylee_core::{
    color::Color,
    ids::{ObjectId, PlayerId},
    mana::ManaCost,
};
use smallvec::SmallVec;

/// Append one distinct sacrifice question for every matching mana symbol.
/// Hybrid, two-or-color, Phyrexian and hybrid-Phyrexian symbols each count once.
pub(crate) fn extend_sacrifices_per_mana_symbol(
    parts: &mut SmallVec<[CostPart; 4]>,
    cost: &ManaCost,
    color: Color,
    sacrifice: &'static Filter,
) {
    let count = cost
        .symbols()
        .filter(|symbol| symbol.colors().contains(color))
        .count();
    parts.extend(std::iter::repeat_n(CostPart::Sacrifice(sacrifice), count));
}

/// Non-mana costs imposed on a spell by the current continuous effects.
/// These follow the selected face's printed and alternative cost parts.
pub(crate) fn additional_spell_costs(
    state: &GameState,
    player: PlayerId,
    card: ObjectId,
    face: &FaceDef,
) -> SmallVec<[CostPart; 4]> {
    let mut parts = SmallVec::new();
    if !state.effects.may_change_spell_costs() {
        return parts;
    }
    let Some(object) = state.object(card) else {
        return parts;
    };
    let spell = super::projected_spell(state, player, object);
    for effect in state.effects.iter() {
        if let baylee_cards_dsl::Modifier::SpellsCostSacrificePerManaSymbol { color, sacrifice } =
            effect.modifier
            && crate::effects::applies_to(state, effect, &spell)
        {
            extend_sacrifices_per_mana_symbol(&mut parts, &face.mana_cost, color, sacrifice);
        }
    }
    parts
}

pub(crate) fn additional_card_enters_graveyard(
    state: &GameState,
    player: PlayerId,
    card: ObjectId,
) -> bool {
    let destination = ZoneLocation::Graveyard(player);
    state
        .object(card)
        .is_some_and(|object| object.is_card() && object.owner == player)
        && crate::replacement::graveyard_destination(state, card, destination).destination
            == destination
}

/// Whether every exile-from-hand part can be paid with a distinct card.
/// `chosen` holds the answers to the leading parts, in cost order.
pub(crate) fn pitch_costs_payable(
    state: &GameState,
    player: PlayerId,
    card: ObjectId,
    parts: &[CostPart],
    chosen: &[ObjectId],
) -> bool {
    let menus: Vec<Vec<_>> = parts
        .iter()
        .filter_map(|part| match part {
            CostPart::ExileFromHand(filter) => Some(*filter),
            _ => None,
        })
        .skip(chosen.len())
        .map(|filter| {
            super::pitchable(state, player, card, filter)
                .into_iter()
                .filter(|id| !chosen.contains(id))
                .collect()
        })
        .collect();
    let mut candidates: Vec<_> = menus.iter().flatten().copied().collect();
    candidates.sort_unstable();
    candidates.dedup();
    preferred_assignment(&menus, candidates).is_some()
}

/// Augmenting paths match cards to cost parts. Visiting graveyard-bound cards
/// first maximizes their count; later augmentations preserve already matched
/// cards. This avoids enumerating combinations of a large battlefield.
pub(crate) fn additional_payment_capacity(
    state: &GameState,
    player: PlayerId,
    card: ObjectId,
    face: &'static FaceDef,
    chosen: &[ObjectId],
) -> Option<usize> {
    additional_payment_capacity_for(state, player, card, face, CostChoice::default(), chosen)
}

pub(crate) fn additional_payment_capacity_for(
    state: &GameState,
    player: PlayerId,
    card: ObjectId,
    face: &'static FaceDef,
    choice: impl Into<CostChoice>,
    chosen: &[ObjectId],
) -> Option<usize> {
    additional_payment_capacity_for_x(state, player, card, face, choice, 0, chosen)
}

static FORAGE_FOOD_FILTER: Filter =
    Filter::HasSubtype(baylee_core::generated::subtypes::artifact::FOOD);
static FORAGE_FOOD_PART: CostPart = CostPart::Sacrifice(&FORAGE_FOOD_FILTER);
static FORAGE_GY_PART: CostPart = CostPart::ExileFromGraveyard(&Filter::Any);

/// Walk `parts` against the flat `chosen` answers gathered so far in
/// `CastWizard::cost_objects`, returning the unanswered tail (where a partially
/// answered graveyard [`CostPart::Forage`] expands its remaining 1–2 graveyard
/// picks into [`FORAGE_GY_PART`]).
pub(crate) fn remaining_spell_card_costs(
    state: &GameState,
    parts: &[CostPart],
    chosen: &[ObjectId],
) -> SmallVec<[CostPart; 4]> {
    let mut cursor = 0usize;
    let mut tail = SmallVec::new();
    for &part in parts {
        if matches!(part, CostPart::Forage) {
            if cursor < chosen.len() {
                if state
                    .object(chosen[cursor])
                    .is_some_and(|o| o.zone == crate::zone::Zone::Battlefield)
                {
                    cursor += 1;
                } else {
                    let answered_gy = (chosen.len() - cursor).min(3);
                    cursor += answered_gy;
                    for _ in answered_gy..3 {
                        tail.push(FORAGE_GY_PART);
                    }
                }
            } else {
                tail.push(CostPart::Forage);
            }
        } else if cursor < chosen.len() {
            cursor += 1;
        } else {
            tail.push(part);
        }
    }
    tail
}

fn expand_forage_branches(tail: &[CostPart], branch_mask: u32) -> SmallVec<[CostPart; 6]> {
    let mut out = SmallVec::new();
    let mut forage_idx = 0u32;
    for &part in tail {
        if matches!(part, CostPart::Forage) {
            let use_graveyard = (branch_mask & (1u32 << forage_idx)) != 0;
            forage_idx += 1;
            if use_graveyard {
                out.extend_from_slice(&[FORAGE_GY_PART, FORAGE_GY_PART, FORAGE_GY_PART]);
            } else {
                out.push(FORAGE_FOOD_PART);
            }
        } else {
            out.push(part);
        }
    }
    out
}

fn fixed_spell_resources_payable(
    state: &GameState,
    player: PlayerId,
    card: ObjectId,
    face: &'static FaceDef,
    choice: CostChoice,
    chosen: &[ObjectId],
) -> bool {
    let life = crate::engine::cast_wizard::fixed_life_cost(face, choice);
    if !state.can_pay_life_to_act(player, life) {
        return false;
    }
    let energy = crate::engine::cast_wizard::fixed_energy_cost(face, choice);
    if u32::from(state.players[usize::from(player.get())].energy) < energy {
        return false;
    }
    let top_exile: usize = crate::engine::cast_wizard::wizard_cost_parts(face, choice)
        .filter_map(|part| match part {
            CostPart::ExileTopOfLibrary(n) => Some(usize::from(*n)),
            _ => None,
        })
        .sum();
    let deeds: Vec<CostPart> = crate::engine::cast_wizard::wizard_cost_parts(face, choice)
        .copied()
        .collect();
    if !crate::engine::cost_deeds::payable(state, player, card, &deeds) {
        return false;
    }
    if top_exile > 0 && state.zones.list(ZoneLocation::Library(player)).len() < top_exile {
        return false;
    }
    !crate::engine::cast_wizard::wizard_mandatory_parts(face, choice)
        .any(|part| matches!(part, CostPart::DiscardLastDrawnThisTurn))
        || state
            .last_drawn_in_hand(player)
            .is_some_and(|drawn| drawn != card && !chosen.contains(&drawn))
}

pub(crate) fn additional_payment_capacity_for_x(
    state: &GameState,
    player: PlayerId,
    card: ObjectId,
    face: &'static FaceDef,
    choice: impl Into<CostChoice>,
    x: u32,
    chosen: &[ObjectId],
) -> Option<usize> {
    let choice = choice.into();
    let (total_eithers, _) = crate::engine::cast_wizard::next_either_cost(face, choice);
    let total_eithers = total_eithers.min(8);
    if choice.either_decided < total_eithers {
        return undecided_either_capacity(
            state,
            player,
            card,
            face,
            choice,
            total_eithers,
            x,
            chosen,
        );
    }
    settled_additional_payment_capacity(state, player, card, face, choice, x, chosen)
}

#[allow(clippy::too_many_arguments)]
fn undecided_either_capacity(
    state: &GameState,
    player: PlayerId,
    card: ObjectId,
    face: &'static FaceDef,
    choice: CostChoice,
    total_eithers: u8,
    x: u32,
    chosen: &[ObjectId],
) -> Option<usize> {
    let undecided = total_eithers - choice.either_decided;
    let mut best: Option<usize> = None;
    for rest in 0..(1_u8 << undecided) {
        let mut sub = choice;
        sub.either_decided = total_eithers;
        sub.either_first_mask = choice.either_first_mask | (rest << choice.either_decided);
        if let Some(cap) =
            settled_additional_payment_capacity(state, player, card, face, sub, x, chosen)
        {
            best = Some(best.map_or(cap, |prev| prev.max(cap)));
        }
    }
    best
}

fn moved_permanents_for_counter_costs(
    state: &GameState,
    choice: CostChoice,
    expanded: &[CostPart],
    assignments: &[ObjectId],
    parts: &[CostPart],
    chosen: &[ObjectId],
) -> SmallVec<[ObjectId; 4]> {
    let mut moved_permanents: SmallVec<[ObjectId; 4]> = SmallVec::new();
    if let Some(emerge) = choice.emerge_sacrifice {
        moved_permanents.push(emerge);
    }
    if let Some(ret) = choice.returned {
        moved_permanents.push(ret);
    }
    for (&part, &assigned) in expanded.iter().zip(assignments.iter()) {
        if (matches!(
            part,
            CostPart::Sacrifice(_)
                | CostPart::SacrificeX(_)
                | CostPart::ExilePermanent(_)
                | CostPart::ReturnToHand(_)
        ) || (matches!(part, CostPart::BeholdAndExile(_))
            && state
                .object(assigned)
                .is_some_and(|o| o.zone == crate::zone::Zone::Battlefield)))
            && !moved_permanents.contains(&assigned)
        {
            moved_permanents.push(assigned);
        }
    }
    let mut cursor = 0_usize;
    for &part in parts {
        if cursor >= chosen.len() {
            break;
        }
        if matches!(part, CostPart::Forage) {
            if state
                .object(chosen[cursor])
                .is_some_and(|o| o.zone == crate::zone::Zone::Battlefield)
            {
                if !moved_permanents.contains(&chosen[cursor]) {
                    moved_permanents.push(chosen[cursor]);
                }
                cursor += 1;
            } else {
                cursor = cursor.saturating_add(3).min(chosen.len());
            }
        } else {
            if (matches!(
                part,
                CostPart::Sacrifice(_)
                    | CostPart::SacrificeX(_)
                    | CostPart::ExilePermanent(_)
                    | CostPart::ReturnToHand(_)
            ) || (matches!(part, CostPart::BeholdAndExile(_))
                && state
                    .object(chosen[cursor])
                    .is_some_and(|o| o.zone == crate::zone::Zone::Battlefield)))
                && !moved_permanents.contains(&chosen[cursor])
            {
                moved_permanents.push(chosen[cursor]);
            }
            cursor += 1;
        }
    }
    moved_permanents
}

#[allow(clippy::too_many_lines)] // exhaustive over additional-payment CostPart kinds
fn settled_additional_payment_capacity(
    state: &GameState,
    player: PlayerId,
    card: ObjectId,
    face: &'static FaceDef,
    choice: CostChoice,
    x: u32,
    chosen: &[ObjectId],
) -> Option<usize> {
    if !fixed_spell_resources_payable(state, player, card, face, choice, chosen) {
        return None;
    }
    let parts = crate::engine::cast_wizard::additional_card_costs_for_x(
        state, player, card, face, choice, x,
    );
    let tail = remaining_spell_card_costs(state, &parts, chosen);
    let unanswered_forages = u32::try_from(
        tail.iter()
            .filter(|p| matches!(p, CostPart::Forage))
            .count(),
    )
    .unwrap_or(0)
    .min(8);
    let branches = 1u32 << unanswered_forages;
    let random = crate::engine::cast_wizard::wizard_cost_parts(face, choice)
        .filter(|part| matches!(part, CostPart::DiscardRandom))
        .count();
    let discards_hand = crate::engine::cast_wizard::wizard_mandatory_parts(face, choice)
        .any(|p| matches!(p, CostPart::DiscardHand));
    let teamwork_needed: u32 = crate::engine::cast_wizard::wizard_cost_parts(face, choice)
        .filter_map(|part| match part {
            CostPart::Teamwork(total) => Some(u32::from(*total)),
            _ => None,
        })
        .sum();
    let mut best: Option<usize> = None;
    for mask in 0..branches {
        let expanded = expand_forage_branches(&tail, mask);
        let menus: Vec<Vec<_>> = expanded
            .iter()
            .map(|part| {
                crate::engine::cost_wizard::options(state, player, card, part)
                    .into_iter()
                    .filter(|id| {
                        *id != card
                            && Some(*id) != choice.emerge_sacrifice
                            && Some(*id) != choice.returned
                            && !chosen.contains(id)
                    })
                    .collect()
            })
            .collect();
        let mut cards: Vec<_> = menus.iter().flatten().copied().collect();
        cards.sort_unstable();
        cards.dedup();
        let mut candidates: Vec<_> = cards
            .into_iter()
            .map(|id| (id, additional_card_enters_graveyard(state, player, id)))
            .collect();
        candidates.sort_by_key(|(_, enters_graveyard)| !enters_graveyard);
        // The creatures teamwork can tap are the ones the other costs leave,
        // so those take the least power they can.
        if teamwork_needed > 0 {
            candidates.sort_by_key(|(id, _)| {
                state
                    .object(*id)
                    .and_then(|object| object.characteristics().power)
                    .map_or(0, |power| power.max(0))
            });
        }
        let Some(assignments) = preferred_assignment(&menus, candidates.iter().map(|(id, _)| *id))
        else {
            continue;
        };
        let moved_permanents = moved_permanents_for_counter_costs(
            state,
            choice,
            &expanded,
            &assignments,
            &parts,
            chosen,
        );
        if !crate::engine::cost_wizard::counter_remove::spell_counter_costs_payable(
            state,
            player,
            card,
            face,
            choice,
            x,
            &moved_permanents,
        ) {
            continue;
        }
        let mut paid: Vec<_> = chosen.iter().copied().chain(assignments).collect();
        let evidence_needed: u32 = crate::engine::cast_wizard::wizard_cost_parts(face, choice)
            .filter_map(|part| match part {
                CostPart::CollectEvidence(mv) => Some(u32::from(*mv)),
                _ => None,
            })
            .sum();
        if evidence_needed > 0 {
            let avail_mv: u32 = state
                .zones
                .list(ZoneLocation::Graveyard(player))
                .iter()
                .filter(|&&id| id != card && !paid.contains(&id))
                .filter_map(|&id| state.object(id).filter(|o| o.is_card()))
                .fold(0u32, |acc, o| {
                    acc.saturating_add(o.characteristics().mana_value())
                });
            if avail_mv < evidence_needed {
                continue;
            }
        }
        if teamwork_needed > 0
            && !crate::engine::cast_wizard::teamwork_reachable(
                state,
                player,
                card,
                teamwork_needed,
                &paid
                    .iter()
                    .copied()
                    .chain(choice.emerge_sacrifice)
                    .chain(choice.returned)
                    .collect::<Vec<_>>(),
            )
        {
            continue;
        }
        if random > 0 {
            let left = state
                .zones
                .list(ZoneLocation::Hand(player))
                .iter()
                .filter(|id| **id != card && !paid.contains(id))
                .count();
            if left < random {
                continue;
            }
        }
        if discards_hand {
            paid.extend(
                state
                    .zones
                    .list(ZoneLocation::Hand(player))
                    .iter()
                    .copied()
                    .filter(|id| *id != card),
            );
        }
        paid.sort_unstable();
        paid.dedup();
        let cap = paid
            .into_iter()
            .filter(|id| additional_card_enters_graveyard(state, player, *id))
            .count();
        best = Some(best.map_or(cap, |prev| prev.max(cap)));
    }
    best
}

/// Whether every menu can name a permanent of its own, each used once.
pub(crate) fn distinct_answers_exist(menus: &[Vec<ObjectId>]) -> bool {
    let mut candidates: Vec<_> = menus.iter().flatten().copied().collect();
    candidates.sort_unstable();
    candidates.dedup();
    preferred_assignment(menus, candidates).is_some()
}

/// The left-side subsets matchable to distinct cost parts form a transversal
/// matroid. Processing preferred cards first therefore maximizes their number
/// among complete matchings: augmentation never drops a previously matched card.
/// The caller supplies distinct candidates in descending preference order.
fn preferred_assignment(
    menus: &[Vec<ObjectId>],
    candidates: impl IntoIterator<Item = ObjectId>,
) -> Option<Vec<ObjectId>> {
    let mut assignments = vec![None; menus.len()];
    let mut visited = vec![false; menus.len()];
    let mut matched = 0;
    for candidate in candidates {
        if matched == menus.len() {
            break;
        }
        visited.fill(false);
        matched += usize::from(augment(candidate, menus, &mut assignments, &mut visited));
    }
    assignments.into_iter().collect()
}

fn augment(
    card: ObjectId,
    menus: &[Vec<ObjectId>],
    assignments: &mut [Option<ObjectId>],
    visited: &mut [bool],
) -> bool {
    for index in 0..menus.len() {
        if visited[index] || !menus[index].contains(&card) {
            continue;
        }
        visited[index] = true;
        if assignments[index].is_none_or(|old| augment(old, menus, assignments, visited)) {
            assignments[index] = Some(card);
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brute_force_capacity(menus: &[Vec<ObjectId>], preferred: u32, used: u32) -> Option<usize> {
        let Some((menu, rest)) = menus.split_first() else {
            return Some(0);
        };
        menu.iter()
            .filter_map(|card| {
                let bit = 1 << card.slot();
                if used & bit != 0 {
                    return None;
                }
                brute_force_capacity(rest, preferred, used | bit)
                    .map(|other| other + usize::from(preferred & bit != 0))
            })
            .max()
    }

    #[test]
    fn sacrifice_count_includes_each_matching_symbol_once() {
        let cost = baylee_core::mana!("{W}{B}{B/G}{2/B}{B/P}{B/G/P}{W/B}{C}");
        let mut parts = SmallVec::new();
        extend_sacrifices_per_mana_symbol(&mut parts, &cost, Color::Black, &Filter::LAND);
        assert_eq!(parts.len(), 6);
        assert!(
            parts
                .iter()
                .all(|part| *part == CostPart::Sacrifice(&Filter::LAND))
        );
        parts.clear();
        extend_sacrifices_per_mana_symbol(&mut parts, &cost, Color::White, &Filter::LAND);
        assert_eq!(parts.len(), 2);
    }

    #[test]
    fn additional_cost_matching_is_optimal_for_every_small_graph() {
        // Every graph on up to four cards and three costs, and every subset
        // of cards whose payments enter the graveyard. Brute force assigns
        // each cost independently, without augmenting paths or greedy choices.
        for card_count in 0_u32..=4 {
            for cost_count in 0_u32..=3 {
                for edges in 0_u32..(1 << (card_count * cost_count)) {
                    let menus: Vec<Vec<_>> = (0..cost_count)
                        .map(|cost| {
                            (0..card_count)
                                .filter(|card| edges & (1 << (cost * card_count + card)) != 0)
                                .map(|card| ObjectId::new(card, 0))
                                .collect()
                        })
                        .collect();
                    for preferred in 0_u32..(1 << card_count) {
                        let mut cards: Vec<_> =
                            (0..card_count).map(|card| ObjectId::new(card, 0)).collect();
                        cards.sort_by_key(|card| preferred & (1 << card.slot()) == 0);
                        let expected = brute_force_capacity(&menus, preferred, 0);
                        let actual = preferred_assignment(&menus, cards);
                        if let Some(assignment) = &actual {
                            assert_eq!(assignment.len(), menus.len());
                            for (index, card) in assignment.iter().enumerate() {
                                assert!(menus[index].contains(card));
                                assert!(!assignment[..index].contains(card));
                            }
                        }
                        let capacity = actual.map(|assignment| {
                            assignment
                                .into_iter()
                                .filter(|card| preferred & (1 << card.slot()) != 0)
                                .count()
                        });
                        assert_eq!(
                            capacity, expected,
                            "cards={card_count}, costs={cost_count}, edges={edges:#b}, preferred={preferred:#b}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn additional_cost_matching_follows_long_augmenting_paths() {
        let cards: Vec<_> = (0..64).map(|slot| ObjectId::new(slot, 0)).collect();
        // The last candidate can pay only the first cost and displaces all
        // 63 preceding cards along one successful augmenting path.
        let mut menus = vec![vec![cards[0], cards[63]]];
        menus.extend(cards[..63].windows(2).map(<[ObjectId]>::to_vec));
        menus.push(vec![cards[62]]);
        let assignment = preferred_assignment(&menus, cards.iter().copied()).unwrap();
        assert_eq!(assignment.len(), 64);
        for (index, card) in assignment.iter().enumerate() {
            assert!(menus[index].contains(card));
            assert!(!assignment[..index].contains(card));
        }
        // An extra cost cannot reuse the card that already paid the last one.
        menus.push(vec![cards[0]]);
        assert!(preferred_assignment(&menus, cards).is_none());
    }
}
