//! Team turns with individual resources and a movable starting chair.
use super::testkit::{Duel, RegistryLookup, basic_forest, card_index, pass_until};
use super::*;
use baylee_core::preset::{ArchenemySettings, SpecialGameType};

const A: PlayerId = PlayerId::new(0);
const B: PlayerId = PlayerId::new(1);
const C: PlayerId = PlayerId::new(2);
const D: PlayerId = PlayerId::new(3);
type Game = Engine<RegistryLookup>;

fn table(boss: PlayerId) -> Duel {
    Duel::table(904, basic_forest(), 4).house_rules(HouseRules {
        game_type: Some(SpecialGameType::Archenemy(ArchenemySettings {
            boss: boss.get(),
            ..Default::default()
        })),
        starting_player: None,
        rules_revision: baylee_core::preset::RULES_REVISION,
        ..testkit::house_rules()
    })
}

fn keep_mulligans(game: &mut Game) {
    testkit::keep_mulligans(game);
    while let Pending::ChooseCards {
        player,
        prompt: crate::choice::ChoicePrompt::OpeningHandAction,
        ..
    } = *game.pending()
    {
        game.apply(player, PlayerAction::ChooseObjects { objects: vec![] })
            .unwrap();
    }
}

#[test]
fn any_ally_can_use_an_opening_action_and_a_leyline_does_not_add_a_stop() {
    use baylee_core::generated::index::{FOREST, LEYLINE_OF_THE_VOID};
    for card in [FOREST, LEYLINE_OF_THE_VOID] {
        let mut game = table(C)
            .hand(0, &[FOREST])
            .hand(1, &[FOREST])
            .hand(2, &[FOREST])
            .hand(3, &[card])
            .start();
        testkit::keep_mulligans(&mut game);
        assert_eq!(game.awaited().iter().collect::<Vec<_>>(), [C]);
        let pass = PlayerAction::ChooseObjects { objects: vec![] };
        game.apply(C, pass.clone()).unwrap();
        assert_eq!(game.awaited().iter().collect::<Vec<_>>(), [A, B, D]);
        let choice = game.state().zones.list(ZoneLocation::Hand(D))[0];
        let take = PlayerAction::ChooseObjects {
            objects: vec![choice],
        };
        if card == FOREST {
            assert!(game.apply(D, take).is_err());
            game.apply(D, pass.clone()).unwrap();
        } else {
            game.apply(D, take).unwrap();
            assert!(game.state().battlefield_seen().any(|id| id == choice));
        }
        assert_eq!(game.awaited().iter().collect::<Vec<_>>(), [A, B]);
        game.apply(B, pass.clone()).unwrap();
        game.apply(A, pass).unwrap();
        assert_eq!(game.state().turn.active, C);
    }
}

fn main_phase(game: &mut Game, turn: u32) {
    pass_until(game, |e| {
        e.state().turn.number == turn && e.state().turn.phase == Phase::FirstMain
    });
}

fn hands(game: &Game) -> [usize; 4] {
    [A, B, C, D].map(|p| game.state().zones.list(ZoneLocation::Hand(p)).len())
}

#[test]
fn starting_team_declares_before_allies_and_redraws_wait_for_both_sides() {
    let mut game = table(C).hand(2, &[basic_forest()]).start();
    assert_eq!(game.awaited().iter().collect::<Vec<_>>(), [C]);
    assert!(game.apply(A, PlayerAction::MulliganKeep).is_err());
    game.apply(C, PlayerAction::MulliganTake).unwrap();
    assert_eq!(hands(&game)[2], 1);
    assert_eq!(game.awaited().iter().collect::<Vec<_>>(), [A, B, D]);
    for seat in [D, B, A] {
        game.apply(seat, PlayerAction::MulliganKeep).unwrap();
    }
    assert_eq!(hands(&game)[2], 7);
    assert_eq!(game.pending().asked(), Some(C));
}

