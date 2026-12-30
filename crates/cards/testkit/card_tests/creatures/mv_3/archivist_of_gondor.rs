use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_monarch_at_the_beginning_of_the_step_gets_the_draw() {
    let card = card_index("a086f7a5-1319-4c5d-b23f-41bec2f81027");
    let throne = index::THRONE_OF_THE_HIGH_CITY;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[card, throne], &[throne], &[], &[]);
        lk::float(&mut e, P0, &[(ManaColor::Green, 4)]);
        lk::use_ability(&mut e, P0, throne, 1, &[], &[]);
        assert_eq!(e.state().monarch, Some(P0));
        let before = lk::cards_in_hand(&e, P0);
        lk::to_step(&mut e, P1, baylee_engine::turn::Step::End);
        lk::float(&mut e, P1, &[(ManaColor::Green, 4)]);
        lk::use_ability(&mut e, P1, throne, 1, &[], &[]);
        assert_eq!(e.state().monarch, Some(P1));
        assert_eq!(
            lk::cards_in_hand(&e, P0),
            before + 1 + usize::from(revision >= 9)
        );
    }
}
