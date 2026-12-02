//! `cards/creatures/pal03/elvish_aberration.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn elvish_aberration() -> CardIndex {
    card_index("1d25b831-c1de-4f79-bbb3-1582eda96452")
}

/// Elvish Aberration ({5}{G} 4/5 Elf Mutant):
/// "{T}: Add {G}{G}{G}."
/// "Forestcycling {2}"
#[test]
fn elvish_aberration_forestcycling_finds_forest_from_library() {
    let mut e = Duel::new(SEED, plains())
        .battlefield(0, &[])
        .hand(0, &[elvish_aberration(), forest()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);

    let lib_forest = hand_to_library_top(&mut e, lk::P0, forest());
    let hand_ab = in_hand(&e, lk::P0, elvish_aberration()).unwrap();

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: hand_ab,
            ability_index: 0,
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert_eq!(options, vec![lib_forest]);
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![lib_forest],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, elvish_aberration()).is_some());
    assert_eq!(lk::zone_of(&e, lib_forest), Zone::Hand);
}

#[test]
fn elvish_aberration_mana_ability_adds_three_green() {
    let mut e = lk::game(SEED, &[elvish_aberration()], &[], &[], &[]);
    let ab = lk::obj(&e, lk::P0, elvish_aberration());
    assert_eq!(pt(&e, ab), (4, 5));

    activate(&mut e, lk::P0, elvish_aberration(), 1);
    assert!(lk::tapped(&e, ab));
    assert_eq!(lk::pool_of(&e, lk::P0, ManaColor::Green), 3);
}
