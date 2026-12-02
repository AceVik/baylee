//! `csp/zombie_musher.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn zombie_musher() -> CardIndex {
    card_index("89f87341-c18f-4dc7-ba2e-81305383231e")
}

/// Snow landwalk makes it unblockable once defending player controls a snow land,
/// and `{S}` regenerates it using snow mana.
#[test]
fn zombie_musher_has_snow_landwalk_and_snow_regenerate() {
    let mut e = lk::game(
        SEED,
        &[zombie_musher(), index::SNOW_COVERED_SWAMP],
        &[forest(), grizzly_bears()],
        &[],
        &[index::SNOW_COVERED_FOREST, lightning_bolt()],
    );
    let musher = lk::obj(&e, lk::P0, zombie_musher());
    let snow_swamp = lk::obj(&e, lk::P0, index::SNOW_COVERED_SWAMP);
    let bear = lk::obj(&e, lk::P1, grizzly_bears());

    // Without a snow land on P1's board, Grizzly Bears can block.
    let offer = lk::attack(&mut e, &[musher]);
    assert!(lk::may_block(&offer, bear, musher));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    // P1 plays a Snow-Covered Forest.
    reach_their_main_phase(&mut e, lk::P1);
    play_land(&mut e, lk::P1, index::SNOW_COVERED_FOREST);

    // Next P0 turn: Grizzly Bears can no longer block due to snow landwalk.
    reach_their_main_phase(&mut e, lk::P0);
    let offer = lk::attack(&mut e, &[musher]);
    assert!(!lk::may_block(&offer, bear, musher));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    // Regenerate with {S} from Snow-Covered Swamp against Lightning Bolt.
    e.apply(
        lk::P0,
        PlayerAction::ActivateManaAbility { source: snow_swamp },
    )
    .unwrap();
    lk::use_ability(&mut e, lk::P0, zombie_musher(), 1, &[], &[]);
    e.apply(lk::P0, PlayerAction::PassPriority).unwrap();
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P1, lightning_bolt(), &[musher], &[]);
    assert_eq!(lk::zone_of(&e, musher), Zone::Battlefield);
    assert!(lk::tapped(&e, musher));
    assert_eq!(lk::damage_on(&e, musher), 0);
}
