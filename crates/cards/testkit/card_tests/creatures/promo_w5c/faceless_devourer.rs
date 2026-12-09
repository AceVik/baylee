//! `cards/sets/2006/src/tsp/faceless_devourer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn faceless_devourer() -> CardIndex {
    card_index("be291913-dd50-4443-ad06-7cfd04a643eb")
}

#[test]
fn faceless_devourer_exiles_other_shadow_creature_until_ltb_and_has_shadow() {
    let mut e = lk::game(
        SEED,
        &[grizzly_bears()],
        &[index::SOLTARI_FOOT_SOLDIER, llanowar_elves()],
        &[faceless_devourer(), lightning_bolt()],
        &[],
    );
    let p1_shadow = lk::obj(&e, lk::P1, index::SOLTARI_FOOT_SOLDIER);
    let p1_elf = lk::obj(&e, lk::P1, llanowar_elves());

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, lk::P0, faceless_devourer());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    let devourer = on_battlefield(&e, lk::P0, faceless_devourer()).unwrap();
    assert!(
        !options.contains(&devourer),
        "Filter::Another excludes self"
    );
    assert!(!options.contains(&p1_elf));
    assert!(options.contains(&p1_shadow));

    lk::aim(&mut e, &[p1_shadow], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, p1_shadow), Zone::Exile);

    // Shadow evasion: non-shadow elf cannot block Faceless Devourer.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let offer = lk::attack(&mut e, &[devourer]);
    assert!(!lk::may_block(&offer, p1_elf, devourer));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);

    // Kill Devourer with Lightning Bolt -> Soltari Foot Soldier returns under owner's control.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[devourer], &[]);
    assert!(in_graveyard(&e, lk::P0, faceless_devourer()).is_some());
    let returned = on_battlefield(&e, lk::P1, index::SOLTARI_FOOT_SOLDIER).unwrap();
    assert_eq!(e.state().object(returned).unwrap().controller, lk::P1);
}
