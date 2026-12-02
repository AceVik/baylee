//! `cards/sorceries/promo_w3/hex.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "89457fa8-b0e2-4277-b6a9-c6601c59b46d"
fn hex() -> CardIndex {
    card_index("89457fa8-b0e2-4277-b6a9-c6601c59b46d")
}

/// `Hex` (`{4}{B}{B}`): cannot be cast with fewer than six creatures on the
/// battlefield, and destroys all six chosen target creatures when cast.
#[test]
fn hex_requires_exactly_six_targets_and_destroys_all_six() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);

    // With only 5 creatures on the battlefield, Hex cannot be cast.
    let mut five = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                index::GRIZZLY_BEARS,
                index::LLANOWAR_ELVES,
            ],
        )
        .battlefield(
            1,
            &[
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
                index::SAVANNAH_LIONS,
            ],
        )
        .hand(0, &[hex()])
        .start();
    keep_mulligans(&mut five);
    reach_main_phase(&mut five, p0);
    tap_all_mana(&mut five, p0);
    let hex_five = in_hand(&five, p0, hex()).unwrap();
    assert!(
        !priority_offer(&five).cast_spells.contains(&hex_five),
        "Hex cannot be cast when fewer than 6 creatures exist"
    );

    // With 7 creatures on the battlefield, Hex requires 6 targets and spares the 7th.
    let mut seven = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                index::GRIZZLY_BEARS,
                index::LLANOWAR_ELVES,
                index::SAVANNAH_LIONS,
            ],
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
        .hand(0, &[hex()])
        .start();
    keep_mulligans(&mut seven);
    reach_main_phase(&mut seven, p0);

    let p0_bears = on_battlefield(&seven, p0, index::GRIZZLY_BEARS).unwrap();
    let p0_elf = on_battlefield(&seven, p0, index::LLANOWAR_ELVES).unwrap();
    let p0_lions = on_battlefield(&seven, p0, index::SAVANNAH_LIONS).unwrap();
    let p1_bears = on_battlefield(&seven, p1, index::GRIZZLY_BEARS).unwrap();
    let p1_elf = on_battlefield(&seven, p1, index::LLANOWAR_ELVES).unwrap();
    let p1_giant = on_battlefield(&seven, p1, index::HILL_GIANT).unwrap();
    let p1_lions = on_battlefield(&seven, p1, index::SAVANNAH_LIONS).unwrap();

    cast_from_hand(&mut seven, p0, hex());
    let Pending::ChooseTargets { min, max, .. } = seven.pending().clone() else {
        panic!(
            "expected 6-target choice for Hex, got {:?}",
            seven.pending()
        );
    };
    assert_eq!((min, max), (6, 6));

    let targets = vec![p0_bears, p0_elf, p1_bears, p1_elf, p1_giant, p1_lions];
    seven
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: targets.clone(),
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut seven, stack_is_empty);

    for id in targets {
        assert_eq!(
            seven.state().object(id).unwrap().zone,
            Zone::Graveyard,
            "each of the six targeted creatures was destroyed"
        );
    }
    assert_eq!(
        seven.state().object(p0_lions).unwrap().zone,
        Zone::Battlefield,
        "the untargeted seventh creature survived"
    );
}
