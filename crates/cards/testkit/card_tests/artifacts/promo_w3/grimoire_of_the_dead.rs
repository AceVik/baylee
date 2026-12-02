#[allow(clippy::wildcard_imports)]
use super::*;

fn grimoire_of_the_dead() -> CardIndex {
    card_index("922c6e1b-abcf-40e0-847e-9ebb7d0b6fd4")
}

#[test]
fn grimoire_of_the_dead_accumulates_study_counters_and_reanimates_all_creatures_as_black_zombies() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[grimoire_of_the_dead(), forest()])
        .hand(0, &[gray_ogre(), plains(), forest()])
        .hand(1, &[llanowar_elves(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let grimoire = on_battlefield(&engine, p0, grimoire_of_the_dead()).unwrap();
    assert!(
        engine
            .state()
            .object(grimoire)
            .unwrap()
            .characteristics()
            .supertypes
            .contains(SupertypeSet::LEGENDARY)
    );
    let _ = hand_to_graveyard(&mut engine, p1, llanowar_elves());
    let _ = hand_to_graveyard(&mut engine, p1, mountain());

    let discards = [
        in_hand(&engine, p0, gray_ogre()).unwrap(),
        in_hand(&engine, p0, plains()).unwrap(),
        in_hand(&engine, p0, forest()).unwrap(),
    ];

    for (idx, card) in discards.into_iter().enumerate() {
        if idx > 0 {
            next_own_main(&mut engine, p0);
        }
        tap_all_mana(&mut engine, p0);
        activate(&mut engine, p0, grimoire_of_the_dead(), 0);
        assert!(matches!(engine.pending(), Pending::ChooseCards { .. }));
        engine
            .apply(
                p0,
                PlayerAction::ChooseObjects {
                    objects: vec![card],
                },
            )
            .unwrap();
        pass_until(&mut engine, stack_is_empty);
        assert_eq!(
            counters_on(&engine, grimoire, baylee_cards_dsl::counters::STUDY),
            u16::try_from(idx + 1).unwrap()
        );
    }

    // Activate ultimate on next turn: {T}, Remove three study counters, Sacrifice -> reanimate all creatures.
    next_own_main(&mut engine, p0);
    activate(&mut engine, p0, grimoire_of_the_dead(), 1);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, grimoire_of_the_dead()).is_some());
    let reanimated_ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let reanimated_elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    assert!(in_graveyard(&engine, p1, mountain()).is_some());

    let ogre_chars = engine
        .state()
        .object(reanimated_ogre)
        .unwrap()
        .characteristics();
    assert!(ogre_chars.colors.contains(baylee_core::color::Color::Black));
    assert!(ogre_chars.colors.contains(baylee_core::color::Color::Red));
    assert!(
        ogre_chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::ZOMBIE)
    );

    let elves_chars = engine
        .state()
        .object(reanimated_elves)
        .unwrap()
        .characteristics();
    assert!(
        elves_chars
            .colors
            .contains(baylee_core::color::Color::Black)
    );
    assert!(
        elves_chars
            .colors
            .contains(baylee_core::color::Color::Green)
    );
    assert!(
        elves_chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::ZOMBIE)
    );
    assert!(
        elves_chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::ELF)
    );
}
