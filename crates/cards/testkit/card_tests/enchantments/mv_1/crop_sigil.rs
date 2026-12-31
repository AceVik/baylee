use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn delirium_returns_the_creature_and_land_together() {
    let card = card_index("76ee013d-5293-4432-b425-649a2e82bd74");
    for (revision, before) in [(8, Zone::Hand), (RULES_REVISION, Zone::Graveyard)] {
        let mut e = lk::game_at_with(
            revision,
            SEED,
            &[card],
            &[],
            &[
                index::GRIZZLY_BEARS,
                index::ISLAND,
                index::SHOCK,
                index::DIVINATION,
            ],
            &[],
            |e| lk::yes_no(e, false),
        );
        let creature = lk::into_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
        let land = lk::graveyard_commander(&mut e, index::ISLAND);
        lk::into_graveyard(&mut e, P0, index::SHOCK);
        lk::float(&mut e, P0, &[(ManaColor::Green, 3)]);
        assert!(!lk::offered(&e, card, P0, 1));
        lk::into_graveyard(&mut e, P0, index::DIVINATION);
        activate(&mut e, P0, card, 1);
        lk::return_pair(&mut e, creature, land, before);
        assert!(in_graveyard(&e, P0, card).is_some());
    }
}
