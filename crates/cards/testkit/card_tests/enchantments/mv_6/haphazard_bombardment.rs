//! Haphazard Bombardment: four aimed at, one hit each turn, the last one
//! spared.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("fc1eb1c9-b22b-41a1-8b13-94a0e758db0f")
}
use baylee_cards_dsl::counters;

fn aimed(e: &Engine<RegistryLookup>) -> Vec<ObjectId> {
    let table = e.state().zones.list(ZoneLocation::Battlefield).clone();
    let counted = |id: &ObjectId| e.state().object(*id).unwrap().counters.get(counters::AIM) > 0;
    table.into_iter().filter(counted).collect()
}

/// Four nonenchantment permanents you don't control are chosen; each of your
/// end steps destroys one of them at random until fewer than two are left.
#[test]
fn it_hits_until_one_is_left() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let board = [
        bears,
        giant,
        forest(),
        sol_ring(),
        sol_ring(),
        index::GLORIOUS_ANTHEM,
    ];
    let mut e = kit::game_now(SEED, &[bears], &board, &[card()], &[]);
    let anthem = kit::obj(&e, P1, index::GLORIOUS_ANTHEM);
    let mine = kit::obj(&e, P0, bears);
    kit::float(&mut e, P0, &[(ManaColor::Red, 6)]);
    cast_with_floating(&mut e, P0, card());
    let (chooser, offer) = kit::card_choice(&mut e);
    assert_eq!((chooser, offer.len()), (P0, 5));
    assert!(
        !offer.contains(&anthem) && !offer.contains(&mine),
        "{offer:?}"
    );
    let four = offer[..4].to_vec();
    kit::choose(&mut e, &four);
    kit::settle(&mut e);
    assert_eq!(aimed(&e).len(), 4);

    for left in [3, 2, 1, 1] {
        reach_their_main_phase(&mut e, P1);
        let now = aimed(&e);
        assert_eq!(now.len(), left, "one a turn, and none of a single one");
        assert!(now.iter().all(|id| four.contains(id)));
        kit::next_main(&mut e, P0);
        assert_eq!(aimed(&e).len(), left, "not at the opponent's end step");
    }
    let gone = four
        .iter()
        .filter(|id| kit::zone_of(&e, **id) == Zone::Graveyard);
    assert_eq!(gone.count(), 3);
    assert_eq!(kit::zone_of(&e, offer[4]), Zone::Battlefield);
}
