//! `cards/creatures/promo_w3/xantid_swarm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn xantid_swarm() -> CardIndex {
    card_index("13ba9ef8-2010-4d3f-8c62-85b7c5620031")
}

/// Xantid Swarm ({G} 0/1 Flying Insect):
/// "Whenever this creature attacks, defending player can't cast spells this
/// turn."
#[test]
fn xantid_swarm_locks_defending_player_out_of_casting_spells_for_the_turn() {
    let mut e = lk::game(SEED, &[xantid_swarm()], &[], &[], &[lightning_bolt()]);
    let swarm = lk::obj(&e, lk::P0, xantid_swarm());
    assert_eq!(pt(&e, swarm), (0, 1));
    assert!(keywords(&e, swarm).contains(KeywordSet::FLYING));

    // Before attacking, opponent can cast an instant when given priority.
    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    assert!(lk::castable(&e, lk::P1, lightning_bolt()));

    // Attack with Xantid Swarm -> attack trigger resolves before blockers.
    let _offer = lk::attack(&mut e, &[swarm]);
    lk::block(&mut e, &[]);

    // Pass priority to defending player during combat -> cannot cast spells.
    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    assert!(
        !lk::castable(&e, lk::P1, lightning_bolt()),
        "defending player cannot cast spells during combat after Xantid Swarm attacked"
    );

    // Still locked out in second main phase of the same turn.
    lk::through_combat(&mut e);
    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    assert!(
        !lk::castable(&e, lk::P1, lightning_bolt()),
        "lockout persists through the rest of the turn"
    );

    // Next turn, opponent may cast spells again.
    reach_their_main_phase(&mut e, lk::P1);
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    assert!(lk::castable(&e, lk::P1, lightning_bolt()));
}
