//! Fa'adiyah Seer: a drawn card that is no land is discarded.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8ba2f559-f9bd-48ef-9fef-6dffe768f4ed")
}

/// "{T}: Draw a card and reveal it. If it isn't a land card, discard it."
#[test]
fn a_land_is_kept_and_a_creature_discarded() {
    for (drawn, zone) in [
        (index::ISLAND, Zone::Hand),
        (index::GRIZZLY_BEARS, Zone::Graveyard),
    ] {
        let mut e = kit::game_now(SEED, &[card()], &[], &[drawn], &[]);
        let top = kit::put_on_top(&mut e, P0, drawn);
        kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
        assert_eq!(kit::zone_of(&e, top), zone, "{drawn:?}");
    }
}
