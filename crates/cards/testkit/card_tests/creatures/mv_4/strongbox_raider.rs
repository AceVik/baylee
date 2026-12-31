use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn raid_exiles_and_chooses_before_any_permission_to_play() {
    let card = card_index("ba5a2689-3578-4b1a-99d6-6b6d2356330e");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::GRIZZLY_BEARS],
            &[],
            &[card, index::MEMNITE],
            &[],
        );
        let bear = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        lk::attack(&mut e, &[bear]);
        lk::through_combat(&mut e);
        let top = lk::put_on_top(&mut e, P0, index::MEMNITE);
        lk::float(&mut e, P0, &[(ManaColor::Red, 4)]);
        lk::cast_until_asked(&mut e, P0, card);
        assert_eq!(matches!(e.pending(), Pending::YesNo { .. }), revision < 9);
        if revision < 9 {
            lk::may(&mut e, P0, true);
        }
        let (_, options) = lk::card_choice(&mut e);
        assert_eq!(options.len(), 2);
        assert_eq!(lk::zone_of(&e, top), Zone::Exile);
        lk::choose(&mut e, &[top]);
        lk::settle(&mut e);
        e.apply(P0, PlayerAction::CastSpell { card: top }).unwrap();
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, top), Zone::Battlefield);
    }
}
