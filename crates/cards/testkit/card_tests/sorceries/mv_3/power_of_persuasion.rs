//! Power of Persuasion, played: the roll decides between hand, library and a borrowed creature.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5c615c99-77b7-4bea-9286-1e8d257153fb")
}

/// Casts it from one seed: the natural roll, the table and the creature.
fn persuade(seed: u64) -> (u32, Engine<RegistryLookup>, ObjectId) {
    let mut e = kit::game_now(seed, &[gray_ogre()], &[serra_angel()], &[card()], &[]);
    let angel = kit::obj(&e, P1, serra_angel());
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, P0, card());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target, got {:?}", e.pending())
    };
    assert_eq!(options, vec![angel], "a creature an opponent controls");
    kit::aim(&mut e, &[angel], &[]);
    kit::resolve_with(&mut e, &[]);
    let roll = e
        .journal()
        .entries()
        .iter()
        .find_map(|entry| match entry.event {
            baylee_engine::event::GameEvent::DiceRolled { result, .. } => Some(result),
            _ => None,
        })
        .expect("a d20 was rolled");
    (roll, e, angel)
}

#[test]
fn each_row_of_the_table_does_its_own_thing() {
    let (mut hand, mut library, mut stolen) = (false, false, false);
    for seed in 0..400 {
        if hand && library && stolen {
            break;
        }
        let (roll, mut e, angel) = persuade(seed);
        match roll {
            1..=9 => {
                assert_eq!(kit::zone_of(&e, angel), Zone::Hand);
                hand = true;
            }
            10..=19 => {
                assert_eq!(kit::zone_of(&e, angel), Zone::Library);
                library = true;
            }
            _ => {
                assert_eq!(e.state().object(angel).unwrap().controller, P0);
                kit::next_main(&mut e, P0);
                assert_eq!(
                    e.state().object(angel).unwrap().controller,
                    P0,
                    "your next turn"
                );
                pass_until(&mut e, |e| e.state().turn.active == P1);
                assert_eq!(e.state().object(angel).unwrap().controller, P1);
                stolen = true;
            }
        }
    }
    assert!(hand && library && stolen, "every row came up");
}
