//! `cards/sorceries/promo_w3/dance_of_shadows.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::{index, subtypes};

// oracle_id = "67758f9f-4c5a-444b-957c-3a801bdb7eba"
fn dance_of_shadows() -> CardIndex {
    card_index("67758f9f-4c5a-444b-957c-3a801bdb7eba")
}

/// `Dance of Shadows` (`{3}{B}{B}`, Sorcery — Arcane): creatures you control get
/// `+1/+0` and gain fear until end of turn; opponent's creatures are unaffected
/// and non-black non-artifact creatures cannot block them.
#[test]
fn dance_of_shadows_pumps_and_grants_fear_until_end_of_turn() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(
            1,
            &[
                index::GRIZZLY_BEARS,
                index::BLACK_KNIGHT,
                index::ORNITHOPTER,
            ],
        )
        .hand(0, &[dance_of_shadows()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let spell_id = in_hand(&engine, p0, dance_of_shadows()).unwrap();
    assert!(
        engine
            .state()
            .object(spell_id)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(subtypes::spell::ARCANE),
        "Dance of Shadows is Arcane"
    );

    let my_bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let their_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let their_knight = on_battlefield(&engine, p1, index::BLACK_KNIGHT).unwrap();
    let their_thopter = on_battlefield(&engine, p1, index::ORNITHOPTER).unwrap();

    cast_from_hand(&mut engine, p0, dance_of_shadows());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, my_bears), (3, 2));
    assert!(keywords(&engine, my_bears).contains(KeywordSet::FEAR));
    assert_eq!(pt(&engine, their_bears), (2, 2));
    assert!(!keywords(&engine, their_bears).contains(KeywordSet::FEAR));

    // Verify fear blocking restrictions in combat.
    let offer = lk::attack(&mut engine, &[my_bears]);
    assert!(
        !lk::may_block(&offer, their_bears, my_bears),
        "green non-artifact creature cannot block a creature with fear"
    );
    assert!(
        lk::may_block(&offer, their_knight, my_bears),
        "black creature can block a creature with fear"
    );
    assert!(
        lk::may_block(&offer, their_thopter, my_bears),
        "artifact creature can block a creature with fear"
    );
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);
    assert_eq!(engine.state().players[1].life, 17, "3/2 hit for 3");

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(
        pt(&engine, my_bears),
        (2, 2),
        "+1/+0 wore off at end of turn"
    );
    assert!(
        !keywords(&engine, my_bears).contains(KeywordSet::FEAR),
        "fear wore off at end of turn"
    );
}
