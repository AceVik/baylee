//! Strict raw ordering of simultaneous triggers from the seat's authorized question.
use crate::cardstructure::refs::stack_ability_ref;
use crate::features4::{Candidate4, EncodedState4};
use baylee_core::ids::ObjectId;
use baylee_engine::choice::{ArrangePile, ArrangePlace, ArrangePrompt, Pending, PlayerAction};
use baylee_view::{OrderedTrigger, StackItem};

const MAX_EXACT_TRIGGERS: usize = 6;

/// Reconstruct only strict E11 ordering choices that require neural scoring.
/// A provably equivalent order is answered before asking the network.
#[must_use]
pub fn strict_orderings11(
    state: &EncodedState4,
    pending: &Pending,
    visible: &[OrderedTrigger],
) -> Option<Vec<Candidate4>> {
    if forced(pending, visible).is_some() {
        return None;
    }
    candidates(state, pending, visible, super::abi::cand_width(11))
}
// Keep the scores on the existing two- through five-trigger menus comparable.
const ORIGINAL_RANK_SCALE: usize = 5;

fn offered<'a>(pending: &Pending, visible: &'a [OrderedTrigger]) -> Option<&'a [OrderedTrigger]> {
    let Pending::Arrange {
        cards,
        piles,
        prompt: ArrangePrompt::TriggerOrder,
        ..
    } = pending
    else {
        return None;
    };
    if cards.is_empty()
        || piles.as_slice()
            != [ArrangePile::all_of(
                ArrangePlace::Stack,
                u32::try_from(cards.len()).ok()?,
            )]
        || cards.len() != visible.len()
        || !cards.iter().enumerate().all(|(index, id)| {
            visible[index].handle == *id
                && matches!(visible[index].item, StackItem::Ability { .. })
                && !cards[..index].contains(id)
        })
    {
        return None;
    }
    Some(visible)
}

/// All offered entries in one engine-proven equivalence class have just one effect.
pub(crate) fn forced(pending: &Pending, visible: &[OrderedTrigger]) -> Option<PlayerAction> {
    let visible = offered(pending, visible)?;
    visible
        .iter()
        .all(|row| row.twin == visible[0].twin)
        .then(|| PlayerAction::Arrange {
            piles: vec![visible.iter().map(|row| row.handle).collect()],
        })
}

pub(super) fn supports_neural(pending: &Pending, visible: &[OrderedTrigger]) -> bool {
    offered(pending, visible).is_some_and(|rows| (2..=MAX_EXACT_TRIGGERS).contains(&rows.len()))
}

/// Each candidate is a complete permutation. The first entry resolves first.
#[allow(clippy::cast_precision_loss)] // at most six triggers and their ranks
pub(super) fn candidates(
    state: &EncodedState4,
    pending: &Pending,
    visible: &[OrderedTrigger],
    width: usize,
) -> Option<Vec<Candidate4>> {
    let visible = offered(pending, visible)?;
    if !(2..=MAX_EXACT_TRIGGERS).contains(&visible.len()) {
        return None;
    }
    let mut order: Vec<_> = (0..visible.len()).collect();
    let mut candidates = Vec::new();
    let rank_scale = visible.len().max(ORIGINAL_RANK_SCALE) as f32;
    permutations(&mut order, 0, &mut |order| {
        let first = &visible[order[0]];
        let mut candidate = Candidate4::default();
        // The net's own row width: later columns of an E11 row stay zero.
        candidate.feat.resize(width, 0.0);
        candidate.feat[15] = 1.0; // Arrange
        candidate.feat[22] = visible.len() as f32 / rank_scale;
        // Encode the rank of each offered trigger, even below the first.
        for (rank, &index) in order.iter().enumerate() {
            candidate.feat[24 + index] = (rank + 1) as f32 / rank_scale;
        }
        if let StackItem::Ability {
            source, ability, ..
        } = first.item
        {
            if let Some(index) = state.find_entity(source) {
                candidate.entity_idx = index as i16;
                candidate.card_id = state.entity_card_ids[index];
            } else if let Some(ability) = ability {
                candidate.card_id = ability.card.get();
            }
        }
        candidate
            .extra_rules
            .extend(stack_ability_ref(&first.item, 7));
        candidate.action = Some(PlayerAction::Arrange {
            piles: vec![
                order
                    .iter()
                    .map(|&index| visible[index].handle)
                    .collect::<Vec<ObjectId>>(),
            ],
        });
        candidates.push(candidate);
    });
    Some(candidates)
}

