#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::preset::RULES_REVISION;
use legends_kit::{self as lk, P0};

#[test]
fn any_number_includes_leaving_matching_cards_in_both_zones() {
    let card = card_index("deeb942b-cf50-43f7-90a9-bdce4e42123a");
    for revision in [8, RULES_REVISION] {
        let (mut e, grave, hand) = lk::name_a_card_in_two_zones(revision, SEED, card);
        if revision >= 9 {
            assert_eq!(lk::card_choice(&mut e), (P0, vec![grave]));
            lk::choose(&mut e, &[]);
            assert_eq!(lk::card_choice(&mut e), (P0, vec![hand]));
            lk::choose(&mut e, &[]);
        }
        lk::drive(&mut e, &[], false, 0);
        lk::settle(&mut e);
        assert_eq!(
            lk::zone_of(&e, grave),
            if revision >= 9 {
                Zone::Graveyard
            } else {
                Zone::Exile
            }
        );
        assert_eq!(
            lk::zone_of(&e, hand),
            if revision >= 9 {
                Zone::Hand
            } else {
                Zone::Exile
            }
        );
    }
}
