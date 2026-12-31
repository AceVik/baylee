use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn the_copies_of_took_and_the_bear_share_one_food() {
    let card = card_index("4372b729-dc3d-4469-8fc5-811cc787d653");
    // At 8 the newly made Took also adds a Food to the Bear's creation.
    for (revision, food) in [(8, 3), (RULES_REVISION, 1)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::PEREGRIN_TOOK, card, index::GRIZZLY_BEARS],
            &[],
            &[],
            &[],
        );
        let oko = lk::obj(&e, P0, card);
        lk::set_counters(&mut e, oko, baylee_cards_dsl::CounterKind::Loyalty, 5);
        let took = lk::obj(&e, P0, index::PEREGRIN_TOOK);
        activate(&mut e, P0, card, 3);
        lk::go_on(&mut e);
        e.apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![took],
            },
        )
        .unwrap();
        lk::settle(&mut e);
        assert_eq!(lk::foods(&e, P0), food);
    }
}
