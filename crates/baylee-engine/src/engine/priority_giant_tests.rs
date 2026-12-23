//! Shared priority at an interleaved table. Physical neighbors are opponents.
use super::testkit::{Duel, RegistryLookup, basic_forest, card_index, keep_mulligans, pass_until};
use super::*;
use crate::choice::ArrangePrompt;
use baylee_core::preset::HouseRules;

const A: PlayerId = PlayerId::new(0);
const B: PlayerId = PlayerId::new(1);
const C: PlayerId = PlayerId::new(2);
const D: PlayerId = PlayerId::new(3);

fn table(order_triggers: bool) -> Duel {
    Duel::table(8054, basic_forest(), 4)
        .team(0, 1)
        .team(1, 2)
        .team(2, 1)
        .team(3, 2)
        .house_rules(HouseRules {
            two_headed_giant: true,
            order_triggers,
            ..crate::engine::testkit::house_rules()
        })
}

fn pass(game: &mut Engine<RegistryLookup>, order: &[PlayerId]) {
    for &head in order {
        assert_eq!(game.pending().asked(), Some(head));
        game.apply(head, PlayerAction::PassPriority).unwrap();
    }
}

#[test]
fn acting_as_second_head_reopens_priority_for_the_whole_team() {
    let lotus = card_index("5089ec1a-f881-4d55-af14-5d996171203b");
    let mut game = table(false)
        .hand(2, &[lotus])
        .battlefield(3, &[basic_forest()])
        .start();
    keep_mulligans(&mut game);
    pass_until(&mut game, |e| e.state().turn.phase == Phase::FirstMain);
    assert_eq!(
        crate::eval::living_players_in_turn_order(game.state()),
        [A, C, B, D]
    );
    pass(&mut game, &[A]);
    let card = game.state().zones.list(ZoneLocation::Hand(C))[0];
    assert!(
        matches!(game.pending(), Pending::Priority { legal, .. } if legal.castable.contains(&card))
    );
    game.apply(C, PlayerAction::CastSpell { card }).unwrap();
    pass(&mut game, &[C, A, B]);
    let source = game
        .state()
        .battlefield_seen()
        .find(|&id| game.state().object(id).unwrap().controller == D)
        .unwrap();
    game.apply(D, PlayerAction::ActivateManaAbility { source })
        .unwrap();
    pass(&mut game, &[D, B, A]);
    assert!(!game.state().zones.stack_is_empty());
    pass(&mut game, &[C]);
    assert!(game.state().zones.stack_is_empty());
    assert_eq!(game.pending().asked(), Some(A));
    assert_eq!(game.state().turn.phase, Phase::FirstMain);
}

#[test]
fn captains_can_interleave_both_heads_upkeep_triggers_in_team_order() {
    let tablet = card_index("16d1023b-2162-4010-8bf4-218dbe7c99a0");
    let mut game = table(true)
        .battlefield(0, &[tablet])
        .battlefield(1, &[tablet])
        .battlefield(2, &[tablet])
        .battlefield(3, &[tablet])
        .start();
    keep_mulligans(&mut game);
    for (captain, partner) in [(A, C), (B, D)] {
        assert!(
            matches!(game.pending(), Pending::Arrange { player, prompt: ArrangePrompt::TriggerOrder, .. } if *player == captain)
        );
        let queue = game.queued_triggers();
        assert_eq!(queue.len(), 4);
        let mut pile = Vec::new();
        for player in [C, A] {
            for controller in [partner, captain] {
                let trigger = queue
                    .iter()
                    .find(|t| {
                        t.about_player == Some(player)
                            && game.state().object(t.loc.source).unwrap().controller == controller
                    })
                    .unwrap();
                pile.push(trigger.handle);
            }
        }
        game.apply(captain, PlayerAction::Arrange { piles: vec![pile] })
            .unwrap();
    }
    let controllers: Vec<_> = game
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .iter()
        .rev()
        .map(|&id| game.state().object(id).unwrap().controller)
        .collect();
    assert_eq!(controllers, [D, B, D, B, C, A, C, A]);
    pass_until(&mut game, |e| e.state().turn.phase == Phase::FirstMain);
    assert_eq!(game.state().players[0].life, 22);
    assert_eq!(game.state().players[2].life, 22);
    assert_eq!(game.state().players[1].life, 30);
}

#[test]
fn each_opponents_combat_trigger_targets_only_that_heads_creature() {
    let sentinel = card_index("572b1aeb-d2a0-433d-b167-86e683c2127d");
    let mut game = table(false)
        .battlefield(0, &[sentinel])
        .battlefield(1, &[sentinel])
        .battlefield(2, &[sentinel])
        .start();
    keep_mulligans(&mut game);
    pass_until(&mut game, |e| e.state().turn.step == Step::CombatBegin);
    let mut targets = Vec::new();
    for _ in 0..2 {
        let Pending::ChooseTargets {
            player: B, options, ..
        } = game.pending()
        else {
            panic!(
                "expected a target for the Sentinel, got {:?}",
                game.pending()
            );
        };
        let &[target] = options.as_slice() else {
            panic!("each ability must offer exactly one head's creature");
        };
        targets.push(target);
        game.apply(
            B,
            PlayerAction::ChooseTargets {
                objects: vec![target],
                players: vec![],
            },
        )
        .unwrap();
    }
    assert_ne!(targets[0], targets[1]);
    pass_until(&mut game, |e| e.state().zones.stack_is_empty());
    for target in targets {
        let creature = game.state().object(target).unwrap();
        assert!(matches!(creature.controller, A | C));
        assert!(creature.status.contains(Status::TAPPED));
    }
}

#[test]
fn only_the_second_head_satisfies_the_intervening_condition() {
    let affliction = card_index("9e3f5d0b-103f-40e2-beb5-26b1fcb136f3");
    let mut game = table(false)
        .battlefield(1, &[affliction])
        .hand(0, &[basic_forest(); 2])
        .start();
    keep_mulligans(&mut game);
    assert_eq!(game.state().zones.list(ZoneLocation::Stack).len(), 1);
    pass_until(&mut game, |e| e.state().turn.phase == Phase::FirstMain);
    assert_eq!(game.state().players[0].life, 27);
    assert_eq!(game.state().per_turn.life_lost_amount, [0, 0, 3, 0]);
}
