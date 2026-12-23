//! Kianne, Corrupted Memory: her power says what may be cast at any time.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7fc9e800-da66-4dda-a56d-79daec9e943e")
}

/// In the opponent's turn she lets the Sol Ring be cast while she is 2/2 and
/// the Bears once she is 3/3.
#[test]
fn her_power_says_what_has_flash() {
    let (ring, bears) = (index::SOL_RING, index::GRIZZLY_BEARS);
    for (counters, artifact) in [(0, true), (1, false)] {
        let mut e = kit::game_now(SEED, &[card()], &[], &[ring, bears], &[]);
        let own = kit::obj(&e, P0, card());
        kit::set_counters(&mut e, own, CounterKind::P1P1, counters);
        pass_until(&mut e, |e| {
            e.state().turn.active == P1
                && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
        });
        kit::float(&mut e, P0, &[(ManaColor::Green, 3)]);
        assert_eq!(kit::castable(&e, P0, ring), artifact);
        assert_eq!(kit::castable(&e, P0, bears), !artifact);
    }
}

/// "Whenever you draw a card, put a +1/+1 counter on Kianne."
#[test]
fn a_card_drawn_is_a_counter() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let own = kit::obj(&e, P0, card());
    kit::next_main(&mut e, P0);
    assert_eq!(pt(&e, own), (3, 3));
}
