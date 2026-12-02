//! `crates/cards/sets/2002/src/jud/barbarian_bully.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn barbarian_bully() -> CardIndex {
    card_index("5a88f616-986d-4e97-9457-26c783489123")
}

/// Barbarian Bully ({2}{R} 2/2 Human Barbarian):
/// "Discard a card at random: This creature gets +2/+2 until end of turn
/// unless a player has this creature deal 4 damage to them. Activate only
/// once each turn."
#[test]
fn barbarian_bully_pumps_when_no_player_takes_four_and_enforces_once_per_turn() {
    // Empty hand cannot pay "Discard a card at random".
    let e_empty = lk::game(SEED, &[barbarian_bully()], &[], &[], &[]);
    assert!(
        !lk::offered(&e_empty, barbarian_bully(), lk::P0, 0),
        "Barbarian Bully requires a card in hand"
    );

    // Neither player takes 4 damage -> +2/+2 until EOT, and cannot activate twice this turn.
    let mut e = lk::game(SEED, &[barbarian_bully()], &[], &[forest(), plains()], &[]);
    let bully = lk::obj(&e, lk::P0, barbarian_bully());
    activate(&mut e, lk::P0, barbarian_bully(), 0);
    assert_eq!(
        hand_size(&e, lk::P0),
        1,
        "one card discarded at random as cost"
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P0)).len(),
        1
    );

    // APNAP order: P0 declines, then P1 declines -> Bully gets +2/+2 until EOT.
    lk::pass_once(&mut e);
    lk::pass_once(&mut e);
    assert!(matches!(e.pending(), Pending::YesNo { player, .. } if *player == lk::P0));
    lk::yes_no(&mut e, false);
    assert!(matches!(e.pending(), Pending::YesNo { player, .. } if *player == lk::P1));
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);

    assert_eq!(pt(&e, bully), (4, 4));
    assert_eq!(lk::life(&e, lk::P0), 20);
    assert_eq!(lk::life(&e, lk::P1), 20);
    assert!(
        !lk::offered(&e, barbarian_bully(), lk::P0, 0),
        "once-each-turn limit blocks a second activation despite a card still in hand"
    );

    // Pump expires at end of turn.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, bully), (2, 2));
}

/// If a player chooses to have Barbarian Bully deal 4 damage to them,
/// Barbarian Bully does not get +2/+2.
#[test]
fn barbarian_bully_deals_four_damage_instead_of_pumping_when_player_accepts() {
    let mut e = lk::game(SEED, &[barbarian_bully()], &[], &[forest()], &[]);
    let bully = lk::obj(&e, lk::P0, barbarian_bully());

    activate(&mut e, lk::P0, barbarian_bully(), 0);
    lk::pass_once(&mut e);
    lk::pass_once(&mut e);
    lk::yes_no(&mut e, false);
    assert!(matches!(e.pending(), Pending::YesNo { player, .. } if *player == lk::P1));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(
        lk::life(&e, lk::P1),
        16,
        "Barbarian Bully dealt 4 damage to P1"
    );
    assert_eq!(
        pt(&e, bully),
        (2, 2),
        "taking 4 damage prevented the +2/+2 pump"
    );
}
