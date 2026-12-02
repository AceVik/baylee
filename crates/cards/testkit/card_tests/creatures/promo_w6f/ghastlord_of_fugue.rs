//! `cards/creatures/promo_w6f/ghastlord_of_fugue.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ghastlord_of_fugue() -> CardIndex {
    card_index("fce163aa-c5d0-4147-8566-512321c0be8e")
}

/// Ghastlord of Fugue ({U/B}{U/B}{U/B}{U/B}{U/B} 4/4 Spirit Avatar):
/// "This creature can't be blocked."
/// "Whenever this creature deals combat damage to a player, that player
/// reveals their hand. You choose a card from it. That player exiles that card."
#[test]
fn ghastlord_of_fugue_is_unblockable_and_exiles_chosen_card_from_damaged_hand() {
    let mut e = lk::game(
        SEED,
        &[ghastlord_of_fugue()],
        &[serra_angel()],
        &[],
        &[grizzly_bears(), lightning_bolt()],
    );
    let ghastlord = lk::obj(&e, lk::P0, ghastlord_of_fugue());
    let angel = lk::obj(&e, lk::P1, serra_angel());
    let opp_bear = in_hand(&e, lk::P1, grizzly_bears()).unwrap();
    let opp_bolt = in_hand(&e, lk::P1, lightning_bolt()).unwrap();

    assert_eq!(pt(&e, ghastlord), (4, 4));
    assert!(keywords(&e, ghastlord).contains(KeywordSet::UNBLOCKABLE));

    // Serra Angel cannot block it.
    let offer = lk::attack(&mut e, &[ghastlord]);
    assert!(!lk::may_block(&offer, angel, ghastlord));
    lk::block(&mut e, &[]);

    // Combat damage trigger asks P0 to choose a card from P1's hand to exile.
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(player, lk::P0);
    assert_eq!((min, max), (1, 1));
    assert!(options.contains(&opp_bear));
    assert!(options.contains(&opp_bolt));

    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![opp_bolt],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 16);
    assert_eq!(lk::zone_of(&e, opp_bolt), Zone::Exile);
    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Hand);
}
