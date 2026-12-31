use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn return_the_instant_and_sorcery_together_then_exile_the_spell() {
    let card = card_index("1c0a72dc-4756-4d60-b6b4-4c2c69699efd");
    for (revision, before) in [(8, Zone::Hand), (RULES_REVISION, Zone::Graveyard)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[],
            &[card, index::SHOCK, index::DIVINATION],
            &[],
        );
        let spell = in_hand(&e, P0, card).unwrap();
        let instant = lk::into_graveyard(&mut e, P0, index::SHOCK);
        let sorcery = lk::graveyard_commander(&mut e, index::DIVINATION);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
        cast_with_floating(&mut e, P0, card);
        lk::return_pair(&mut e, instant, sorcery, before);
        assert_eq!(lk::zone_of(&e, spell), Zone::Exile);
    }
}
