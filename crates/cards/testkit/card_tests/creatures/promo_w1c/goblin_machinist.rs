//! `cards/creatures/ons/goblin_machinist.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn goblin_machinist() -> CardIndex {
    card_index("c6c4cc65-6ccb-437b-ae97-3201be95b6df")
}

/// Goblin Machinist ({4}{R} 0/5 Goblin):
/// "{2}{R}: Reveal cards from the top of your library until you reveal a
/// nonland card. This creature gets +X/+0 until end of turn, where X is that
/// card's mana value. Put the revealed cards on the bottom of your library in
/// any order."
#[test]
fn goblin_machinist_reveals_until_nonland_pumps_by_mana_value_and_bottoms_revealed() {
    let mut e = lk::game(
        SEED,
        &[goblin_machinist()],
        &[],
        &[mountain(), sengir_vampire()],
        &[],
    );
    let machinist = lk::obj(&e, lk::P0, goblin_machinist());
    assert_eq!(pt(&e, machinist), (0, 5));

    let vamp = hand_to_library_top(&mut e, lk::P0, sengir_vampire());
    let mtn = hand_to_library_top(&mut e, lk::P0, mountain());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    activate(&mut e, lk::P0, goblin_machinist(), 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::Arrange { .. }) || stack_is_empty(e)
    });

    if let Pending::Arrange {
        player,
        cards,
        piles,
        ..
    } = e.pending().clone()
    {
        assert_eq!(player, lk::P0);
        assert_eq!(piles.len(), 1);
        assert!(cards.contains(&mtn));
        assert!(cards.contains(&vamp));
        e.apply(lk::P0, PlayerAction::Arrange { piles: vec![cards] })
            .unwrap();
    }
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, mtn), Zone::Library);
    assert_eq!(lk::zone_of(&e, vamp), Zone::Library);
    assert_eq!(pt(&e, machinist), (5, 5));

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, machinist), (0, 5));
}
