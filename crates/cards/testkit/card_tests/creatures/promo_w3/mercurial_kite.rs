//! `cards/creatures/promo_w3/mercurial_kite.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn mercurial_kite() -> CardIndex {
    card_index("92f2a27d-3ec6-445c-9962-96b099f793ee")
}

/// Mercurial Kite ({3}{U} 2/2 Flying Bird):
/// "Whenever this creature deals combat damage to a creature, tap that
/// creature. That creature doesn't untap during its controller's next untap
/// step."
#[test]
fn mercurial_kite_taps_and_freezes_creature_it_deals_combat_damage_to() {
    let mut e = lk::game(SEED, &[mercurial_kite()], &[air_elemental()], &[], &[]);
    let kite = lk::obj(&e, lk::P0, mercurial_kite());
    let opp_air = lk::obj(&e, lk::P1, air_elemental());
    assert_eq!(pt(&e, kite), (2, 2));
    assert!(keywords(&e, kite).contains(KeywordSet::FLYING));
    assert!(!lk::tapped(&e, opp_air));

    let offer = lk::attack(&mut e, &[kite]);
    assert!(lk::may_block(&offer, opp_air, kite));
    lk::block(&mut e, &[(opp_air, kite)]);
    lk::through_combat(&mut e);

    // Kite dealt 2 combat damage to 4/4 Air Elemental -> tapped and frozen.
    assert_eq!(lk::zone_of(&e, opp_air), Zone::Battlefield);
    assert!(
        lk::tapped(&e, opp_air),
        "combat damage trigger tapped the blocking creature"
    );

    // Air Elemental stays tapped through P1's next untap step.
    reach_their_main_phase(&mut e, lk::P1);
    assert!(
        lk::tapped(&e, opp_air),
        "doesn't untap during its controller's next untap step"
    );

    // On P1's following turn, it untaps normally.
    reach_their_main_phase(&mut e, lk::P0);
    reach_their_main_phase(&mut e, lk::P1);
    assert!(
        !lk::tapped(&e, opp_air),
        "untaps on its controller's subsequent untap step"
    );
}
