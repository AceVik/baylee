//! `csp/phyrexian_snowcrusher.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn phyrexian_snowcrusher() -> CardIndex {
    card_index("f20aa69a-e2eb-4103-9684-12390ef07c6c")
}

/// Must attack each combat if able, and `{1}{S}` pumps +1/+0 until end of turn
/// using mana from a snow source.
#[test]
fn phyrexian_snowcrusher_must_attack_and_pumps_with_snow_mana() {
    let mut e = lk::game(
        SEED,
        &[phyrexian_snowcrusher(), index::SNOW_COVERED_FOREST],
        &[],
        &[],
        &[],
    );
    let crusher = lk::obj(&e, lk::P0, phyrexian_snowcrusher());
    let snow_forest = lk::obj(&e, lk::P0, index::SNOW_COVERED_FOREST);
    assert_eq!(pt(&e, crusher), (6, 5));

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    assert!(
        !lk::offered(&e, phyrexian_snowcrusher(), lk::P0, 1),
        "non-snow mana cannot pay {{1}}{{S}}"
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateManaAbility {
            source: snow_forest,
        },
    )
    .unwrap();
    lk::use_ability(&mut e, lk::P0, phyrexian_snowcrusher(), 1, &[], &[]);
    assert_eq!(pt(&e, crusher), (7, 5));

    // Must attack each combat if able: declining to attack is illegal.
    let able = lk::attackers_offered(&mut e);
    assert!(able.contains(&crusher));
    assert!(
        e.apply(lk::P0, PlayerAction::DeclareAttackers { attackers: vec![] })
            .is_err(),
        "Phyrexian Snowcrusher must attack if able"
    );
    lk::declare(&mut e, &[crusher]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 13);
}
