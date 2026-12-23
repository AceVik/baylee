//! It Doesn't Add Up: back from the graveyard, and suspected.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("dcfc8c59-d032-414d-9da6-125ebcb1366c")
}

/// "Return target creature card from your graveyard to the battlefield.
/// Suspect it. (It has menace and can't block.)"
#[test]
fn the_creature_returns_with_menace() {
    let angel = index::SERRA_ANGEL;
    let mut e = kit::game_now(SEED, &[], &[], &[card(), angel], &[]);
    let back = kit::into_graveyard(&mut e, P0, angel);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Black, 2), (ManaColor::Colorless, 3)],
    );
    kit::cast_at(&mut e, P0, card(), &[back], &[]);
    assert_eq!(kit::zone_of(&e, back), Zone::Battlefield);
    assert!(keywords(&e, back).contains(KeywordSet::MENACE));
}
