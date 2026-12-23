//! [`baylee_cards_dsl::Effect::PutFaceDown`]: cards put onto the battlefield
//! face down.
use super::{GameState, ObjectId, PlayerRel, Resolution, ZoneLocation, players_of};
use crate::zone::Zone;
use baylee_cards_dsl::{FaceDownAs, FaceDownCards, Filter};

/// Cards from a library go one at a time when they are manifested or cloaked
/// (CR 701.40e, 701.58e), and the first one that can't enter ends it: it is
/// still the top card. All others enter together.
pub(super) fn put(
    state: &mut GameState,
    res: &mut Resolution,
    cards: FaceDownCards,
    only: &'static Filter,
    under: Option<PlayerRel>,
    (how, tapped): (FaceDownAs, bool),
) {
    let you = res.controller;
    let named = under.map(|rel| players_of(rel, state, you, res).first().copied());
    let mut going = if named == Some(None) {
        Vec::new()
    } else {
        named_cards(state, res, cards)
    };
    going.retain(|&card| {
        state.object(card).is_some_and(|object| {
            object.zone != Zone::Battlefield
                && crate::eval::matches_with_context(only, state, object, you, res.rule_context())
        })
    });
    let one_by_one = !matches!(how, FaceDownAs::Plain(_))
        && going.iter().all(|&card| {
            state
                .object(card)
                .is_some_and(|object| object.zone == Zone::Library)
        });
    if !one_by_one && going.len() > 1 {
        state.entries.stage_simultaneous(&going);
    }
    let mut there = Vec::new();
    for card in going {
        let owner = state.object(card).map_or(you, |object| object.owner);
        let controller = named.flatten().unwrap_or(owner);
        if state.put_face_down(controller, card, how, tapped) {
            there.push(card);
        } else if one_by_one {
            break;
        }
    }
    if there.is_empty() {
        super::remembered::note_captured_empty(res);
    } else {
        res.subject.note_captured_ids(&there);
    }
}

fn named_cards(state: &GameState, res: &Resolution, cards: FaceDownCards) -> Vec<ObjectId> {
    match cards {
        FaceDownCards::Top { library, count } => players_of(library, state, res.controller, res)
            .into_iter()
            .flat_map(|player| {
                let count =
                    super::amount_for_player(&count, state, res.controller, res, player) as usize;
                state
                    .zones
                    .list(ZoneLocation::Library(player))
                    .iter()
                    .rev()
                    .take(count)
                    .copied()
                    .collect::<Vec<_>>()
            })
            .collect(),
        FaceDownCards::Remembered => res
            .subject
            .remembered()
            .into_iter()
            .flatten()
            .map(|card| card.reference)
            .filter(|card| super::subjects::is_current(state, *card))
            .map(|card| card.object)
            .collect(),
        FaceDownCards::Of(defined) => super::wave15b::resolve_defined_objects(state, res, defined)
            .into_iter()
            .map(|card| card.object)
            .collect(),
    }
}
