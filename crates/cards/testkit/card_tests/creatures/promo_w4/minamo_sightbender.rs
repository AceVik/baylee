//! `cards/creatures/promo_w4/minamo_sightbender.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn minamo_sightbender() -> CardIndex {
    card_index("c4f1d8c8-29e5-43fe-8281-7d42d0173dc5")
}

/// Minamo Sightbender ({1}{U} 1/2 Human Wizard):
/// "{X}, {T}: Target creature with power X or less can't be blocked this turn."
#[test]
fn minamo_sightbender_makes_creature_with_power_at_most_x_unblockable() {
    let mut e = lk::game(
        SEED,
        &[minamo_sightbender(), grizzly_bears(), craw_wurm()],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let bender = lk::obj(&e, lk::P0, minamo_sightbender());
    let my_bear = lk::obj(&e, lk::P0, grizzly_bears());
    let wurm = lk::obj(&e, lk::P0, craw_wurm());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(pt(&e, bender), (1, 2));

    // Announce X = 2 -> Grizzly Bears (power 2) is legal, Craw Wurm (power 6) is not.
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, lk::P0, minamo_sightbender(), 0);
    let Pending::ChooseNumber { player, max, .. } = e.pending().clone() else {
        panic!("expected ChooseNumber for X, got {:?}", e.pending());
    };
    assert_eq!(max, 2);
    e.apply(player, PlayerAction::ChooseNumber(2)).unwrap();

    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice, got {:?}", e.pending());
    };
    assert!(options.contains(&my_bear), "power 2 <= X=2 is legal");
    assert!(!options.contains(&wurm), "power 6 > X=2 is illegal");
    lk::aim(&mut e, &[my_bear], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert!(lk::tapped(&e, bender));
    assert!(keywords(&e, my_bear).contains(KeywordSet::UNBLOCKABLE));

    let offer = lk::attack(&mut e, &[my_bear]);
    assert!(!lk::may_block(&offer, opp_bear, my_bear));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);

    // Effect wears off at end of turn.
    reach_their_main_phase(&mut e, lk::P1);
    assert!(!keywords(&e, my_bear).contains(KeywordSet::UNBLOCKABLE));
}
