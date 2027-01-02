//! Airbend (`Effect::Airbend`, CR 701.65).

#[allow(clippy::wildcard_imports)] // the interpreter vocabulary
use super::*;
use crate::effects::{ContinuousEffect, EffectFilter, EffectOrigin};
use baylee_cards_dsl::{
    AltCastPrice, AltCastZones, Duration, Modifier, MoveSubject, ZonePlayCastRider, ZonePlayGrant,
    ZonePlayManaSpending, ZoneRef, ZoneSel,
};

/// "Its owner may cast it by paying {2} rather than paying its mana cost."
/// The effect is controlled by the owner, whom "you" then names.
const CAST_FOR_TWO: Modifier = Modifier::ZonePlayGrant(ZonePlayGrant {
    who: PlayerRel::You,
    zones: AltCastZones::Zones(&[ZoneRef::Exile]),
    grant_zone_permission: true,
    allow_lands: false,
    with_flash: false,
    max_mana_value: None,
    once_per_turn: false,
    price: AltCastPrice::Mana(baylee_core::mana!("{2}")),
    mana_spending: ZonePlayManaSpending::Exact,
    rider: ZonePlayCastRider::None,
    your_turn_only: false,
    as_sorcery_only: false,
    mana_cost_must_contain: None,
});

pub(super) fn airbend(state: &mut GameState, res: &Resolution, what: MoveSubject) {
    let leaving: Vec<ObjectId> = match what {
        MoveSubject::Target(target) => zones::moving_objects(state, res, target).into_vec(),
        MoveSubject::SourceAndTargets(target) => {
            super::reanimation::source_and_targets(state, res, target).into_vec()
        }
        // Nothing airbends a card that has left.
        MoveSubject::EventObjectWhereItWent => vec![],
        // Permanents: nothing airbends every spell on the stack.
        MoveSubject::AllInZone { zone, filter } => {
            debug_assert_eq!(zone, ZoneSel::Battlefield);
            state
                .battlefield_seen()
                .filter(|&id| {
                    state.object(id).is_some_and(|object| {
                        eval::matches_with_context(
                            filter,
                            state,
                            object,
                            res.controller,
                            res.rule_context(),
                        )
                    })
                })
                .collect()
        }
    };
    // Everything is read before anything leaves: they go at the same time,
    // and what watches others go was still there (CR 603.10a).
    let leaving: Vec<_> = leaving
        .into_iter()
        .filter_map(|id| {
            let object = state.object(id).filter(|object| {
                matches!(
                    object.zone,
                    crate::zone::Zone::Battlefield | crate::zone::Zone::Stack
                ) && !object.status.contains(crate::object::Status::PHASED_OUT)
            })?;
            let (owner, version) = (object.owner, object.version);
            let cards = state.merged_components(id);
            Some((id, version, owner, cards, state.departure_snapshot(id)))
        })
        .collect();
    for (id, version, owner, cards, departure) in leaving {
        if state
            .object(id)
            .is_none_or(|object| object.version != version)
        {
            continue;
        }
        let _ = state.move_object_with_departure(
            id,
            ZoneLocation::Exile(owner),
            ZonePosition::Top,
            Cause::Effect,
            departure,
        );
        for card in cards {
            let Some(exiled) = state
                .object(card)
                .filter(|object| object.is_card() && object.zone == crate::zone::Zone::Exile)
            else {
                continue;
            };
            let filter = EffectFilter::ObjectIs(card, exiled.version);
            let controller = exiled.owner;
            let timestamp = state.next_timestamp();
            state.effects.register(ContinuousEffect {
                id: baylee_core::ids::EffectId::new(0),
                source: Some(res.source),
                controller,
                origin: EffectOrigin::Resolution,
                layer: CAST_FOR_TWO.layer(),
                timestamp,
                duration: Duration::Indefinitely,
                filter,
                modifier: CAST_FOR_TWO,
            });
        }
    }
}
