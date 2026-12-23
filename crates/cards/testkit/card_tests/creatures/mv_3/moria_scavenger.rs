//! Moria Scavenger: rummages, and a discarded creature card joins the army.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("a598e824-ad8e-4947-896b-70c5275b615a")
}

/// Discards `card` to a Scavenger that came this turn; returns the tokens it
/// made with their size.
#[track_caller]
fn scavenge(fodder: CardIndex) -> Vec<(i16, i16)> {
    let mut e = kit::game_now(SEED, &[], &[], &[card(), fodder], &[]);
    let red_and_black = [(ManaColor::Black, 1), (ManaColor::Red, 2)];
    kit::float(&mut e, P0, &red_and_black);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let (paid, held) = (in_hand(&e, P0, fodder).unwrap(), kit::cards_in_hand(&e, P0));
    activate(&mut e, P0, card(), 0);
    kit::choose(&mut e, &[paid]);
    assert_eq!(kit::zone_of(&e, paid), Zone::Graveyard);
    assert!(kit::tapped(&e, kit::obj(&e, P0, card())));
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P0), held, "one discarded, one drawn");
    let all = e.state().zones.list(ZoneLocation::Battlefield);
    all.iter()
        .filter(|id| e.state().object(**id).is_some_and(|o| !o.is_card()))
        .map(|id| pt(&e, *id))
        .collect()
}

/// "{T}, Discard a card: Draw a card. If the discarded card was a creature
/// card, amass Orcs 1." With haste it does so the turn it comes.
#[test]
fn only_a_creature_card_amasses() {
    assert_eq!(scavenge(index::GRIZZLY_BEARS), [(1, 1)]);
    assert!(scavenge(index::LIGHTNING_BOLT).is_empty());
}
