//! `cards/artifacts/.../gallows_at_willow_hill.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn gallows_at_willow_hill() -> CardIndex {
    card_index("0d80841e-7a33-4b7f-b061-fa2f87f596de")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

/// `{3}, {T}`, Tap three untapped Humans you control destroys target creature
/// and gives its controller a 1/1 white Spirit creature token with flying.
#[test]
fn gallows_at_willow_hill_taps_three_humans_to_destroy_and_grant_spirit() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                gallows_at_willow_hill(),
                benalish_hero(),
                benalish_hero(),
                benalish_hero(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .battlefield(1, &[hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let gallows = on_battlefield(&engine, p0, gallows_at_willow_hill()).expect("Gallows on board");
    let humans = all_on_battlefield(&engine, p0, benalish_hero());
    assert_eq!(humans.len(), 3);
    let giant = on_battlefield(&engine, p1, hill_giant()).expect("Hill Giant on board");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, gallows_at_willow_hill(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![giant],
                players: vec![],
            },
        )
        .unwrap();
    let Pending::ChooseCards {
        prompt, min, max, ..
    } = engine.pending().clone()
    else {
        panic!("expected cost tap prompt, got {:?}", engine.pending());
    };
    assert_eq!(prompt, ChoicePrompt::CostTap);
    assert_eq!((min, max), (3, 3));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: humans.clone(),
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, gallows));
    assert!(humans.iter().all(|&h| is_tapped(&engine, h)));
    assert_eq!(engine.state().object(giant).unwrap().zone, Zone::Graveyard);

    let p1_tokens = tokens_of(&engine, p1);
    assert_eq!(p1_tokens.len(), 1);
    assert_eq!(pt(&engine, p1_tokens[0]), (1, 1));
    assert!(keywords(&engine, p1_tokens[0]).contains(KeywordSet::FLYING));
}
