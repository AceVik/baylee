//! `cards/sets/2008/src/ala/puppet_conjurer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::Color;
use baylee_core::generated::subtypes;

fn puppet_conjurer() -> CardIndex {
    card_index("06494c26-3822-43ee-bedf-611c9ec7cc6b")
}

#[test]
fn puppet_conjurer_creates_homunculus_and_sacrifices_one_each_upkeep() {
    let mut e = lk::game(SEED, &[puppet_conjurer()], &[], &[], &[]);
    let conjurer = lk::obj(&e, lk::P0, puppet_conjurer());

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    activate(&mut e, lk::P0, puppet_conjurer(), 0);
    lk::settle(&mut e);
    assert!(lk::tapped(&e, conjurer));

    let homunculus = e
        .state()
        .battlefield_view()
        .iter()
        .copied()
        .find(|id| *id != conjurer)
        .expect("0/1 Homunculus token created");
    assert_eq!(pt(&e, homunculus), (0, 1));
    let obj = e.state().object(homunculus).unwrap();
    assert!(obj.characteristics().types.contains(TypeSet::ARTIFACT));
    assert!(obj.characteristics().types.contains(TypeSet::CREATURE));
    assert!(obj.characteristics().colors.contains(Color::Blue));
    assert!(
        obj.characteristics()
            .subtypes
            .contains(subtypes::creature::HOMUNCULUS)
    );

    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![homunculus],
        },
    )
    .unwrap();
    reach_their_main_phase(&mut e, lk::P0);
    let remaining = e
        .state()
        .battlefield_view()
        .iter()
        .filter(|id| **id != conjurer)
        .count();
    assert_eq!(remaining, 0, "Homunculus sacrificed at P0 upkeep");
}
