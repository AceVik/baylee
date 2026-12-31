use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn only_a_chandra_offers_the_discard() {
    let card = card_index("a57ad23b-cff3-45e5-98b3-1b20224aaa19");
    for revision in [8, RULES_REVISION] {
        for target in [index::HILL_GIANT, index::CHANDRA_PYROGENIUS] {
            let mut e = lk::game_at(
                revision,
                SEED,
                &[],
                &[target],
                &[card, island(), forest()],
                &[],
            );
            let id = lk::obj(&e, P1, target);
            lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
            lk::announce(&mut e, P0, card, 0, 0, &[id], &[]);
            lk::go_on(&mut e);
            assert_eq!(
                !stack_is_empty(&e),
                revision < 9 || target == index::CHANDRA_PYROGENIUS
            );
            if !stack_is_empty(&e) {
                lk::drive(&mut e, &[], false, 0);
                lk::settle(&mut e);
            }
            assert_eq!(lk::cards_in_hand(&e, P0), 2);
        }
    }
}
