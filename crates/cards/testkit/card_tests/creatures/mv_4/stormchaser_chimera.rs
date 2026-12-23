//! Stormchaser Chimera: as strong as the card on top after its scry costs.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("fccc57f6-2555-4ab3-b85a-83b524abe892")
}
use baylee_card_testkit::card_tests::partials_w1b_kit as wk;

#[test]
fn the_revealed_card_lends_it_power_and_stays() {
    let cards = [index::HILL_GIANT, index::GRIZZLY_BEARS, forest()];
    let mut e = kit::game_now(SEED, &[card()], &[], &cards, &[]);
    let chimera = kit::obj(&e, P0, card());
    let library = wk::replace_library(&mut e, P0, &cards);
    // The Giant stays on top, then goes to the bottom: four, then two more.
    for (goes, size) in [(false, (6, 3)), (true, (8, 3))] {
        kit::float(&mut e, P0, &[(ManaColor::Blue, 2), (ManaColor::Red, 2)]);
        activate(&mut e, P0, card(), 0);
        pass_until(&mut e, |e| matches!(e.pending(), Pending::Arrange { .. }));
        let down = if goes { &library[..1] } else { &[] };
        e.apply(P0, look_answer(&library[..1], down)).unwrap();
        kit::settle(&mut e);
        assert_eq!(pt(&e, chimera), size);
    }
    let order = [library[1], library[2], library[0]];
    assert_eq!(kit::top_of(&e, P0, 3), order, "revealed, not drawn");
}
