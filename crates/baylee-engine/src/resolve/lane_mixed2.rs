//! Effects of the lane "mixed2".

use super::{Resolution, players_of};
use crate::object::ObjectKind;
use crate::state::GameState;
use crate::zone::ZoneLocation;
use baylee_cards_dsl::{Duration, Modifier, PlayerRel, SearchDest};
use baylee_core::ids::{ObjectId, PlayerId};

/// "Exile all but the bottom card of target player's library": the cards are
/// fixed for every library before the first of them moves, and a library with
/// no more than `keep` cards loses none.
pub(super) fn exile_all_but_bottom(
    state: &mut GameState,
    res: &Resolution,
    who: PlayerRel,
    keep: u32,
    face_down: bool,
) {
    let keep = usize::try_from(keep).unwrap_or(usize::MAX);
    let cards: Vec<(PlayerId, ObjectId)> = players_of(who, state, res.controller, res)
        .into_iter()
        .flat_map(|player| {
            let library = state.zones.list(ZoneLocation::Library(player));
            // The top of a library is the end of its list.
            library
                .iter()
                .skip(keep)
                .rev()
                .map(move |&card| (player, card))
                .collect::<Vec<_>>()
        })
        .collect();
    for (player, card) in cards {
        if face_down {
            super::hidden_exile::exile_unseen(state, res, card);
        } else {
            super::search::put_found(state, player, card, SearchDest::Exile);
        }
    }
}

/// "… don't untap during their next untap step".
pub(super) fn dont_untap_next(
    state: &mut GameState,
    res: &Resolution,
    who: PlayerRel,
    filter: &'static baylee_cards_dsl::Filter,
) {
    for player in players_of(who, state, res.controller, res) {
        let timestamp = state.next_timestamp();
        state.effects.register(crate::effects::ContinuousEffect {
            id: baylee_core::ids::EffectId::new(0),
            source: Some(res.source),
            controller: player,
            origin: crate::effects::EffectOrigin::Resolution,
            layer: Modifier::DoesNotUntap.layer(),
            timestamp,
            duration: Duration::UntilYourNextUntapStep,
            filter: crate::effects::EffectFilter::Dsl(filter),
            modifier: Modifier::DoesNotUntap,
        });
    }
}

/// "[Player] gets an emblem with …": owned and controlled by whoever gets it
/// (CR 114.2).
pub(super) fn create_emblem(
    state: &mut GameState,
    res: &Resolution,
    player: PlayerId,
    abilities: &'static [baylee_cards_dsl::AbilityDef],
) {
    let name = match state.object(res.source) {
        Some(o) => o.base.name,
        None => state.names.intern("emblem"),
    };
    let id = state.create_bare(
        player,
        ObjectKind::Emblem,
        name,
        ZoneLocation::Command(player),
    );
    if let Some(obj) = state.object_mut(id) {
        // No card prints an emblem's list.
        obj.take_abilities(crate::object::AbilityList {
            acquisition: 0,
            token: None,
            abilities: abilities.into(),
            printed: None,
        });
    }
}

/// "Activate only if …" on a loyalty ability (CR 602.5b): whether what its first
/// effect asks for holds.
pub(crate) fn activation_allowed(
    state: &GameState,
    you: PlayerId,
    source: ObjectId,
    effects: &[baylee_cards_dsl::Effect],
) -> bool {
    match effects.first() {
        Some(baylee_cards_dsl::Effect::ActivateOnlyIf { condition }) => {
            crate::eval::condition_holds(state, you, source, *condition)
        }
        _ => true,
    }
}
