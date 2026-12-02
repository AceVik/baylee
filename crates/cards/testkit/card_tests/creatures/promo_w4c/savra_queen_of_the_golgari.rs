//! Savra, Queen of the Golgari — {2}{B}{G} — Legendary Creature — Elf Shaman (2/2)
//! "Whenever you sacrifice a black creature, you may pay 2 life. If you do, each other
//!  player sacrifices a creature of their choice.
//!  Whenever you sacrifice a green creature, you may gain 2 life."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn savra_queen_of_the_golgari() -> CardIndex {
    card_index("641db975-cf94-44c6-a391-f540a952e0d8")
}

fn shambling_shell() -> CardIndex {
    card_index("9c50f6b1-8850-4b08-a994-3ccc17f25b83")
}

#[test]
fn savra_triggers_black_and_green_sacrifice_abilities_together_on_bg_creature() {
    let mut e = lk::game(
        36,
        &[savra_queen_of_the_golgari(), shambling_shell()],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let savra = lk::obj(&e, lk::P0, savra_queen_of_the_golgari());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    activate(&mut e, lk::P0, shambling_shell(), 1);
    lk::aim(&mut e, &[savra], &[]);
    loop {
        if stack_is_empty(&e) && matches!(e.pending(), Pending::Priority { .. }) {
            break;
        }
        match e.pending().clone() {
            Pending::Priority { player, .. } => {
                e.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::YesNo { player, .. } => {
                e.apply(player, PlayerAction::YesNo(true)).unwrap();
            }
            Pending::ChooseCards { player, .. } => {
                assert_eq!(player, lk::P1);
                e.apply(
                    lk::P1,
                    PlayerAction::ChooseObjects {
                        objects: vec![bears],
                    },
                )
                .unwrap();
            }
            other => panic!("unexpected pending: {other:?}"),
        }
    }

    assert_eq!(lk::life(&e, lk::P0), 20);
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
    assert_eq!(pt(&e, savra), (3, 3));
}
