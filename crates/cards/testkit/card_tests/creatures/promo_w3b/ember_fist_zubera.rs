//! `crates/cards/sets/2004/src/chk/ember_fist_zubera.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn ember_fist_zubera() -> CardIndex {
    card_index("52a98d1c-602b-4893-870c-190317294181")
}

/// Ember-Fist Zubera ({1}{R} 1/2 Zubera Spirit):
/// "When this creature dies, it deals damage to any target equal to the number
/// of Zubera that died this turn."
#[test]
fn ember_fist_zubera_deals_damage_equal_to_dead_zuberas() {
    let mut e = lk::game(
        SEED,
        &[ember_fist_zubera(), index::DRIPPING_TONGUE_ZUBERA],
        &[index::GRIZZLY_BEARS],
        &[index::LIGHTNING_BOLT, index::LIGHTNING_BOLT],
        &[],
    );
    let ember = lk::obj(&e, lk::P0, ember_fist_zubera());
    let green_z = lk::obj(&e, lk::P0, index::DRIPPING_TONGUE_ZUBERA);
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    // Kill a Zubera first, then kill Ember-Fist Zubera -> 2 Zuberas died this turn.
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[green_z], &[]);

    lk::announce(&mut e, lk::P0, index::LIGHTNING_BOLT, 0, 0, &[ember], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert!(options.contains(&bears));
    assert!(player_options.contains(&lk::P1));
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 18, "2 dead Zuberas deal 2 damage");
}
