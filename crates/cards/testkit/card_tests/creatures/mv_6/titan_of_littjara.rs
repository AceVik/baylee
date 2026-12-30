use super::*;
use baylee_core::{
    generated::{index, subtypes},
    preset::RULES_REVISION,
};
use legends_kit::{self as lk, P0, P1};

#[test]
fn choosing_to_draw_still_costs_a_discard_when_the_draw_is_replaced() {
    let card = card_index("f62250c6-0832-46c8-a800-806589504f5f");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::GRIZZLY_BEARS],
            &[index::NOTION_THIEF],
            &[card, forest(), island()],
            &[],
        );
        let before = lk::cards_in_hand(&e, P1);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 6)]);
        lk::cast_until_asked(&mut e, P0, card);
        e.apply(P0, PlayerAction::ChooseSubtype(subtypes::creature::BEAR))
            .unwrap();
        lk::go_on(&mut e);
        lk::may(&mut e, P0, true);
        let (_, options) = lk::card_choice(&mut e);
        lk::choose(&mut e, &options[..1]);
        lk::settle(&mut e);
        assert_eq!(lk::cards_in_hand(&e, P1), before + 1);
        assert_eq!(lk::cards_in_hand(&e, P0), 1);
    }
}

#[test]
fn a_draw_limit_rules_out_the_offer_and_the_discard_together() {
    let card = card_index("f62250c6-0832-46c8-a800-806589504f5f");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::GRIZZLY_BEARS; 2],
            &[index::NARSET_PARTER_OF_VEILS],
            &[card, forest()],
            &[],
        );
        lk::float(&mut e, P0, &[(ManaColor::Blue, 6)]);
        lk::cast_until_asked(&mut e, P0, card);
        e.apply(P0, PlayerAction::ChooseSubtype(subtypes::creature::BEAR))
            .unwrap();
        lk::go_on(&mut e);
        assert!(
            matches!(e.pending(), Pending::Priority { .. }),
            "{:?}",
            e.pending()
        );
        assert!(stack_is_empty(&e));
        assert_eq!(lk::cards_in_hand(&e, P0), 1);
    }
}
