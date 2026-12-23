//! Sweep Away: home to the hand, or for an attacker to the top of the library.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c6901a89-ac7d-4797-a027-97bb1cf42e60")
}

/// P0 sweeps their own Bears away, attacking or not; an attacker's way home
/// is the `way`-th choice. Where the Bears are then.
fn swept(attacking: bool, way: usize) -> Zone {
    let mut e = kit::game_now(SEED, &[index::GRIZZLY_BEARS], &[], &[card()], &[]);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    if attacking {
        kit::attack(&mut e, &[bears]);
        kit::block(&mut e, &[]);
    }
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[bears], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. }) || stack_is_empty(e)
    });
    let asked = matches!(e.pending(), Pending::ChooseCastMode { player: P0, .. });
    assert_eq!(
        asked, attacking,
        "only an attacking creature leaves a choice"
    );
    if asked {
        e.apply(P0, PlayerAction::ChooseMode(way)).unwrap();
        kit::settle(&mut e);
    }
    if kit::zone_of(&e, bears) == Zone::Library {
        assert_eq!(kit::top_of(&e, P0, 1), [bears]);
    }
    kit::zone_of(&e, bears)
}

#[test]
fn only_an_attacker_may_go_on_top() {
    assert_eq!(swept(false, 0), Zone::Hand);
    assert_eq!(swept(true, 0), Zone::Hand, "you may");
    assert_eq!(swept(true, 1), Zone::Library);
}
