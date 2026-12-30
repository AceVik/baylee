use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_raccoon_is_required_before_offering_the_discard() {
    let card = card_index("e07700e7-218a-45a3-9ee4-de2cc25cdc02");
    for revision in [8, RULES_REVISION] {
        for own in [index::MISTFORM_ULTIMUS, index::GRIZZLY_BEARS] {
            let mut e = lk::game_at(
                revision,
                SEED,
                &[own],
                &[index::HILL_GIANT],
                &[card, island(), forest()],
                &[],
            );
            let id = lk::obj(&e, P1, index::HILL_GIANT);
            lk::float(&mut e, P0, &[(ManaColor::Red, 2)]);
            lk::announce(&mut e, P0, card, 0, 0, &[id], &[]);
            lk::go_on(&mut e);
            assert_eq!(
                !stack_is_empty(&e),
                revision < 9 || own == index::MISTFORM_ULTIMUS
            );
            if !stack_is_empty(&e) {
                lk::drive(&mut e, &[], false, 0);
                lk::settle(&mut e);
            }
            assert_eq!(lk::zone_of(&e, id), Zone::Graveyard);
        }
    }
}
