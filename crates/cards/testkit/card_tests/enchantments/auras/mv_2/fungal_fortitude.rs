//! Fungal Fortitude: its bearer comes back, tapped and to its owner.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("cf73d2e7-584f-41d0-8fc7-50d886dcf9fe")
}

/// "Enchanted creature gets +2/+0." and "When enchanted creature dies, return
/// it to the battlefield tapped under its owner's control."
#[test]
fn the_dead_creature_returns_to_its_owner_tapped() {
    let (bears, bolt) = (index::GRIZZLY_BEARS, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[], &[bears], &[card(), bolt], &[]);
    let theirs = kit::obj(&e, P1, bears);
    let aura = in_hand(&e, P0, card()).unwrap();
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 1)],
    );
    kit::cast_at(&mut e, P0, card(), &[theirs], &[]);
    assert_eq!(pt(&e, theirs), (4, 2));

    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, bolt, &[theirs], &[]);
    assert_eq!(kit::zone_of(&e, aura), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Battlefield);
    assert_eq!(e.state().object(theirs).unwrap().controller, P1);
    assert!(kit::tapped(&e, theirs));
    assert_eq!(pt(&e, theirs), (2, 2));
}
