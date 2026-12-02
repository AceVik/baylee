//! `cards/artifacts/.../tapestry_of_the_ages.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn tapestry_of_the_ages() -> CardIndex {
    card_index("9248f9b9-ddaa-459c-91e6-9045a65b0f07")
}

/// `{2}, {T}` draws a card only if you have cast a noncreature spell this turn
/// (ignoring creature spells).
#[test]
fn tapestry_of_the_ages_activates_only_after_casting_your_noncreature_spell() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                tapestry_of_the_ages(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .hand(0, &[gray_ogre(), lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let tapestry = on_battlefield(&engine, p0, tapestry_of_the_ages()).expect("Tapestry on board");

    // Cast creature Gray Ogre ({2}{R}): still NOT activatable.
    let three_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(3).collect();
    tap_mana_where(&mut engine, p0, |id| three_lands.contains(&id));
    assert!(!ability_offered(&engine, tapestry, 0));
    cast_with_floating(&mut engine, p0, gray_ogre());
    pass_until(&mut engine, stack_is_empty);

    tap_all_mana(&mut engine, p0);
    assert!(!ability_offered(&engine, tapestry, 0));

    // Advance to next p0 turn and cast noncreature Lightning Bolt -> Tapestry becomes activatable.
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));

    let one_land: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(1).collect();
    tap_mana_where(&mut engine, p0, |id| one_land.contains(&id));
    cast_with_floating(&mut engine, p0, lightning_bolt());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let lib_before = library_size(&engine, p0);
    tap_all_mana(&mut engine, p0);
    assert!(ability_offered(&engine, tapestry, 0));
    activate(&mut engine, p0, tapestry_of_the_ages(), 0);
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, tapestry));
    assert_eq!(library_size(&engine, p0), lib_before - 1);
}
