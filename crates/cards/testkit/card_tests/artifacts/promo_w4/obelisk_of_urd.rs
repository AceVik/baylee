//! `cards/artifacts/.../obelisk_of_urd.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn obelisk_of_urd() -> CardIndex {
    card_index("e2ef3a24-9e78-47fc-9192-049aa0ddb7a0")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

/// Convoke taps untapped creatures to help pay `{6}`, and choosing a creature
/// type on entry grants `+2/+2` only to creatures you control of that type.
#[test]
fn obelisk_of_urd_convokes_and_pumps_only_your_chosen_creature_type() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                benalish_hero(),
                benalish_hero(),
                gray_ogre(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .battlefield(1, &[benalish_hero()])
        .hand(0, &[obelisk_of_urd()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let heroes = all_on_battlefield(&engine, p0, benalish_hero());
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    let their_hero = on_battlefield(&engine, p1, benalish_hero()).expect("p1 Hero on board");

    // Float 4 from Plains and pay the remaining {2} of {6} by tapping two Heroes via Convoke.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, obelisk_of_urd());
    let (convoke_options, convoke_max) =
        tap_to_pay_question(&engine).expect("Convoke asks which creatures tap");
    assert_eq!(convoke_options.len(), 3);
    assert!(convoke_max >= 2);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: heroes.clone(),
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseSubtype { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseSubtype(baylee_core::generated::subtypes::creature::SOLDIER),
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, obelisk_of_urd()).is_some());
    assert!(heroes.iter().all(|&h| is_tapped(&engine, h)));
    assert!(!is_tapped(&engine, ogre));
    assert!(heroes.iter().all(|&h| pt(&engine, h) == (3, 3)));
    assert_eq!(pt(&engine, ogre), (2, 2));
    assert_eq!(pt(&engine, their_hero), (1, 1));
}
