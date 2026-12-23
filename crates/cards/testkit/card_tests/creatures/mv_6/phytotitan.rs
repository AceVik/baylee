//! Phytotitan, played: it grows back at its owner's next upkeep, tapped, unless its card has moved.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("2541e0cd-2cc1-4e47-94e3-030c1cb1a6bd")
}

#[test]
fn it_returns_tapped_at_its_owners_next_upkeep() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[lightning_bolt()], &[]);
    let titan = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, lightning_bolt(), &[titan], &[]);
    assert_eq!(kit::zone_of(&e, titan), Zone::Graveyard);
    pass_until(&mut e, |e| {
        e.state().turn.active == P1 && e.state().turn.phase == Phase::SecondMain
    });
    assert_eq!(
        kit::zone_of(&e, titan),
        Zone::Graveyard,
        "not at the opponent's upkeep"
    );
    pass_until(&mut e, |e| {
        e.state().turn.active == P0
            && e.state().turn.step == Step::Upkeep
            && stack_is_empty(e)
            && e.state().object(titan).unwrap().zone == Zone::Battlefield
    });
    assert!(kit::tapped(&e, titan));
    kit::next_main(&mut e, P1);
    assert!(kit::tapped(&e, titan), "it came after the untap step");
}
