//! `cards/creatures/promo_w2a/carrion_rats.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn carrion_rats() -> CardIndex {
    card_index("1aa6b31b-cd30-4741-abc6-2ef72e445630")
}

/// Carrion Rats ({B} 2/1 Rat):
/// "Whenever this creature attacks or blocks, any player may exile a card from
/// their graveyard. If a player does, this creature assigns no combat damage
/// this turn."
#[test]
fn carrion_rats_opponent_exiles_one_card_on_attack_to_stop_combat_damage() {
    let mut e = lk::game(SEED, &[carrion_rats()], &[], &[], &[]);
    seed_graveyard(&mut e, lk::P1, 1);
    let rats = lk::obj(&e, lk::P0, carrion_rats());
    let gy_card = e.state().zones.list(ZoneLocation::Graveyard(lk::P1))[0];

    let _ = lk::attackers_offered(&mut e);
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(rats, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: vec![gy_card],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, gy_card), Zone::Exile);
    assert_eq!(
        lk::life(&e, lk::P1),
        20,
        "exiling a graveyard card prevented Carrion Rats' combat damage"
    );
}

#[test]
fn carrion_rats_deals_damage_when_declined_and_triggers_on_block() {
    let mut e = lk::game(SEED, &[carrion_rats()], &[grizzly_bears()], &[], &[]);
    seed_graveyard(&mut e, lk::P1, 1);
    let rats = lk::obj(&e, lk::P0, carrion_rats());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());

    // Turn 1: P0 attacks, P1 declines to exile -> P1 takes 2 combat damage.
    let _ = lk::attackers_offered(&mut e);
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(rats, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);

    // Advance through P1 and P0 turns so Carrion Rats untaps, then P1 attacks with Bears.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    reach_their_main_phase(&mut e, lk::P1);
    let _ = lk::attack(&mut e, &[bear]);
    let gy_card = e.state().zones.list(ZoneLocation::Graveyard(lk::P1))[0];
    lk::block(&mut e, &[(rats, bear)]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: vec![gy_card],
        },
    )
    .unwrap();
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, gy_card), Zone::Exile);
    assert_eq!(
        lk::zone_of(&e, bear),
        Zone::Battlefield,
        "blocker assigned no combat damage, so 2/2 Bear survived"
    );
    assert_eq!(lk::zone_of(&e, rats), Zone::Graveyard);
}
