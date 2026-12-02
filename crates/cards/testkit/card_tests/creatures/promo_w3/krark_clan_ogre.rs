//! `cards/creatures/promo_w3/krark_clan_ogre.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn krark_clan_ogre() -> CardIndex {
    card_index("5de63529-7dea-4018-bf46-afb4bc8b69fd")
}

/// Krark-Clan Ogre ({3}{R}{R} 3/3 Ogre):
/// "{R}, Sacrifice an artifact: Target creature can't block this turn."
#[test]
fn krark_clan_ogre_sacrifices_artifact_to_stop_target_creature_from_blocking() {
    let mut e = lk::game(
        SEED,
        &[krark_clan_ogre(), ornithopter()],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let ogre = lk::obj(&e, lk::P0, krark_clan_ogre());
    let thopter = lk::obj(&e, lk::P0, ornithopter());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(pt(&e, ogre), (3, 3));

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    activate(&mut e, lk::P0, krark_clan_ogre(), 0);
    lk::aim(&mut e, &[opp_bear], &[]);
    let Pending::ChooseCards { player, .. } = e.pending().clone() else {
        panic!("expected artifact sacrifice prompt, got {:?}", e.pending());
    };
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![thopter],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert_eq!(lk::zone_of(&e, thopter), Zone::Graveyard);
    assert!(keywords(&e, opp_bear).contains(KeywordSet::CANT_BLOCK));

    let offer = lk::attack(&mut e, &[ogre]);
    assert!(
        !lk::may_block(&offer, opp_bear, ogre),
        "target creature cannot block this turn"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);

    // Effect wears off at end of turn.
    reach_their_main_phase(&mut e, lk::P1);
    assert!(!keywords(&e, opp_bear).contains(KeywordSet::CANT_BLOCK));
}
