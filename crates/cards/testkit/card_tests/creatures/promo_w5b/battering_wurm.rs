//! `crates/cards/sets/2006/src/gpt/battering_wurm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn battering_wurm() -> CardIndex {
    card_index("fdcfa49a-70ed-48a4-b424-527a1698fd85")
}

/// Battering Wurm ({6}{G} 4/3 Wurm):
/// "Bloodthirst 1."
/// "Creatures with power less than this creature's power can't block it."
#[test]
fn battering_wurm_bloodthirst_1_raises_blocking_power_threshold() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::LEATHERBACK_BALOTH, index::SHIVAN_DRAGON],
        &[index::LIGHTNING_BOLT, battering_wurm()],
        &[],
    );
    let baloth = lk::obj(&e, lk::P1, index::LEATHERBACK_BALOTH);
    let dragon = lk::obj(&e, lk::P1, index::SHIVAN_DRAGON);

    // Damage P1 first -> Bloodthirst 1 makes Battering Wurm enter as a 5/4.
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Red, 1),
            (ManaColor::Green, 1),
            (ManaColor::Colorless, 6),
        ],
    );
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[], &[lk::P1]);
    lk::cast_at(&mut e, lk::P0, battering_wurm(), &[], &[]);

    let wurm = lk::obj(&e, lk::P0, battering_wurm());
    assert_eq!(counters_on(&e, wurm, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, wurm), (5, 4));

    // Next turn: power-4 Leatherback Baloth cannot block power-5 Wurm; power-5 Shivan Dragon can.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let offer = lk::attack(&mut e, &[wurm]);
    assert!(
        !lk::may_block(&offer, baloth, wurm),
        "power 4 < Wurm's power 5 -> cannot block"
    );
    assert!(
        lk::may_block(&offer, dragon, wurm),
        "power 5 == Wurm's power 5 -> can block"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
}
