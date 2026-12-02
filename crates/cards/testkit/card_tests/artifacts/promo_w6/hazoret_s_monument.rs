//! Hazoret's Monument behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn hazoret_s_monument() -> CardIndex {
    card_index("f02a4cbf-f0bb-4bc7-99c2-6afa1b41ebb8")
}

#[test]
fn hazorets_monument_discounts_red_creatures_and_loots_on_creature_cast() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[hazoret_s_monument(), mountain(), mountain(), forest()])
        .hand(0, &[gray_ogre(), llanowar_elves(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Cast Gray Ogre ({2}{R}) paying only {1}{R} with two Mountains.
    let mountains = all_on_battlefield(&engine, p0, mountain());
    tap_mana_where(&mut engine, p0, |id| mountains.contains(&id));
    cast_with_floating(&mut engine, p0, gray_ogre());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    // Discard Plains -> draw 1 card before Gray Ogre enters.
    let plains_in_hand = in_hand(&engine, p0, plains()).expect("Plains in hand");
    let lib_before = library_size(&engine, p0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![plains_in_hand],
            },
        )
        .expect("discard Plains to loot");
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, plains()).is_some());
    assert_eq!(library_size(&engine, p0), lib_before - 1);
    assert!(on_battlefield(&engine, p0, gray_ogre()).is_some());

    // Casting non-red creature (Llanowar Elves, {G}) also triggers optional rummage; decline it.
    let forest_id = on_battlefield(&engine, p0, forest()).expect("Forest on board");
    tap_mana_where(&mut engine, p0, |id| id == forest_id);
    cast_with_floating(&mut engine, p0, llanowar_elves());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let lib_before_decline = library_size(&engine, p0);
    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
        .expect("decline discard");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(library_size(&engine, p0), lib_before_decline);
    assert!(on_battlefield(&engine, p0, llanowar_elves()).is_some());
}
