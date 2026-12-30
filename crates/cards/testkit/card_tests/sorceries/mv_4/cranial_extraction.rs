#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::preset::RULES_REVISION;
use legends_kit::{self as lk, P0};

#[test]
fn a_hidden_hand_can_fail_to_find_but_a_graveyard_cannot() {
    let card = card_index("33528049-6ef7-4ace-89e1-b83993492193");
    for revision in [8, RULES_REVISION] {
        let (mut e, grave, hand) = lk::name_a_card_in_two_zones(revision, SEED, card);
        assert_eq!(lk::zone_of(&e, grave), Zone::Exile);
        if revision >= 9 {
            assert_eq!(lk::card_choice(&mut e), (P0, vec![hand]));
            lk::choose(&mut e, &[]);
        }
        lk::drive(&mut e, &[], false, 0);
        lk::settle(&mut e);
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