#[test]
fn boss_draws_first_and_three_allies_each_play_a_land() {
    let mut game = table(B).start();
    keep_mulligans(&mut game);
    main_phase(&mut game, 1);
    assert_eq!(hands(&game), [0, 1, 0, 0]);
    assert_eq!(
        game.state()
            .players
            .iter()
            .map(|p| p.life)
            .collect::<Vec<_>>(),
        [20, 40, 20, 20]
    );
    main_phase(&mut game, 2);
    assert_eq!(hands(&game), [1, 1, 1, 1]);
    assert_eq!(
        crate::eval::living_players_in_turn_order(game.state()),
        [A, C, D, B]
    );
    for seat in [A, C, D] {
        pass_until(&mut game, |e| e.pending().asked() == Some(seat));
        let card = game.state().zones.list(ZoneLocation::Hand(seat))[0];
        game.apply(seat, PlayerAction::PlayLand { card }).unwrap();
        assert_eq!(
            game.state().players[usize::from(seat.get())].lands_played_this_turn,
            1
        );
    }
    for seat in [D, A, C, B] {
        assert_eq!(game.pending().asked(), Some(seat));
        game.apply(seat, PlayerAction::PassPriority).unwrap();
    }
    assert_eq!(game.state().turn.phase, Phase::Combat);
}

#[test]
fn extra_turn_granted_to_an_ally_then_a_skip_by_another_ally() {
    let mut game = table(A).start();
    keep_mulligans(&mut game);
    game.state.extra_turns.push_front(D);
    main_phase(&mut game, 2);
    assert_eq!(game.state().turn.active, B);
    assert_eq!(hands(&game), [1, 1, 1, 1]);
    main_phase(&mut game, 3);
    assert_eq!(hands(&game), [1, 2, 2, 2]);
    game.state.players[2].turns_to_skip = 1;
    main_phase(&mut game, 4);
    main_phase(&mut game, 5);
    assert_eq!(game.state().turn.active, A);
    assert_eq!(hands(&game), [3, 2, 2, 2]);
}

#[test]
fn that_opponents_upkeep_checks_the_third_hand_independently() {
    let affliction = card_index("9e3f5d0b-103f-40e2-beb5-26b1fcb136f3");
    let mut game = table(A)
        .battlefield(0, &[affliction])
        .hand(1, &[basic_forest(); 2])
        .hand(2, &[basic_forest(); 2])
        .start();
    keep_mulligans(&mut game);
    main_phase(&mut game, 2);
    assert_eq!(game.state().per_turn.life_lost_amount, [0, 0, 0, 3]);
}

#[test]
fn each_players_upkeep_binds_three_step_subjects() {
    let tablet = card_index("16d1023b-2162-4010-8bf4-218dbe7c99a0");
    let mut game = table(A).battlefield(0, &[tablet]).start();
    keep_mulligans(&mut game);
    pass_until(&mut game, |e| {
        matches!(e.pending(), Pending::Arrange { .. })
    });
    let Pending::Arrange { player, cards, .. } = game.pending().clone() else {
        unreachable!()
    };
    assert_eq!(player, A);
    assert_eq!(cards.len(), 3);
    game.apply(A, PlayerAction::Arrange { piles: vec![cards] })
        .unwrap();
    main_phase(&mut game, 2);
    assert_eq!(game.state().per_turn.life_lost_amount, [0, 1, 1, 1]);
}

/// CR 805.4d. Both cards say "at the beginning of combat on each
/// player's turn", then refer to that particular player.
mod combat_begin;

#[test]
fn all_cleanup_choices_stay_private_until_the_last_selection() {
    let hand = [basic_forest(); 7];
    let mut game = table(C)
        .hand(0, &hand)
        .hand(1, &hand)
        .hand(3, &hand)
        .start();
    keep_mulligans(&mut game);
    pass_until(&mut game, |e| {
        matches!(e.pending(), Pending::DiscardChoice { .. })
    });
    for p in [A, B, D] {
        assert_eq!(hands(&game), [8, 8, 1, 8]);
        let objects = vec![game.state().zones.list(ZoneLocation::Hand(p))[0]];
        game.apply(p, PlayerAction::ChooseObjects { objects })
            .unwrap();
    }
    assert_eq!(hands(&game), [7, 7, 1, 7]);
}

