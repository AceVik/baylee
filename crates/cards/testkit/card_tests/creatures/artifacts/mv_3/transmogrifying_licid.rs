//! `cards/creatures/artifacts/mv_3/transmogrifying_licid.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_card_testkit::card_tests::licid_kit;
fn transmogrifying_licid() -> CardIndex {
    card_index("4f484927-0e8e-493d-93bc-ed190965dad9")
}

/// The Licid's own sentences, for {1}, and "Enchanted creature gets +1/+1 and
/// is an artifact in addition to its other types". The Licid stays an
/// artifact throughout. Below revision 6 the Licid was a body.
#[test]
fn transmogrifying_licid_makes_the_creature_it_enchants_a_larger_artifact() {
    let one = [(ManaColor::Colorless, 1)];
    licid_kit::lifecycle(
        transmogrifying_licid(),
        &one,
        &one,
        lk::P1,
        |e, host, on| {
            assert_eq!(pt(e, host), if on { (3, 3) } else { (2, 2) });
            let types = e.state().object(host).unwrap().characteristics().types;
            assert_eq!(types.contains(TypeSet::ARTIFACT), on);
            assert!(types.contains(TypeSet::CREATURE), "in addition");
        },
    );

    assert!(lk::offers_no_ability_at(5, transmogrifying_licid()));
}
