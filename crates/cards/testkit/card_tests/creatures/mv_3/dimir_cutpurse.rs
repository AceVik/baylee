use super::*;
use baylee_core::preset::RULES_REVISION;
use legends_kit::{self as lk, P0, P1};

#[test]
fn damaged_player_discards_before_the_draw() {
    let card = card_index("56c1a548-c80c-432b-bf92-d4ef6117b298");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[card], &[], &[], &[island(), forest()]);
        let id = lk::obj(&e, P0, card);
        let before = lk::cards_in_hand(&e, P0);
        lk::attack(&mut e, &[id]);
        let (who, options) = lk::card_choice(&mut e);
        assert_eq!(who, P1);
        assert_eq!(
            lk::cards_in_hand(&e, P0),
            before + usize::from(revision < 9)
        );
        lk::choose(&mut e, &options[..1]);
        lk::settle(&mut e);
        assert_eq!(lk::cards_in_hand(&e, P0), before + 1);
    }
}
