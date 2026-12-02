//! `crates/cards/sets/2005/src/rav/golgari_grave_troll.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn golgari_grave_troll() -> CardIndex {
    card_index("686f4a37-b5e4-46d4-9e0e-11794b2d12cd")
}

/// Golgari Grave-Troll ({4}{G} 0/0 Troll Skeleton):
/// "This creature enters with a +1/+1 counter on it for each creature card in
/// your graveyard."
/// "{1}, Remove a +1/+1 counter from this creature: Regenerate this creature."
/// "Dredge 6."
#[test]
fn golgari_grave_troll_enters_with_counters_for_your_gy_creatures_and_regenerates() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[index::SCATHE_ZOMBIES],
        &[golgari_grave_troll(), forest(), index::LIGHTNING_BOLT],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, lk::P0, index::HILL_GIANT);
    let land = in_hand(&e, lk::P0, forest()).unwrap();
    let their_zombies = lk::obj(&e, lk::P1, index::SCATHE_ZOMBIES);
    bury(&mut e, &[bears, giant, land, their_zombies]);

    // Cast Golgari Grave-Troll -> 2 creature cards in your GY (ignores land & opponent's GY).
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 4)],
    );
    lk::cast_at(&mut e, lk::P0, golgari_grave_troll(), &[], &[]);
    let troll = lk::obj(&e, lk::P0, golgari_grave_troll());
    assert_eq!(counters_on(&e, troll, CounterKind::P1P1), 2);
    assert_eq!(pt(&e, troll), (2, 2));

    // Ability 1: {1}, remove a +1/+1 counter -> regenerate shield saves it from Lightning Bolt.
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    lk::use_ability(&mut e, lk::P0, golgari_grave_troll(), 1, &[], &[]);
    assert_eq!(counters_on(&e, troll, CounterKind::P1P1), 1);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[troll], &[]);
    assert_eq!(lk::zone_of(&e, troll), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, troll), 0);
    assert_eq!(pt(&e, troll), (1, 1));
}

#[test]
fn golgari_grave_troll_dredge_6_mills_six_and_returns_to_hand() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[golgari_grave_troll(), index::REACH_THROUGH_MISTS],
        &[],
    );
    let troll = hand_to_graveyard(&mut e, lk::P0, golgari_grave_troll());
    let lib_before = library_size(&e, lk::P0);

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, lk::P0, index::REACH_THROUGH_MISTS);
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::Dredge,
                ..
            }
        )
    });
    let Pending::ChooseCards {
        options, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((min, max), (0, 1));
    assert_eq!(options, vec![troll]);
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![troll],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, troll), Zone::Hand);
    assert_eq!(
        library_size(&e, lk::P0),
        lib_before - 6,
        "Dredge 6 milled 6"
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P0)).len(),
        7,
        "6 milled cards + Reach Through Mists in graveyard"
    );
}
