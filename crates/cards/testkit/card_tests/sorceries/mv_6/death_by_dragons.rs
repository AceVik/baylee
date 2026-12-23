//! Death by Dragons, played: one player goes without.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as kit, seats_kit as seats};
use kit::{P0, P1};
use seats::P2;

fn card() -> CardIndex {
    card_index("88e912e3-0548-4a4a-94c1-c804093ca1b0")
}

fn dragons_after_aiming_at(target: PlayerId) -> [usize; 3] {
    let mut e = seats::table(SEED, &[(&[], &[card()]), (&[], &[]), (&[], &[])]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 6)]);
    kit::cast_at(&mut e, P0, card(), &[], &[target]);
    [P0, P1, P2].map(|seat| {
        let dragons = seats::tokens(&e, seat);
        for &dragon in &dragons {
            assert_eq!(pt(&e, dragon), (5, 5));
            assert!(keywords(&e, dragon).contains(KeywordSet::FLYING));
        }
        dragons.len()
    })
}

#[test]
fn everybody_but_the_target_gets_a_dragon() {
    assert_eq!(dragons_after_aiming_at(P1), [1, 0, 1]);
    assert_eq!(dragons_after_aiming_at(P0), [0, 1, 1], "also at yourself");
}
