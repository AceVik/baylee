//! Severance Priest: a card out of a hand, and the token its owner gets back.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3a38bf69-511f-4851-870f-8a65641d832e")
}

/// "Target opponent reveals their hand. You may choose a nonland card from
/// it. If you do, exile that card." and "When this creature leaves the
/// battlefield, the exiled card's owner creates an X/X white Spirit creature
/// token, where X is the mana value of the exiled card."
#[test]
fn the_owner_of_the_exiled_card_gets_the_spirit() {
    let (angel, land, bolt) = (index::SERRA_ANGEL, index::FOREST, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), bolt], &[angel, land]);
    let theirs = in_hand(&e, P1, angel).unwrap();
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::White, 1),
            (ManaColor::Black, 1),
            (ManaColor::Green, 1),
        ],
    );
    cast_with_floating(&mut e, P0, card());
    kit::resolve_with(&mut e, &[theirs]);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Exile);
    assert!(in_hand(&e, P1, land).is_some());

    let priest = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, bolt, &[priest], &[]);
    assert_eq!(kit::zone_of(&e, priest), Zone::Graveyard);
    assert!(tokens_of(&e, P0).is_empty());
    let made = tokens_of(&e, P1);
    assert_eq!(made.len(), 1);
    assert_eq!(pt(&e, made[0]), (5, 5));
    assert_eq!(
        kit::zone_of(&e, theirs),
        Zone::Exile,
        "the card stays there"
    );
}
