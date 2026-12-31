use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn both_targets_leave_together_before_the_discard() {
    let card = card_index("6eaa343d-0097-4f05-80ab-deb016d4e15e");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::TORMOD_THE_DESECRATOR],
            &[],
            &[card, index::SHOCK, index::DIVINATION],
            &[],
        );
        let instant = lk::into_graveyard(&mut e, P0, index::SHOCK);
        let sorcery = lk::into_graveyard(&mut e, P0, index::DIVINATION);
        lk::float(&mut e, P0, &[(ManaColor::Red, 3)]);
        cast_with_floating(&mut e, P0, card);
        lk::aim(&mut e, &[instant], &[]);
        lk::aim(&mut e, &[sorcery], &[]);
        let (_, options) = lk::card_choice(&mut e);
        assert!(options.contains(&instant) && options.contains(&sorcery));
        lk::choose(&mut e, &[sorcery]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, instant), Zone::Hand);
        assert_eq!(lk::zone_of(&e, sorcery), Zone::Graveyard);
        assert_eq!(tokens_of(&e, P0).len(), 1);
    }
}
