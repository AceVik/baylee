//! `crates/cards/sets/2004/src/chk/keiga_the_tide_star.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn keiga_the_tide_star() -> CardIndex {
    card_index("521b1598-58c6-47a0-a7b3-021d70bf2b05")
}

/// Keiga, the Tide Star ({5}{U} 5/5 Legendary Dragon Spirit):
/// "Flying. When Keiga dies, gain control of target creature."
#[test]
fn keiga_the_tide_star_flies_and_steals_target_creature_indefinitely_on_death() {
    let mut e = lk::game(
        SEED,
        &[keiga_the_tide_star()],
        &[index::LEATHERBACK_BALOTH],
        &[index::LIGHTNING_BOLT, index::LIGHTNING_BOLT],
        &[],
    );
    let keiga = lk::obj(&e, lk::P0, keiga_the_tide_star());
    let baloth = lk::obj(&e, lk::P1, index::LEATHERBACK_BALOTH);

    // Flying evades ground Leatherback Baloth.
    let offer = lk::attack(&mut e, &[keiga]);
    assert!(!lk::may_block(&offer, baloth, keiga));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 15);

    // Kill 5/5 Keiga with two Lightning Bolts -> dies trigger steals Leatherback Baloth.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[keiga], &[]);
    lk::announce(&mut e, lk::P0, index::LIGHTNING_BOLT, 0, 0, &[keiga], &[]);

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&baloth));
    lk::aim(&mut e, &[baloth], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, keiga), Zone::Graveyard);
    assert_eq!(e.state().object(baloth).unwrap().controller, lk::P0);

    // Control change is indefinite — persists across turns.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    assert_eq!(e.state().object(baloth).unwrap().controller, lk::P0);
}
