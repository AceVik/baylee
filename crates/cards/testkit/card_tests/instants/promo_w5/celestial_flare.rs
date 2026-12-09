//! `sets/2013/src/m14/celestial_flare.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn celestial_flare() -> CardIndex {
    card_index("efdaa3eb-e5d1-4438-b21d-2ec0fff44721")
}

/// Celestial Flare (`efdaa3eb-e5d1-4438-b21d-2ec0fff44721`) — {W}{W} Instant:
/// "Target player sacrifices an attacking or blocking creature of their choice."
#[test]
fn celestial_flare_forces_sacrifice_of_attacking_creature_only() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[],
        &[],
        &[celestial_flare()],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, P0, index::HILL_GIANT);

    lk::attack(&mut e, &[bears]);
    lk::block(&mut e, &[]);
    lk::pass_once(&mut e);

    lk::float(&mut e, P1, &[(ManaColor::White, 2)]);
    lk::announce(&mut e, P1, celestial_flare(), 0, 0, &[], &[P0]);
    lk::pass_once(&mut e);
    lk::pass_once(&mut e);

    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("expected sacrifice choice, got {:?}", e.pending());
    };
    assert_eq!(player, P0);
    assert_eq!(
        options,
        vec![bears],
        "only the attacking creature may be sacrificed"
    );
    e.apply(
        P0,
        PlayerAction::ChooseObjects {
            objects: vec![bears],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, giant), Zone::Battlefield);
    assert_eq!(lk::life(&e, P1), 20);
}
