//! `crates/cards/sets/2004/src/chk/devoted_retainer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn devoted_retainer() -> CardIndex {
    card_index("54970935-b3d3-4f65-a262-c4975f2787e5")
}

/// Devoted Retainer ({W} 1/1 Human Samurai):
/// "Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1
/// until end of turn.)"
#[test]
fn devoted_retainer_bushido_pumps_when_blocked_and_expires_at_eot() {
    let mut e = lk::game(
        SEED,
        &[devoted_retainer()],
        &[index::MERFOLK_OF_THE_PEARL_TRIDENT],
        &[],
        &[],
    );
    let retainer = lk::obj(&e, lk::P0, devoted_retainer());
    let merfolk = lk::obj(&e, lk::P1, index::MERFOLK_OF_THE_PEARL_TRIDENT);

    assert_eq!(pt(&e, retainer), (1, 1));

    let offer = lk::attack(&mut e, &[retainer]);
    assert!(lk::may_block(&offer, merfolk, retainer));
    lk::block(&mut e, &[(merfolk, retainer)]);
    lk::through_combat(&mut e);

    // Bushido 1 pumped Devoted Retainer to 2/2 so it killed the 1/1 and survived with 1 damage.
    assert_eq!(lk::zone_of(&e, merfolk), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, retainer), Zone::Battlefield);
    assert_eq!(pt(&e, retainer), (2, 2));
    assert_eq!(lk::damage_on(&e, retainer), 1);

    // Pump expires at end of turn.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, retainer), (1, 1));
}

#[test]
fn devoted_retainer_bushido_triggers_when_blocking() {
    let mut e = lk::game(
        SEED,
        &[devoted_retainer()],
        &[index::GRIZZLY_BEARS],
        &[],
        &[],
    );
    let retainer = lk::obj(&e, lk::P0, devoted_retainer());
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    reach_their_main_phase(&mut e, lk::P1);
    let offer = lk::attack(&mut e, &[bears]);
    assert!(lk::may_block(&offer, retainer, bears));
    lk::block(&mut e, &[(retainer, bears)]);
    lk::through_combat(&mut e);

    // As a 2/2 after Bushido 1, Devoted Retainer trades with the 2/2 Grizzly Bears.
    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, retainer), Zone::Graveyard);
}
