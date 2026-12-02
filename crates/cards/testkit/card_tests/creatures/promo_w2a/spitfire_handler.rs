//! `cards/creatures/promo_w2a/spitfire_handler.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn spitfire_handler() -> CardIndex {
    card_index("01990628-12b4-49c9-af3d-03120891efc4")
}

/// Spitfire Handler ({1}{R} 1/1 Goblin):
/// "This creature can't block creatures with power greater than this
/// creature's power."
/// "{R}: This creature gets +1/+0 until end of turn."
#[test]
fn spitfire_handler_cannot_block_higher_power_until_pumped() {
    let mut e = lk::game(
        SEED,
        &[spitfire_handler()],
        &[mons_s_goblin_raiders(), grizzly_bears()],
        &[],
        &[],
    );
    let handler = lk::obj(&e, lk::P0, spitfire_handler());
    let raider = lk::obj(&e, lk::P1, mons_s_goblin_raiders());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());

    // At 1/1, Spitfire Handler can block 1/1 Raider but cannot block 2/2 Bear.
    reach_their_main_phase(&mut e, lk::P1);
    let offer = lk::attack(&mut e, &[raider, bear]);
    assert!(lk::may_block(&offer, handler, raider));
    assert!(
        !lk::may_block(&offer, handler, bear),
        "1/1 Spitfire Handler cannot block 2/2 Grizzly Bears"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    // On P1's next turn, pump Spitfire Handler to 2/1 before blockers so it can block Bear.
    reach_their_main_phase(&mut e, lk::P0);
    reach_their_main_phase(&mut e, lk::P1);
    let _ = lk::attackers_offered(&mut e);
    e.apply(
        lk::P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(bear, Defender::Player(lk::P0))],
        },
    )
    .unwrap();
    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::use_ability(&mut e, lk::P0, spitfire_handler(), 1, &[], &[]);
    assert_eq!(pt(&e, handler), (2, 1));

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    let Pending::ChooseBlockers { blockers, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(
        lk::may_block(&blockers, handler, bear),
        "pumped 2/1 Spitfire Handler can now block 2/2 Grizzly Bears"
    );
    lk::block(&mut e, &[(handler, bear)]);
    lk::through_combat(&mut e);
    assert_eq!(lk::zone_of(&e, bear), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, handler), Zone::Graveyard);
}
