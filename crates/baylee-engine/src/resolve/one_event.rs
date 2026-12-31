//! Some older definitions spell one instruction as a list of operations.
//! Use the same group operations as the reader before applying replacements
//! (CR 608.2c, 614.1a). Never combine successive modes or distinct branches.

use baylee_cards_dsl::{
    Amount, ChooseMove, ChooseZone, Effect, PlayerRel, RevealUntilFound, RevealUntilRest,
    SearchDest, TargetSlot, TargetSpec,
};

use super::{GameState, Resolution};
use crate::event::Cause;
use crate::zone::{ZoneLocation, ZonePosition};

/// "Exile this, all … and all … cards in graveyards." Read both sets
/// while the source and its counters are still there (CR 608.2f, 608.2h).
pub(super) fn exile_together(state: &mut GameState, res: &mut Resolution) -> bool {
    let [
        Effect::ExileSource,
        Effect::ExileAll {
            filter,
            linked: false,
        },
        Effect::ChooseCardEx {
            chooser: PlayerRel::You,
            zone: zone @ ChooseZone::Graveyard(PlayerRel::EachPlayer),
            filter: cards,
            min: 0,
            max: Amount::Fixed(0),
            reveal_chosen: false,
            movement: ChooseMove::None,
            not_chosen_movement: ChooseMove::Exile,
            then: &[],
            for_unchosen: &[],
        },
        ..,
    ] = res.effects[res.pc..]
    else {
        return false;
    };
    if cards != filter {
        return false;
    }
    let source = super::subjects::moving_source(state, res).map(|r| r.object);
    let mut objects: Vec<_> = source
        .into_iter()
        .chain(state.battlefield_seen().filter(|&id| {
            Some(id) != source
                && state.object_in_range(res.controller, id)
                && state
                    .object(id)
                    .is_some_and(|o| super::library_place::swept(state, res, filter, o))
        }))
        .collect();
    objects.extend(
        super::wave13a::collect_choose_zone_candidates(state, res, zone, cards, res.controller)
            .into_iter()
            .map(|(id, _, _)| id),
    );
    for id in objects {
        let Some(object) = state.object_mut(id) else {
            continue;
        };
        let owner = object.owner;
        if object.is_card() {
            object.kind = crate::object::ObjectKind::Card;
        }
        let _ = state.move_object(
            id,
            ZoneLocation::Exile(owner),
            ZonePosition::Top,
            Cause::Effect,
        );
    }
    res.pc += 2;
    true
}

pub(super) fn program(effects: &'static [Effect]) -> Option<Vec<Effect>> {
    use Effect::{
        CreateToken, CreateTokenForTargetController, Destroy, DestroyTargetSlots, RevealTopAndSort,
    };
    let grouped = match effects {
        [CreateToken { token }, other] if effects[0] == *other => Effect::CreateTokenN {
            token,
            amount: Amount::Fixed(2),
        },
        [
            Effect::CounterTargetSpell,
            CreateTokenForTargetController { token },
            other,
        ] if effects[1] == *other => {
            return Some(vec![
                effects[0],
                Effect::CreateTokensFor {
                    player: PlayerRel::ControllerOfTarget,
                    token,
                    amount: Amount::Fixed(2),
                },
            ]);
        }
        [
            Destroy {
                target,
                no_regen: false,
            },
            Destroy {
                target: TargetSpec::ThisObject,
                no_regen: false,
            },
        ] => DestroyTargetSlots {
            targets: match target {
                TargetSpec::EventObject => &[TargetSlot::EventObject, TargetSlot::This],
                TargetSpec::Object(_) => &[TargetSlot::First, TargetSlot::This],
                _ => return None,
            },
            no_regen: false,
        },
        [
            Destroy {
                target: TargetSpec::Object(_),
                no_regen: false,
            },
            DestroyTargetSlots {
                targets: [TargetSlot::Second],
                no_regen: false,
            },
        ] => DestroyTargetSlots {
            targets: &[TargetSlot::First, TargetSlot::Second],
            no_regen: false,
        },
        [
            RevealTopAndSort {
                filter,
                matched: SearchDest::Hand,
                otherwise: SearchDest::Graveyard,
            },
            _,
            _,
            _,
        ] if effects[1..].iter().all(|effect| *effect == effects[0]) => Effect::RevealUntilThen {
            library: PlayerRel::You,
            filter,
            count: Amount::Fixed(4),
            max_revealed: Some(Amount::Fixed(4)),
            exile_while_revealing: false,
            found: RevealUntilFound::Hand,
            rest: RevealUntilRest::Graveyard,
            then: &[],
        },
        [
            Effect::GraveyardToHand { .. },
            Effect::WithSecondTarget([Effect::GraveyardToHand { .. }]),
            rest @ ..,
        ] => {
            let mut out = vec![Effect::WithAllTargets(&effects[..1])];
            out.extend_from_slice(rest);
            return Some(out);
        }
        _ => return None,
    };
    Some(vec![grouped])
}
