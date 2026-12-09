//! `sets/2012/src/rtr/launch_party.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn launch_party() -> CardIndex {
    card_index("f713a6b4-bd9c-4bc3-9e00-26ecf16e4a92")
}

/// Launch Party (`f713a6b4-bd9c-4bc3-9e00-26ecf16e4a92`) — {3}{B} Instant:
/// "As an additional cost to cast this spell, sacrifice a creature.
/// Destroy target creature. Its controller loses 2 life."
#[test]
fn launch_party_sacrifices_creature_destroys_target_and_drains_controller() {
    let mut e = lk::game(
        SEED,
        &[index::LLANOWAR_ELVES],
        &[index::HILL_GIANT],
        &[launch_party()],
        &[],
    );
    let elves = lk::obj(&e, P0, index::LLANOWAR_ELVES);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);

    lk::float(&mut e, P0, &[(ManaColor::Black, 4)]);
    cast_with_floating(&mut e, P0, launch_party());
    for _ in 0..5 {
        match e.pending().clone() {
            Pending::ChooseTargets { .. } => lk::aim(&mut e, &[giant], &[]),
            Pending::ChooseCards { .. } => {
                e.apply(
                    P0,
                    PlayerAction::ChooseObjects {
                        objects: vec![elves],
                    },
                )
                .unwrap();
            }
            Pending::Priority { .. } => break,
            other => panic!("unexpected pending: {other:?}"),
        }
    }
    lk::settle(&mut e);

    assert_eq!(
        lk::zone_of(&e, elves),
        Zone::Graveyard,
        "sacrificed as cost"
    );
    assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard, "target destroyed");
    assert_eq!(lk::life(&e, P1), 18, "controller loses 2 life");
}

#[test]
fn launch_party_cannot_be_cast_without_a_creature_to_sacrifice() {
    let mut e = lk::game(SEED, &[], &[index::HILL_GIANT], &[launch_party()], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Black, 4)]);
    assert!(!lk::castable(&e, P0, launch_party()));
}
