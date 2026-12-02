//! `crates/cards/sets/2006/src/dis/sporeback_troll.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn sporeback_troll() -> CardIndex {
    card_index("339bddf5-a8fb-46d3-877e-b0441ca8a597")
}

/// Sporeback Troll ({3}{G} 0/0 Troll Mutant):
/// "Graft 2."
/// "{1}{G}: Regenerate target creature with a +1/+1 counter on it."
#[test]
fn sporeback_troll_grafts_counter_and_regenerates_only_countered_creatures() {
    let mut e = lk::game(
        SEED,
        &[index::SAVANNAH_LIONS],
        &[],
        &[
            sporeback_troll(),
            index::GRIZZLY_BEARS,
            index::LIGHTNING_BOLT,
        ],
        &[],
    );
    let lions = lk::obj(&e, lk::P0, index::SAVANNAH_LIONS);

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Green, 3),
            (ManaColor::Red, 1),
            (ManaColor::Colorless, 5),
        ],
    );
    lk::cast_at(&mut e, lk::P0, sporeback_troll(), &[], &[]);
    let troll = lk::obj(&e, lk::P0, sporeback_troll());
    assert_eq!(counters_on(&e, troll, CounterKind::P1P1), 2);

    // Graft 1 counter onto entering Grizzly Bears -> Troll is 1/1, Bears is 3/3.
    cast_with_floating(&mut e, lk::P0, index::GRIZZLY_BEARS);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    assert_eq!(counters_on(&e, troll, CounterKind::P1P1), 1);
    assert_eq!(counters_on(&e, bears, CounterKind::P1P1), 1);

    // Ability 1 targets only creatures with a +1/+1 counter (excludes Savannah Lions).
    activate(&mut e, lk::P0, sporeback_troll(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&troll) && options.contains(&bears));
    assert!(
        !options.contains(&lions),
        "creature without +1/+1 counter excluded"
    );
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    // Lethal Lightning Bolt on 3/3 Bears is replaced by regeneration shield.
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[bears], &[]);
    assert_eq!(lk::zone_of(&e, bears), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, bears), 0);
}
