//! Mandate of Abaddon — {3}{B} — Sorcery
//! Everything weaker than your chosen one.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("20582c7b-edd3-4189-98ec-8fabd39034b0")
}

/// "Choose target creature you control. Destroy all creatures with power less
/// than that creature's power." Yours too, and an equal survives.
#[test]
fn everything_with_less_power_dies_on_both_sides() {
    let (giant, bears, wurm) = (index::HILL_GIANT, index::GRIZZLY_BEARS, index::CRAW_WURM);
    let board = [giant, bears];
    let mut e = kit::game_now(SEED, &board, &[giant, bears, wurm], &[card()], &[]);
    let [chosen, small] = board.map(|c| kit::obj(&e, P0, c));
    let [equal, weak, big] = [giant, bears, wurm].map(|c| kit::obj(&e, P1, c));
    let mana = [(ManaColor::Black, 1), (ManaColor::Colorless, 3)];
    kit::float(&mut e, P0, &mana);
    cast_with_floating(&mut e, P0, card());
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("a target was expected, got {:?}", e.pending())
    };
    assert_eq!(options.len(), 2, "a creature you control");
    kit::aim(&mut e, &[chosen], &[]);
    kit::settle(&mut e);
    for dead in [small, weak] {
        assert_eq!(kit::zone_of(&e, dead), Zone::Graveyard);
    }
    for alive in [chosen, equal, big] {
        assert_eq!(kit::zone_of(&e, alive), Zone::Battlefield);
    }
}
