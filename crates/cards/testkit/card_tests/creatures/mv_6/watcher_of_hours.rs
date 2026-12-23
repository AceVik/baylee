//! Watcher of Hours, played: six upkeeps, six looks at the library, and then it is there with haste.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::P0;

fn card() -> CardIndex {
    card_index("b2354092-7a4c-4e69-9c0a-0a2e146dc00c")
}

#[test]
fn each_of_the_six_counters_surveils_once() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let watcher = in_hand(&e, P0, card()).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    e.apply(P0, PlayerAction::Suspend { card: watcher })
        .unwrap();
    let time = baylee_cards_dsl::CounterKind::Time;
    assert_eq!(counters_on(&e, watcher, time), 6);
    let mut looks = 0;
    for _ in 0..400 {
        if kit::zone_of(&e, watcher) == Zone::Battlefield {
            break;
        }
        match e.pending().clone() {
            Pending::Priority { player, .. } => {
                e.apply(player, PlayerAction::Pass).unwrap();
            }
            Pending::YesNo { player, .. } => {
                e.apply(player, PlayerAction::YesNo(true)).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                e.apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                    .unwrap();
            }
            _ => {
                assert_eq!(e.state().turn.active, P0);
                assert_eq!(
                    e.state().turn.step,
                    Step::Upkeep,
                    "surveil at your upkeep only"
                );
                looks += 1;
                kit::resolve_with(&mut e, &[&[]]);
            }
        }
    }
    assert_eq!(looks, 6);
    assert_eq!(kit::zone_of(&e, watcher), Zone::Battlefield);
    assert!(keywords(&e, watcher).contains(baylee_cards_dsl::KeywordSet::HASTE));
}