#[test]
fn a_primary_departure_does_not_end_the_turn_or_pass_for_an_ally() {
    let mut game = table(C).start();
    keep_mulligans(&mut game);
    main_phase(&mut game, 2);
    game.apply(A, PlayerAction::PassPriority).unwrap();
    game.apply(A, PlayerAction::Concede).unwrap();
    assert_eq!(game.state().turn.active, B);
    for seat in [B, D, C] {
        assert_eq!(game.pending().asked(), Some(seat));
        game.apply(seat, PlayerAction::PassPriority).unwrap();
    }
    assert_eq!(game.state().turn.phase, Phase::Combat);
}

#[test]
fn maddening_imp_only_requires_the_chosen_ally_to_attack() {
    use baylee_core::generated::index::{GRIZZLY_BEARS, MADDENING_IMP};
    let mut game = table(A)
        .battlefield(0, &[MADDENING_IMP])
        .battlefield(1, &[GRIZZLY_BEARS])
        .battlefield(2, &[GRIZZLY_BEARS])
        .battlefield(3, &[GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut game);
    main_phase(&mut game, 2);
    pass_until(&mut game, |e| e.pending().asked() == Some(A));
    let source = testkit::on_battlefield(&game, A, MADDENING_IMP).unwrap();
    game.apply(
        A,
        PlayerAction::ActivateAbility {
            source,
            ability_index: 0,
        },
    )
    .unwrap();
    pass_until(&mut game, |e| {
        matches!(e.pending(), Pending::ChoosePlayer { .. })
    });
    game.apply(A, PlayerAction::ChoosePlayer(C)).unwrap();
    pass_until(&mut game, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let bear = testkit::on_battlefield(&game, C, GRIZZLY_BEARS).unwrap();
    assert!(matches!(game.pending(), Pending::ChooseAttackers {
        player: B, required, ..
    } if required == &[bear]));
}

#[test]
fn the_controller_chooses_one_active_player_for_sirens_call() {
    use baylee_core::generated::index::{GRIZZLY_BEARS, SIREN_S_CALL};
    let mut game = table(A)
        .hand(0, &[SIREN_S_CALL])
        .battlefield(1, &[GRIZZLY_BEARS])
        .battlefield(2, &[GRIZZLY_BEARS])
        .battlefield(3, &[GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut game);
    main_phase(&mut game, 2);
    game.state.players[0]
        .mana_pool
        .add(baylee_core::mana::ManaColor::Blue, 1);
    pass_until(&mut game, |e| e.pending().asked() == Some(A));
    let card = game.state().zones.list(ZoneLocation::Hand(A))[0];
    game.apply(A, PlayerAction::CastSpell { card }).unwrap();
    pass_until(&mut game, |e| {
        matches!(e.pending(), Pending::ChoosePlayer { .. })
    });
    assert!(matches!(game.pending(),Pending::ChoosePlayer{player:A,options} if options==&[B,C,D]));
    assert!(game.apply(A, PlayerAction::ChoosePlayer(A)).is_err());
    game.apply(A, PlayerAction::ChoosePlayer(D)).unwrap();
    let forced: Vec<_> = game
        .state()
        .effects
        .iter()
        .filter_map(|fx| {
            if let crate::effects::EffectFilter::DslControlledBy(_, seats) = fx.filter {
                Some(seats.iter().collect::<Vec<_>>())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(forced, [vec![D]]);
    for ally in [B, C, D] {
        let bear = testkit::on_battlefield(&game, ally, GRIZZLY_BEARS).unwrap();
        game.state
            .object_mut(bear)
            .unwrap()
            .status
            .insert(Status::TAPPED);
    }
    main_phase(&mut game, 3);
    for ally in [B, C, D] {
        assert_eq!(
            testkit::on_battlefield(&game, ally, GRIZZLY_BEARS).is_none(),
            ally == D
        );
    }
}

#[test]
fn all_three_allies_put_their_upkeep_triggers_in_one_order() {
    let tablet = card_index("16d1023b-2162-4010-8bf4-218dbe7c99a0");
    let mut game = table(C)
        .battlefield(0, &[tablet])
        .battlefield(1, &[tablet])
        .battlefield(3, &[tablet])
        .start();
    keep_mulligans(&mut game);
    for expected in [3, 9] {
        pass_until(&mut game, |e| {
            matches!(e.pending(), Pending::Arrange { .. })
        });
        let Pending::Arrange {
            player, mut cards, ..
        } = game.pending().clone()
        else {
            unreachable!()
        };
        assert_eq!(player, A);
        assert_eq!(cards.len(), expected);
        cards.reverse();
        game.apply(A, PlayerAction::Arrange { piles: vec![cards] })
            .unwrap();
    }
    main_phase(&mut game, 2);
    assert_eq!(game.state().per_turn.life_lost_amount, [3, 3, 0, 3]);
}

mod combat;

mod departures;

#[test]
fn the_team_takes_final_fortunes_extra_turn_but_only_its_caster_loses() {
    use baylee_core::generated::index::{FINAL_FORTUNE, MOUNTAIN};
    let mut game = table(A)
        .hand(3, &[FINAL_FORTUNE])
        .battlefield(3, &[MOUNTAIN, MOUNTAIN])
        .start();
    keep_mulligans(&mut game);
    main_phase(&mut game, 1);
    pass_until(&mut game, |e| e.pending().asked() == Some(D));
    testkit::tap_all_mana(&mut game, D);
    testkit::cast_with_floating(&mut game, D, FINAL_FORTUNE);
    pass_until(&mut game, testkit::stack_is_empty);
    assert_eq!(game.state.extra_turns, [D]);
    main_phase(&mut game, 2);
    assert_eq!(game.state.turn.active, B);
    assert_eq!(hands(&game), [1, 1, 1, 1]);
    main_phase(&mut game, 3);
    assert_eq!(game.state.turn.active, B);
    assert!(game.state.has_left(D));
    assert!(!game.state.has_left(B) && !game.state.has_left(C));
}

#[test]
fn the_vaults_controller_can_skip_the_whole_teams_turn() {
    use crate::choice::YesNoPrompt;
    use baylee_core::generated::index::TIME_VAULT;
    let mut game = table(C).battlefield(3, &[TIME_VAULT]).start();
    keep_mulligans(&mut game);
    main_phase(&mut game, 1);
    let id = testkit::on_battlefield(&game, D, TIME_VAULT).unwrap();
    game.state
        .object_mut(id)
        .unwrap()
        .status
        .insert(Status::TAPPED);
    pass_until(&mut game, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                player: D,
                prompt: YesNoPrompt::SkipTurn { .. },
                ..
            }
        )
    });
    game.apply(D, PlayerAction::YesNo(true)).unwrap();
    main_phase(&mut game, 2);
    assert_eq!(game.state.turn.active, C);
    assert_eq!(hands(&game), [0, 0, 2, 0]);
    assert!(
        !game
            .state
            .object(id)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    );
}

#[test]
fn mindslaver_control_of_one_ally_covers_the_team_for_one_turn() {
    let mut game = table(A).start();
    keep_mulligans(&mut game);
    main_phase(&mut game, 1);
    game.state
        .turn_controls
        .push(crate::state::PlayerTurnControl {
            controller: A,
            player: D,
            turn: 2,
            began: None,
            source: Some(baylee_core::generated::index::MINDSLAVER),
        });
    assert!(game.controlled_players(A).is_empty());
    main_phase(&mut game, 2);
    assert_eq!(
        game.controlled_players(A).iter().collect::<Vec<_>>(),
        [B, C, D]
    );
    assert_eq!(game.decision_actor(), Some(A));
    assert!(game.controlled_players(B).is_empty());
    main_phase(&mut game, 3);
    assert!(game.controlled_players(A).is_empty());
}
