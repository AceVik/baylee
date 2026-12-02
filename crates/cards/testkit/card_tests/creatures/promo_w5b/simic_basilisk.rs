//! `crates/cards/sets/2006/src/dis/simic_basilisk.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn simic_basilisk() -> CardIndex {
    card_index("5e0f0fd8-fdeb-44d9-b5e7-e3948f2dd10b")
}

/// Simic Basilisk ({4}{G}{G} 0/0 Basilisk Mutant):
/// "Graft 3."
/// "{1}{G}: Until end of turn, target creature with a +1/+1 counter on it
/// gains 'Whenever this creature deals combat damage to a creature, destroy
/// that creature at end of combat.'"
#[test]
fn simic_basilisk_grafts_counter_and_grants_end_of_combat_destroy_trigger() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::LEATHERBACK_BALOTH],
        &[simic_basilisk(), index::MERFOLK_OF_THE_PEARL_TRIDENT],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let baloth = lk::obj(&e, lk::P1, index::LEATHERBACK_BALOTH);

    // Cast Simic Basilisk -> Graft 3 enters with 3 +1/+1 counters (3/3).
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Green, 2),
            (ManaColor::Blue, 1),
            (ManaColor::Colorless, 4),
        ],
    );
    lk::cast_at(&mut e, lk::P0, simic_basilisk(), &[], &[]);
    let basilisk = lk::obj(&e, lk::P0, simic_basilisk());
    assert_eq!(counters_on(&e, basilisk, CounterKind::P1P1), 3);
    assert_eq!(pt(&e, basilisk), (3, 3));

    // Cast Merfolk -> Graft moves 1 +1/+1 counter onto Merfolk (2/2) and leaves Basilisk 2/2.
    cast_with_floating(&mut e, lk::P0, index::MERFOLK_OF_THE_PEARL_TRIDENT);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    let merfolk = lk::obj(&e, lk::P0, index::MERFOLK_OF_THE_PEARL_TRIDENT);
    assert_eq!(counters_on(&e, basilisk, CounterKind::P1P1), 2);
    assert_eq!(counters_on(&e, merfolk, CounterKind::P1P1), 1);

    // Next turn: ability 1 targets only creatures with a +1/+1 counter (excludes Grizzly Bears).
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    activate(&mut e, lk::P0, simic_basilisk(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&merfolk) && options.contains(&basilisk));
    assert!(
        !options.contains(&bears),
        "creature without +1/+1 counter is excluded"
    );
    lk::aim(&mut e, &[merfolk], &[]);
    lk::settle(&mut e);

    // 2/2 Merfolk attacks into 4/5 Baloth -> Baloth is destroyed at end of combat.
    let offer = lk::attack(&mut e, &[merfolk]);
    assert!(lk::may_block(&offer, baloth, merfolk));
    lk::block(&mut e, &[(baloth, merfolk)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, merfolk), Zone::Graveyard);
    assert_eq!(
        lk::zone_of(&e, baloth),
        Zone::Graveyard,
        "granted trigger destroyed Leatherback Baloth at end of combat"
    );
}
