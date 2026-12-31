use super::*;
use baylee_core::preset::RULES_REVISION;
use legends_kit::{self as lk, P0, P1};

#[test]
fn attacking_triggers_even_before_a_dungeon_is_complete() {
    let card = card_index("c16d5daf-4995-4342-815c-a6b29d594f26");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[card], &[], &[grizzly_bears()], &[]);
        let bear = lk::into_graveyard(&mut e, P0, grizzly_bears());
        let dwarf = lk::obj(&e, P0, card);
        assert!(lk::attackers_offered(&mut e).contains(&dwarf));
        e.apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(dwarf, Defender::Player(P1))],
            },
        )
        .unwrap();
        assert_eq!(!stack_is_empty(&e), revision >= 9);
        lk::through_combat(&mut e);
        assert_eq!(lk::zone_of(&e, bear), Zone::Graveyard);
    }
}
