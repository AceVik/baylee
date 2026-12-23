//! Arachne: she looks, names a card type and makes it dearer.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const ARACHNE: CardIndex = index::ARACHNE_PSIONIC_WEAVER;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const BOLT: CardIndex = index::LIGHTNING_BOLT;

/// "As Arachne enters, look at an opponent's hand, then choose a card type other
/// than creature. Spells of the chosen type cost {1} more to cast": everybody's.
#[test]
fn the_chosen_type_costs_more() {
    let hand = [BOLT, BEARS];
    let mut e = kit::game_now(SEED, &[], &[], &[ARACHNE, BOLT, BEARS], &hand);
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut e, P0, ARACHNE);
    let (viewer, seen) = kit::card_choice(&mut e);
    assert_eq!((viewer, seen.len()), (P0, 2));
    kit::choose(&mut e, &[]);
    let Pending::ChooseCardType { player, options } = e.pending().clone() else {
        panic!("a card type was expected, got {:?}", e.pending());
    };
    assert_eq!(player, P0);
    assert!(!options.contains(&TypeSet::CREATURE) && options.contains(&TypeSet::INSTANT));
    let refused = PlayerAction::ChooseCardType(TypeSet::CREATURE);
    assert!(e.apply(P0, refused).is_err());
    e.apply(P0, PlayerAction::ChooseCardType(TypeSet::INSTANT))
        .unwrap();
    kit::settle(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    assert!(!kit::castable(&e, P0, BOLT));
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    assert!(kit::castable(&e, P0, BOLT) && kit::castable(&e, P0, BEARS));
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P1),
    );
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    assert!(!kit::castable(&e, P1, BOLT));
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    assert!(kit::castable(&e, P1, BOLT));
}

/// "Web-slinging {W}": a tapped creature goes back to its owner's hand.
#[test]
fn she_swings_in_for_a_tapped_creature() {
    for tapped in [false, true] {
        let mut e = kit::game_now(SEED, &[BEARS], &[], &[ARACHNE], &[]);
        let bears = kit::obj(&e, P0, BEARS);
        if tapped {
            let state = e.dev_state_mut(P0).unwrap();
            state
                .object_mut(bears)
                .unwrap()
                .status
                .insert(Status::TAPPED);
        }
        kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
        assert_eq!(kit::castable(&e, P0, ARACHNE), tapped);
        if tapped {
            cast_with_floating(&mut e, P0, ARACHNE);
            for _ in 0..4 {
                match e.pending().clone() {
                    Pending::ChooseCastMode { player, .. } => {
                        e.apply(player, PlayerAction::ChooseMode(0)).unwrap()
                    }
                    Pending::ChooseCards {
                        player, options, ..
                    } if options.contains(&bears) => {
                        e.apply(
                            player,
                            PlayerAction::ChooseObjects {
                                objects: vec![bears],
                            },
                        )
                        .unwrap();
                    }
                    _ => break,
                }
            }
            assert_eq!(kit::zone_of(&e, bears), Zone::Hand);
        }
    }
}
