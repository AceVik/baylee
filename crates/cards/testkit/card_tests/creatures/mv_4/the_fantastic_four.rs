#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn the_spell_trigger_excludes_the_mode_chosen_on_entry() {
    use baylee_engine::choice::CastModeKind;
    for revision in [8, RULES_REVISION] {
        let card = index::THE_FANTASTIC_FOUR;
        let mut e = lk::game_at(revision, SEED, &[], &[], &[card, index::HILL_GIANT], &[]);
        lk::float(&mut e, P0, &ManaColor::ALL.map(|c| (c, 1)));
        cast_with_floating(&mut e, P0, card);
        lk::go_on(&mut e);
        e.apply(P0, PlayerAction::ChooseMode(0)).unwrap();
        lk::settle(&mut e);
        assert_eq!(tokens_of(&e, P0).len(), 1);
        lk::float(&mut e, P0, &[(ManaColor::Red, 4)]);
        cast_with_floating(&mut e, P0, index::HILL_GIANT);
        lk::go_on(&mut e);
        let Pending::ChooseCastMode { options, .. } = e.pending() else {
            panic!("expected modes, got {:?}", e.pending())
        };
        assert_eq!(
            options.iter().any(|o| o.kind == CastModeKind::Mode(0)),
            revision < 9
        );
        let draw = choose_cast_kind(&e, CastModeKind::Mode(3));
        e.apply(P0, PlayerAction::ChooseMode(draw)).unwrap();
        lk::settle(&mut e);
        assert_eq!(lk::cards_in_hand(&e, P0), 1);
    }
}
