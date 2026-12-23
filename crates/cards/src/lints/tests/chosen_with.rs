//! [`Effect::ChooseWith`] around the effects it can speak for.

use super::*;
use crate::dsl::Amount;
use crate::dsl::effect::{
    ChooseMove, ChooseZone, ChosenTotal, PeekPickDest, PeekRestDest, PlayerRel,
};

/// Every choice the pool hands to another player or holds to a total is one
/// the effect inside asks at once.
#[test]
fn every_choice_with_terms_is_asked_at_once() {
    let mut wrong = Vec::new();
    let mut read = 0_usize;
    for def in crate::all() {
        let faces = def.faces.iter().flat_map(|f| f.abilities.iter());
        for ability in def.abilities.iter().chain(faces) {
            for (effects, _, _) in resolving_lists(ability) {
                read += 1;
                if let Some(fault) = choice_with_terms_fault(effects) {
                    wrong.push(format!("{} {fault}", def.name()));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(read > 1000, "only {read} lists read");
}

/// And the rule refuses what it says it refuses.
#[test]
fn terms_around_something_else_are_reported() {
    const fn with_terms(effect: &'static Effect) -> Effect {
        Effect::ChooseWith {
            by: PlayerRel::You,
            count: None,
            most: Some((ChosenTotal::ManaValue, Amount::Fixed(4))),
            effect,
        }
    }
    const FROM_THE_GRAVEYARD: Effect = Effect::ChooseCard {
        chooser: PlayerRel::You,
        zone: ChooseZone::Graveyard(PlayerRel::You),
        filter: &Filter::CREATURE,
        min: 0,
        max: Amount::Fixed(2),
        movement: ChooseMove::Battlefield { tapped: false },
        then: &[],
    };
    const FROM_THE_TOP: Effect = Effect::PeekAndReveal {
        library: PlayerRel::You,
        count: Amount::Fixed(7),
        reveal_all: false,
        reveal_chosen: false,
        filter: &Filter::Any,
        min_pick: 0,
        max_pick: u8::MAX,
        picked: PeekPickDest::Battlefield { tapped: false },
        rest: PeekRestDest::Graveyard,
        if_picked: &[],
    };
    for effects in [
        &[with_terms(&FROM_THE_GRAVEYARD)] as &'static [Effect],
        &[with_terms(&FROM_THE_TOP)],
    ] {
        assert_eq!(choice_with_terms_fault(effects), None);
    }
    const ASKS_FIRST: &[Effect] = &[with_terms(&Effect::MayDo {
        effects: &[FROM_THE_GRAVEYARD],
    })];
    const NESTED: &[Effect] = &[Effect::MayDo {
        effects: ASKS_FIRST,
    }];
    for (shape, effects) in [("a question before it", ASKS_FIRST), ("nested", NESTED)] {
        assert!(
            choice_with_terms_fault(effects).is_some(),
            "{shape} was not reported"
        );
    }
}
