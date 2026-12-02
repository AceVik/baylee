//! `cards/creatures/promo_w3/krark_clan_engineers.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn krark_clan_engineers() -> CardIndex {
    card_index("0964288c-0397-428a-9a84-784aaea4e040")
}

/// Krark-Clan Engineers ({3}{R} 2/2 Goblin Artificer):
/// "{R}, Sacrifice two artifacts: Destroy target artifact."
#[test]
fn krark_clan_engineers_sacrifices_two_artifacts_to_destroy_target_artifact() {
    // Only one artifact controlled: cannot activate.
    let mut e_one = lk::game(
        SEED,
        &[krark_clan_engineers(), ornithopter()],
        &[fellwar_stone()],
        &[],
        &[],
    );
    lk::float(&mut e_one, lk::P0, &[(ManaColor::Red, 1)]);
    assert!(
        !lk::offered(&e_one, krark_clan_engineers(), lk::P0, 0),
        "requires two artifacts to sacrifice"
    );

    // Two artifacts controlled: sacrifices both and destroys target artifact.
    let mut e = lk::game(
        SEED,
        &[krark_clan_engineers(), ornithopter(), sol_ring()],
        &[fellwar_stone()],
        &[],
        &[],
    );
    let eng = lk::obj(&e, lk::P0, krark_clan_engineers());
    let thopter = lk::obj(&e, lk::P0, ornithopter());
    let ring = lk::obj(&e, lk::P0, sol_ring());
    let opp_stone = lk::obj(&e, lk::P1, fellwar_stone());
    assert_eq!(pt(&e, eng), (2, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    assert!(lk::offered(&e, krark_clan_engineers(), lk::P0, 0));
    activate(&mut e, lk::P0, krark_clan_engineers(), 0);
    lk::aim(&mut e, &[opp_stone], &[]);

    for sac in [thopter, ring] {
        let Pending::ChooseCards { player, .. } = e.pending().clone() else {
            panic!("expected artifact sacrifice prompt, got {:?}", e.pending());
        };
        e.apply(player, PlayerAction::ChooseObjects { objects: vec![sac] })
            .unwrap();
    }
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert_eq!(lk::zone_of(&e, thopter), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, ring), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, opp_stone), Zone::Graveyard);
}
