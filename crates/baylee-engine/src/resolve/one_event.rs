//! Some older definitions spell one instruction as a list of operations.
//! Use the same group operations as the reader before applying replacements
//! (CR 608.2c, 614.1a). Never combine successive modes or distinct branches.

use baylee_cards_dsl::{
    Amount, Effect, PlayerRel, RevealUntilFound, RevealUntilRest, SearchDest, TargetSlot,
    TargetSpec,
};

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
