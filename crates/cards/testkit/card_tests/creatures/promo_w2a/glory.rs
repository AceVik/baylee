//! `cards/creatures/promo_w2a/glory.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn glory() -> CardIndex {
    card_index("3853ef6a-6771-4708-8ed5-d667f646de5a")
}

/// Glory ({3}{W}{W} 3/3 Flying Incarnation):
/// "{2}{W}: Choose a color. Creatures you control gain protection from the
/// chosen color until end of turn. Activate only if this card is in your
/// graveyard."
#[test]
fn glory_activates_only_in_graveyard_and_grants_protection_from_chosen_color() {
    let mut e = lk::game(
        SEED,
        &[glory(), grizzly_bears()],
        &[gray_ogre(), grizzly_bears()],
        &[vindicate()],
        &[],
    );
    let glory_id = lk::obj(&e, lk::P0, glory());
    let my_bear = lk::obj(&e, lk::P0, grizzly_bears());
    let opp_red = lk::obj(&e, lk::P1, gray_ogre());
    let opp_green = lk::obj(&e, lk::P1, grizzly_bears());

    assert!(keywords(&e, glory_id).contains(KeywordSet::FLYING));
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 3)]);
    assert!(
        !lk::offered(&e, glory(), lk::P0, 0),
        "cannot activate Glory while it is on the battlefield"
    );

    // Send Glory to P0's graveyard with Vindicate.
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 2)]);
    lk::cast_at(&mut e, lk::P0, vindicate(), &[glory_id], &[]);
    assert_eq!(lk::zone_of(&e, glory_id), Zone::Graveyard);

    // Now activate Glory from P0's graveyard for {2}{W}, choosing Red.
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 3)]);
    assert!(
        lk::offered(&e, glory(), lk::P0, 0),
        "Glory's ability is offered from your graveyard"
    );
    activate(&mut e, lk::P0, glory(), 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    e.apply(lk::P0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    lk::settle(&mut e);

    // Red creature cannot block my_bear, while green creature still can.
    let offer = lk::attack(&mut e, &[my_bear]);
    assert!(
        !lk::may_block(&offer, opp_red, my_bear),
        "protection from red stops Gray Ogre from blocking"
    );
    assert!(
        lk::may_block(&offer, opp_green, my_bear),
        "non-red Grizzly Bears may still block"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);
}
