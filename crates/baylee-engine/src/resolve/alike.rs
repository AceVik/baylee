//! Cards moved earlier in a resolution that share a color or a name with
//! another of them ([`ThisWay::Alike`]).

use baylee_cards_dsl::{Likeness, ThisWay};
use baylee_core::ids::{ObjectId, PlayerId};

use super::Resolution;
use crate::eval;
use crate::event::GameEvent;
use crate::object::GameObject;
use crate::state::GameState;
use crate::zone::Zone;

/// How many of the cards `of` names are alike another of them. A card is
/// read where it is now, a public zone (CR 701.17c), and counted once.
pub(super) fn count(
    state: &GameState,
    res: &Resolution,
    of: &ThisWay,
    by: Likeness,
    only: Option<PlayerId>,
) -> u32 {
    let mut cards: Vec<ObjectId> = Vec::new();
    for entry in super::this_way::entries(state, res) {
        let GameEvent::ZoneChanged {
            object, from, to, ..
        } = entry.event
        else {
            continue;
        };
        let ((ThisWay::Milled(filter), Zone::Library, Zone::Graveyard)
        | (
            ThisWay::ExiledFromLibrary(filter) | ThisWay::Exiled(filter),
            Zone::Library,
            Zone::Exile,
        )) = (of, from, to)
        else {
            continue;
        };
        if !cards.contains(&object)
            && state.object(object).is_some_and(|card| {
                only.is_none_or(|player| player == card.owner)
                    && eval::matches_with_context(
                        filter,
                        state,
                        card,
                        res.controller,
                        res.rule_context(),
                    )
            })
        {
            cards.push(object);
        }
    }
    let cards: Vec<&GameObject> = cards.iter().filter_map(|&id| state.object(id)).collect();
    let alike = |a: &GameObject, b: &GameObject| match by {
        Likeness::Color => a
            .characteristics()
            .colors
            .intersects(b.characteristics().colors),
        Likeness::Name => {
            a.characteristics().name != crate::state::NAMELESS
                && a.characteristics().name == b.characteristics().name
        }
    };
    let count = cards
        .iter()
        .filter(|a| cards.iter().any(|b| a.id != b.id && alike(a, b)))
        .count();
    u32::try_from(count).unwrap_or(u32::MAX)
}
