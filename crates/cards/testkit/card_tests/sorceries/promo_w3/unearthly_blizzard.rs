//! `cards/sorceries/promo_w3/unearthly_blizzard.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::{index, subtypes};

// oracle_id = "3066802a-35d0-4e07-99e2-b495398d88b6"
fn unearthly_blizzard() -> CardIndex {
    card_index("3066802a-35d0-4e07-99e2-b495398d88b6")
}

/// `Unearthly Blizzard` (`{2}{R}`, Sorcery — Arcane): up to three target
/// creatures can't block this turn, while an untargeted creature can still
/// block, and the restriction expires at end of turn.
#[test]
fn unearthly_blizzard_prevents_up_to_three_targets_from_blocking_this_turn() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[mountain(), mountain(), mountain(), index::GRIZZLY_BEARS],
        )
        .battlefield(
            1,
            &[
                index::GRIZZLY_BEARS,
                index::LLANOWAR_ELVES,
                index::HILL_GIANT,
                index::SAVANNAH_LIONS,
            ],
        )
        .hand(0, &[unearthly_blizzard()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let spell_id = in_hand(&engine, p0, unearthly_blizzard()).unwrap();
    assert!(
        engine
            .state()
            .object(spell_id)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(subtypes::spell::ARCANE),
        "Unearthly Blizzard has the Arcane subtype"
    );

    let my_bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let p1_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let p1_elf = on_battlefield(&engine, p1, index::LLANOWAR_ELVES).unwrap();
    let p1_giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    let p1_lions = on_battlefield(&engine, p1, index::SAVANNAH_LIONS).unwrap();

    cast_from_hand(&mut engine, p0, unearthly_blizzard());
    let Pending::ChooseTargets { min, max, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert_eq!((min, max), (0, 3));

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![p1_bears, p1_elf, p1_giant],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(keywords(&engine, p1_bears).contains(KeywordSet::CANT_BLOCK));
    assert!(keywords(&engine, p1_elf).contains(KeywordSet::CANT_BLOCK));
    assert!(keywords(&engine, p1_giant).contains(KeywordSet::CANT_BLOCK));
    assert!(!keywords(&engine, p1_lions).contains(KeywordSet::CANT_BLOCK));

    // In combat, targeted three cannot block; untargeted Savannah Lions can.
    let offer = lk::attack(&mut engine, &[my_bears]);
    assert!(!lk::may_block(&offer, p1_bears, my_bears));
    assert!(!lk::may_block(&offer, p1_elf, my_bears));
    assert!(!lk::may_block(&offer, p1_giant, my_bears));
    assert!(
        lk::may_block(&offer, p1_lions, my_bears),
        "untargeted fourth creature can still block"
    );
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::DeclareBlockers {
                    blockers: vec![(p1_bears, my_bears)],
                },
            )
            .is_err(),
        "engine rejects illegal block by a creature hit by Unearthly Blizzard"
    );
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);

    reach_their_main_phase(&mut engine, p1);
    assert!(
        !keywords(&engine, p1_bears).contains(KeywordSet::CANT_BLOCK),
        "can't-block restriction wore off at end of turn"
    );
}
