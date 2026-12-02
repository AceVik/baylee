//! `csp/rimebound_dead.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn rimebound_dead() -> CardIndex {
    card_index("cfc58887-859d-4ba5-8507-1fb1aa4d37c0")
}

/// `{S}: Regenerate this creature` requires snow mana and saves it from lethal damage.
#[test]
fn rimebound_dead_regenerates_using_snow_mana() {
    let mut e = lk::game(
        SEED,
        &[rimebound_dead(), swamp(), index::SNOW_COVERED_SWAMP],
        &[],
        &[],
        &[lightning_bolt()],
    );
    let dead = lk::obj(&e, lk::P0, rimebound_dead());
    let plain_swamp = lk::obj(&e, lk::P0, swamp());
    let snow_swamp = lk::obj(&e, lk::P0, index::SNOW_COVERED_SWAMP);

    e.apply(
        lk::P0,
        PlayerAction::ActivateManaAbility {
            source: plain_swamp,
        },
    )
    .unwrap();
    assert!(
        !lk::offered(&e, rimebound_dead(), lk::P0, 0),
        "non-snow Swamp cannot pay {{S}}"
    );

    e.apply(
        lk::P0,
        PlayerAction::ActivateManaAbility { source: snow_swamp },
    )
    .unwrap();
    lk::use_ability(&mut e, lk::P0, rimebound_dead(), 0, &[], &[]);

    e.apply(lk::P0, PlayerAction::PassPriority).unwrap();
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P1, lightning_bolt(), &[dead], &[]);
    assert_eq!(lk::zone_of(&e, dead), Zone::Battlefield);
    assert!(lk::tapped(&e, dead));
    assert_eq!(lk::damage_on(&e, dead), 0);
}