fn permutations(order: &mut [usize], first: usize, emit: &mut impl FnMut(&[usize])) {
    if first == order.len() {
        emit(order);
        return;
    }
    for next in first..order.len() {
        order.swap(first, next);
        permutations(order, first + 1, emit);
        order.swap(first, next);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::ids::{AbilityRef, CardIndex, PlayerId};
    use baylee_view::RulesFace;

    fn fixture(count: u32) -> (Pending, Vec<OrderedTrigger>) {
        let rows: Vec<_> = (0..count)
            .map(|index| {
                let card = CardIndex::new(1 + index);
                OrderedTrigger {
                    handle: ObjectId::queued_trigger(index),
                    item: StackItem::Ability {
                        source: ObjectId::new(index, 0),
                        ability: Some(AbilityRef::new(card, 0)),
                        text: None,
                        rules: Some(RulesFace { card, face: 0 }),
                        token: None,
                    },
                    name: String::new(),
                    twin: index,
                    about_object: None,
                    about_name: None,
                    about_player: None,
                    amount: None,
                    asks_targets: false,
                    modal: false,
                }
            })
            .collect();
        let pending = Pending::Arrange {
            player: PlayerId::new(0),
            cards: rows.iter().map(|row| row.handle).collect(),
            piles: vec![ArrangePile::all_of(ArrangePlace::Stack, count)],
            prompt: ArrangePrompt::TriggerOrder,
        };
        (pending, rows)
    }

    #[test]
    fn strict_trigger_order_represents_each_legal_permutation_and_first_ability() {
        let (pending, mut rows) = fixture(3);
        assert!(forced(&pending, &rows).is_none());
        assert_eq!(
            strict_orderings11(&EncodedState4::default(), &pending, &rows)
                .unwrap()
                .len(),
            6
        );
        let choices = candidates(&EncodedState4::default(), &pending, &rows, 48).unwrap();
        assert_eq!(choices.len(), 6);
        for (index, candidate) in choices.iter().enumerate() {
            let action = candidate.action.as_ref().unwrap();
            assert!(pending.answer_fault(action).is_none());
            assert!(
                !choices[..index]
                    .iter()
                    .any(|other| other.action.as_ref() == Some(action))
            );
            let PlayerAction::Arrange { piles } = action else {
                panic!("arrangement")
            };
            let first = rows
                .iter()
                .position(|row| row.handle == piles[0][0])
                .unwrap();
            assert_eq!(candidate.extra_rules[0].key, format!("a/{}/0/0", first + 1));
            assert_eq!(candidate.feat[24 + first], 0.2);
        }
        assert!(!supports_neural(&pending, &rows[..2]));
        assert!(candidates(&EncodedState4::default(), &pending, &rows[..2], 48).is_none());
        for row in &mut rows {
            row.twin = 0;
        }
        assert!(strict_orderings11(&EncodedState4::default(), &pending, &rows).is_none());
        assert!(
            pending
                .answer_fault(&forced(&pending, &rows).unwrap())
                .is_none()
        );
        rows.swap(0, 1);
        assert!(forced(&pending, &rows).is_none());
    }

    #[test]
    fn all_six_distinct_triggers_are_scored_without_aliasing() {
        let (pending, rows) = fixture(6);
        let choices = candidates(&EncodedState4::default(), &pending, &rows, 48).unwrap();
        assert_eq!(choices.len(), 720);
        let mut orders = std::collections::BTreeSet::new();
        for candidate in choices {
            let action = candidate.action.unwrap();
            assert!(pending.answer_fault(&action).is_none());
            let PlayerAction::Arrange { piles } = action else {
                panic!("arrangement")
            };
            for (rank, id) in piles[0].iter().enumerate() {
                let i = rows.iter().position(|row| row.handle == *id).unwrap();
                assert_eq!(
                    candidate.feat[24 + i],
                    f32::from(u8::try_from(rank + 1).unwrap()) / 6.0
                );
            }
            assert!(orders.insert(piles));
        }
        let (pending, rows) = fixture(7);
        assert!(!supports_neural(&pending, &rows));
        assert!(candidates(&EncodedState4::default(), &pending, &rows, 48).is_none());
    }

    #[test]
    fn orderings_take_the_width_of_the_net_that_asks() {
        let (pending, rows) = fixture(3);
        for encoder in [10, 11] {
            let width = super::super::abi::cand_width(encoder);
            let choices = candidates(&EncodedState4::default(), &pending, &rows, width).unwrap();
            assert!(choices.iter().all(|c| c.feat.len() == width));
        }
        assert_eq!(
            super::super::abi::cand_width(11),
            crate::features11::CAND_FEAT_WIDTH11
        );
        assert!(super::super::abi::cand_width(10) < super::super::abi::cand_width(11));
    }
}
