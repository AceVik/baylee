//! `dis/ratcatcher.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::event::Cause;
use baylee_engine::zone::ZonePosition;

fn ratcatcher() -> CardIndex {
    card_index("acba24c1-168c-473b-96bb-1ba836c69f22")
}

/// Fear restricts blockers to black or artifact creatures; at the beginning of
/// your upkeep you may search your library for a Rat card into your hand.
#[test]
fn ratcatcher_has_fear_and_tutors_a_rat_at_upkeep() {
    let mut e = lk::game(
        SEED,
        &[],
        &[grizzly_bears(), scathe_zombies()],
        &[ratcatcher(), index::NEZUMI_BLADEBLESSER],
        &[],
    );
    let rat = in_hand(&e, lk::P0, index::NEZUMI_BLADEBLESSER).expect("Rat in hand");
    e.dev_state_mut(lk::P0)
        .unwrap()
        .move_object(
            rat,
            ZoneLocation::Library(lk::P0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    e.refresh_offer();

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 4), (ManaColor::Black, 2)],
    );
    lk::cast_at(&mut e, lk::P0, ratcatcher(), &[], &[]);
    let catcher = lk::obj(&e, lk::P0, ratcatcher());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    let zombies = lk::obj(&e, lk::P1, scathe_zombies());

    // Next P0 upkeep: accept search and fetch the Rat card into hand.
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0 && matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut e, true);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![rat] })
        .unwrap();
    lk::settle(&mut e);
    assert!(in_hand(&e, lk::P0, index::NEZUMI_BLADEBLESSER).is_some());

    // Fear: green Bear cannot block, black Scathe Zombies can.
    let offer = lk::attack(&mut e, &[catcher]);
    assert!(!lk::may_block(&offer, bear, catcher));
    assert!(lk::may_block(&offer, zombies, catcher));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
}
