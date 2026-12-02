//! `cards/creatures/promo_w4/matsu_tribe_sniper.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn matsu_tribe_sniper() -> CardIndex {
    card_index("c20728ac-c01c-470f-a43b-de6104836645")
}

/// Matsu-Tribe Sniper ({1}{G} 1/1 Snake Warrior Archer):
/// "{T}: This creature deals 1 damage to target creature with flying."
/// "Whenever this creature deals damage to a creature, tap that creature and it
/// doesn't untap during its controller's next untap step."
#[test]
fn matsu_tribe_sniper_pings_flier_and_freezes_it_through_next_untap() {
    let mut e = lk::game(
        SEED,
        &[matsu_tribe_sniper()],
        &[air_elemental(), grizzly_bears()],
        &[],
        &[],
    );
    let sniper = lk::obj(&e, lk::P0, matsu_tribe_sniper());
    let opp_air = lk::obj(&e, lk::P1, air_elemental());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(pt(&e, sniper), (1, 1));

    activate(&mut e, lk::P0, matsu_tribe_sniper(), 0);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected flying target choice, got {:?}", e.pending());
    };
    assert!(options.contains(&opp_air));
    assert!(
        !options.contains(&opp_bear),
        "can only target creatures with flying"
    );
    lk::aim(&mut e, &[opp_air], &[]);
    lk::settle(&mut e);

    assert!(lk::tapped(&e, sniper));
    assert_eq!(lk::damage_on(&e, opp_air), 1);
    assert!(
        lk::tapped(&e, opp_air),
        "damage trigger tapped Air Elemental"
    );

    // Stays tapped during opponent's next untap step.
    reach_their_main_phase(&mut e, lk::P1);
    assert!(
        lk::tapped(&e, opp_air),
        "doesn't untap during its controller's next untap step"
    );

    // Untaps on opponent's subsequent turn.
    reach_their_main_phase(&mut e, lk::P0);
    reach_their_main_phase(&mut e, lk::P1);
    assert!(!lk::tapped(&e, opp_air));
}
