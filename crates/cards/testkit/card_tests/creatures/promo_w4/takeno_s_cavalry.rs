//! `cards/creatures/promo_w4/takeno_s_cavalry.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn takeno_s_cavalry() -> CardIndex {
    card_index("c5577514-d2af-4904-9f94-b472228c6e3d")
}

/// Takeno's Cavalry ({3}{W} 1/1 Human Samurai Archer):
/// "Bushido 1"
/// "{T}: This creature deals 1 damage to target attacking or blocking Spirit."
#[test]
fn takenos_cavalry_pings_attacking_spirit_only_and_has_bushido_1() {
    let mut e = lk::game(
        SEED,
        &[takeno_s_cavalry()],
        &[
            index::GEIST_OF_THE_MOORS,
            index::MURMURING_PHANTASM,
            grizzly_bears(),
        ],
        &[],
        &[],
    );
    let cav = lk::obj(&e, lk::P0, takeno_s_cavalry());
    let opp_geist = lk::obj(&e, lk::P1, index::GEIST_OF_THE_MOORS);
    let opp_phantasm = lk::obj(&e, lk::P1, index::MURMURING_PHANTASM);
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(pt(&e, cav), (1, 1));

    // P1 attacks with 3/1 Spirit (Geist) and 2/2 Bear; Phantasm (Spirit) stays back.
    reach_their_main_phase(&mut e, lk::P1);
    let _ = lk::attackers_offered(&mut e);
    e.apply(
        lk::P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![
                (opp_geist, Defender::Player(lk::P0)),
                (opp_bear, Defender::Player(lk::P0)),
            ],
        },
    )
    .unwrap();
    lk::pass_once(&mut e);

    // Ability 1 ({T}) can only target attacking/blocking Spirit (Geist).
    activate(&mut e, lk::P0, takeno_s_cavalry(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!(
            "expected attacking/blocking Spirit target, got {:?}",
            e.pending()
        );
    };
    assert!(options.contains(&opp_geist));
    assert!(!options.contains(&opp_bear), "Bear is not a Spirit");
    assert!(
        !options.contains(&opp_phantasm),
        "Phantasm is neither attacking nor blocking"
    );
    lk::aim(&mut e, &[opp_geist], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, opp_geist), Zone::Graveyard);

    // Bushido 1: 1/1 Cavalry becomes 2/2 when blocking 2/2 Bear and trades with it.
    let mut e2 = lk::game(SEED, &[takeno_s_cavalry()], &[grizzly_bears()], &[], &[]);
    let cav2 = lk::obj(&e2, lk::P0, takeno_s_cavalry());
    let bear2 = lk::obj(&e2, lk::P1, grizzly_bears());
    reach_their_main_phase(&mut e2, lk::P1);
    let _ = lk::attack(&mut e2, &[bear2]);
    lk::block(&mut e2, &[(cav2, bear2)]);
    lk::through_combat(&mut e2);
    assert_eq!(
        lk::zone_of(&e2, bear2),
        Zone::Graveyard,
        "Bushido 1 pumped Cavalry to 2/2, killing 2/2 Bear"
    );
}
