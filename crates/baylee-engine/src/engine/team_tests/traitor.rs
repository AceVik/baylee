//! The table's rules, including the distinction between the public sides
//! during play and the winning side at the end.
use super::star::{resolve_as, rule};
use super::{
    Engine, FormatId, GamePreset, Pending, PlayerAction, PlayerId, RegistryLookup, Victor, forest,
    play_out, table_preset, theirs, until_attack, until_blocks, until_priority,
};
use crate::choice::GrantedActionKind;
use crate::engine::testkit::keep_mulligans;
use crate::eval::{self, target_player_options};
use crate::event::Cause;
use crate::object::ObjectKind;
use crate::zone::ZoneLocation;
use baylee_cards_dsl::{Effect, Modifier, PlayerRel, TargetSpec};
use baylee_core::generated::index::{GRIZZLY_BEARS, KARN_THE_GREAT_CREATOR};
use baylee_core::ids::{Defender, GrantedActionId, ObjectId, SeatSet};
use baylee_core::preset::{Role, SpecialGameType, TraitorSettings};

type Game = Engine<RegistryLookup>;

fn preset(n: usize, seed: u64, settings: TraitorSettings) -> GamePreset {
    let board = [GRIZZLY_BEARS, forest(), KARN_THE_GREAT_CREATOR];
    let mut preset = table_preset(&vec![None; n], &vec![&board[..]; n], seed);
    preset.house_rules.starting_player = None;
    preset.house_rules.rules_revision = baylee_core::preset::RULES_REVISION;
    preset.house_rules.game_type = Some(SpecialGameType::Traitor(settings));
    preset
}

fn game(truce: u16) -> (Game, [PlayerId; 4]) {
    let mut game = Engine::new(
        &preset(
            4,
            17,
            TraitorSettings {
                truce_rounds: truce,
                ..TraitorSettings::default()
            },
        ),
        RegistryLookup,
    )
    .unwrap();
    keep_mulligans(&mut game);
    let mut seats = [0, 1, 2, 3].map(PlayerId::new);
    seats.sort_by_key(|&s| match game.state.own_role(s).unwrap() {
        Role::Baron => 0,
        Role::Traitor => 1,
        Role::Peasant => 2,
    });
    (game, seats)
}

fn life(game: &Game, seat: PlayerId) -> i32 {
    game.state.players[usize::from(seat.get())].life
}

fn options(game: &Game, seat: PlayerId) -> Vec<(GrantedActionId, ObjectId)> {
    game.compute_legal(seat)
        .granted_actions
        .into_iter()
        .filter_map(|offer| {
            if let Some((Some(choice), _)) = offer.effect.traitor_choice() {
                Some((offer.id, choice.object))
            } else {
                None
            }
        })
        .collect()
}

fn reveal(game: &mut Game, seat: PlayerId, object: ObjectId) {
    until_priority(game, seat);
    let id = options(game, seat)
        .into_iter()
        .find(|&(_, o)| o == object)
        .unwrap()
        .0;
    game.apply(seat, PlayerAction::TakeGrantedAction { id })
        .unwrap();
    assert_eq!(game.state.traitor_table().unwrap().revealed, Some(seat));
    assert!(options(game, seat).is_empty());
}

fn win(game: &Game, winners: &[PlayerId]) {
    let winner = game.game_result().unwrap().winner.unwrap();
    for player in &game.state.players {
        assert_eq!(
            winner.includes(player.id, player.team),
            winners.contains(&player.id)
        );
    }
}

#[test]
fn four_to_eight_seats_deal_one_baron_one_traitor_and_the_rest_peasants_at_random() {
    for n in 3..=9 {
        let mut barons = SeatSet::new();
        let mut traitors = SeatSet::new();
        for seed in 0..48 {
            let p = preset(n, seed, TraitorSettings::default());
            if !(4..=8).contains(&n) {
                assert!(p.validate().is_err());
                continue;
            }
            let engine = Engine::new(&p, RegistryLookup).unwrap();
            let seats = |role| {
                engine
                    .state
                    .players
                    .iter()
                    .filter(|s| engine.state.own_role(s.id) == Some(role))
                    .map(|s| s.id)
                    .collect::<Vec<_>>()
            };
            assert_eq!(seats(Role::Baron).len(), 1);
            assert_eq!(seats(Role::Traitor).len(), 1);
            assert_eq!(seats(Role::Peasant).len(), n - 2);
            barons.insert(seats(Role::Baron)[0]);
            traitors.insert(seats(Role::Traitor)[0]);
        }
        if (4..=8).contains(&n) {
            assert_eq!((barons.len(), traitors.len()), (n, n));
        }
    }
}

#[test]
fn the_deal_has_its_own_stream_and_does_not_move_the_table_or_mulligans() {
    let mut p = preset(5, 15, TraitorSettings::default());
    let a = Engine::new(&p, RegistryLookup).unwrap();
    let b = Engine::new(&p, RegistryLookup).unwrap();
    assert_eq!(a.snapshot_hash(), b.snapshot_hash());
    p.house_rules.game_type = None;
    let ordinary = Engine::new(&p, RegistryLookup).unwrap();
    assert_eq!(a.state.turn.active, ordinary.state.turn.active);
    assert_eq!(a.state.rng.calls(), ordinary.state.rng.calls());
    for seat in 0..5 {
        let player = PlayerId::new(seat);
        for zone in [ZoneLocation::Hand(player), ZoneLocation::Library(player)] {
            assert_eq!(a.state.zones.list(zone), ordinary.state.zones.list(zone));
        }
        assert_eq!(
            a.state.rng.for_seat(seat).next_u64(),
            ordinary.state.rng.for_seat(seat).next_u64()
        );
    }
}

#[test]
fn the_baron_is_public_and_only_the_traitor_knows_the_traitor_even_the_baron_does_not() {
    let (engine, [baron_seat, traitor, peasant, other]) = game(3);
    let table = engine.state.traitor_table().unwrap();
    assert_eq!(table.role(baron_seat), Some(Role::Baron));
    for s in [peasant, other, traitor] {
        assert_eq!(table.role(s), None);
    }
    for s in [baron_seat, peasant, other] {
        assert!(options(&engine, s).is_empty());
    }
    assert!(!options(&engine, traitor).is_empty());
    assert!(
        engine
            .fork_for(baron_seat, crate::engine::DeckKnowledge::Known, 4)
            .is_err()
    );
}

#[test]
fn format_life_is_doubled_for_the_baron_and_both_totals_are_settings() {
    for (format, common, crown, want) in [
        (FormatId::Commander, None, None, (40, 80)),
        (FormatId::Freeform, None, None, (20, 40)),
        (FormatId::Freeform, Some(12), Some(25), (12, 25)),
        (FormatId::Commander, Some(16), None, (16, 80)),
    ] {
        let mut setup = preset(
            5,
            42,
            TraitorSettings {
                starting_life: common,
                baron_life: crown,
                ..TraitorSettings::default()
            },
        );
        setup.format = format;
        let engine = Engine::new(&setup, RegistryLookup).unwrap();
        for s in &engine.state.players {
            assert_eq!(s.life, s.starting_life);
            assert_eq!(
                s.life,
                if engine.state.own_role(s.id) == Some(Role::Baron) {
                    want.1
                } else {
                    want.0
                }
            );
        }
    }
}

#[test]
fn the_truce_lasts_three_rounds_by_default_and_zero_means_none() {
    for rounds in [0, 1, TraitorSettings::default().truce_rounds] {
        let (mut engine, [baron_seat, _, peasant, _]) = game(rounds);
        for seat in &mut engine.state.players {
            seat.hand_modifier = 5;
        }
        let first = engine.state.turn.active;
        for i in 0..=rounds {
            assert_eq!(engine.state.traitor_table().unwrap().truce, rounds - i);
            assert_eq!(engine.state.truce(baron_seat, peasant), i < rounds);
            if i == rounds {
                break;
            }
            for _ in 0..500 {
                let pending = engine.pending().clone();
                let who = pending.asked().unwrap();
                let action = match pending {
                    Pending::Priority { .. } => PlayerAction::PassPriority,
                    Pending::ChooseAttackers { .. } => {
                        PlayerAction::DeclareAttackers { attackers: vec![] }
                    }
                    _ => panic!("{pending:?}"),
                };
                engine.apply(who, action).unwrap();
                if engine.state.turn.number == 1 + 4 * (u32::from(i) + 1) {
                    break;
                }
            }
            assert_eq!(engine.state.turn.active, first);
        }
    }
}

#[test]
fn until_the_reveal_peasants_and_traitor_are_one_team_against_the_baron() {
    let (engine, [baron_seat, traitor, peasant, other]) = game(0);
    for seat in [peasant, traitor, other] {
        assert_eq!(engine.state.side_of(seat), engine.state.side_of(traitor));
        assert_eq!(
            target_player_options(&engine.state, &TargetSpec::AnyOpponent, seat),
            [baron_seat]
        );
        assert!(!engine.state.is_opponent(peasant, seat));
    }
}

#[test]
fn truce_binds_both_sides_for_attacks_and_targets_but_untargeted_effects_still_work() {
    let (engine, [baron_seat, traitor, peasant, _]) = game(3);
    for (me, them) in [
        (baron_seat, traitor),
        (traitor, baron_seat),
        (peasant, baron_seat),
        (baron_seat, peasant),
    ] {
        assert!(crate::combat::defender_options(&engine.state, me).is_empty());
        assert!(!target_player_options(&engine.state, &TargetSpec::AnyPlayer, me).contains(&them));
        let bear = theirs(&engine, them, GRIZZLY_BEARS);
        assert!(eval::untargetable_by(&engine.state, bear, me));
        assert!(
            !eval::target_options(
                &TargetSpec::AnyTarget,
                &engine.state,
                me,
                ObjectId::NO_SOURCE
            )
            .contains(&bear)
        );
        assert!(
            eval::players(PlayerRel::EachOpponent, &engine.state, me)
                .unwrap()
                .contains(&them)
        );
    }
}

#[test]
fn the_truce_follows_the_current_controller_of_a_stolen_permanent() {
    let (mut engine, [baron_seat, _, peasant, other]) = game(3);
    let bear = theirs(&engine, peasant, GRIZZLY_BEARS);
    assert!(!eval::untargetable_by(&engine.state, bear, other));
    engine.state.object_mut(bear).unwrap().controller = baron_seat;
    assert!(eval::untargetable_by(&engine.state, bear, other));
    assert!(!eval::untargetable_by(&engine.state, bear, baron_seat));
}

#[test]
fn reveal_at_instant_speed_destroys_one_nonland_without_a_response_and_the_truce_changes_sides() {
    let (mut engine, [baron_seat, traitor, peasant, _]) = game(3);
    let land = theirs(&engine, peasant, forest());
    let bear = theirs(&engine, peasant, GRIZZLY_BEARS);
    assert!(options(&engine, traitor).iter().all(|&(_, o)| o != land));
    let id = options(&engine, traitor)[0].0;
    let before = engine.snapshot_hash();
    assert!(
        engine
            .apply(baron_seat, PlayerAction::TakeGrantedAction { id })
            .is_err()
    );
    assert_eq!(before, engine.snapshot_hash());
    reveal(&mut engine, traitor, bear);
    assert!(
        engine
            .state
            .zones
            .list(ZoneLocation::Graveyard(peasant))
            .contains(&bear)
    );
    assert!(engine.state.zones.stack_is_empty());
    assert!(engine.state.truce(traitor, peasant));
    assert!(!engine.state.truce(traitor, baron_seat));
    assert_eq!(
        engine.state.side_of(baron_seat),
        engine.state.side_of(traitor)
    );
}

#[test]
fn reveal_can_counter_one_spell_or_ability_even_below_another_item() {
    for kind in [ObjectKind::Spell, ObjectKind::AbilityOnStack] {
        let (mut engine, [_, traitor, peasant, _]) = game(0);
        let name = engine.state.names.intern("test");
        let target = engine
            .state
            .create_bare(peasant, kind, name, ZoneLocation::Stack);
        let top = engine
            .state
            .create_bare(peasant, ObjectKind::Spell, name, ZoneLocation::Stack);
        if matches!(engine.pending(),Pending::Priority {player,..} if *player==traitor) {
            engine.apply(traitor, PlayerAction::PassPriority).unwrap();
        }
        reveal(&mut engine, traitor, target);
        assert_eq!(engine.state.zones.list(ZoneLocation::Stack), &[top]);
    }
}

#[test]
fn a_revealed_traitor_discards_their_own_life_shares_the_barons_and_keeps_their_turn() {
    let (mut engine, [baron_seat, traitor, _, _]) = game(0);
    let active = engine.state.turn.active;
    engine.state.change_life(baron_seat, -7, Cause::Effect);
    assert!(engine.state.turn_up(traitor));
    assert_eq!(life(&engine, traitor), 33);
    assert_eq!(
        engine.state.per_turn.life_gained_amount[usize::from(traitor.get())],
        0
    );
    engine.state.change_life(traitor, -2, Cause::Effect);
    engine.state.change_life(baron_seat, 5, Cause::Effect);
    assert_eq!(
        (life(&engine, baron_seat), life(&engine, traitor)),
        (36, 36)
    );
    assert_eq!(engine.state.turn.active, active);
    assert!(!engine.state.turn_member(baron_seat, traitor));
    assert!(!engine.state.turn_member(traitor, baron_seat));
}

#[test]
fn each_may_block_for_the_other_after_reveal() {
    for reverse in [false, true] {
        let (mut engine, [baron_seat, traitor, _, _]) = game(0);
        let peasant = engine.state.turn.active;
        assert_eq!(engine.state.own_role(peasant), Some(Role::Peasant));
        let (attacked, helper) = if reverse {
            (traitor, baron_seat)
        } else {
            (baron_seat, traitor)
        };
        assert!(engine.state.turn_up(traitor));
        crate::engine::testkit::reach_main_phase(&mut engine, peasant);
        let attacker = until_attack(&mut engine, peasant)[0];
        let blocker = theirs(&engine, helper, GRIZZLY_BEARS);
        engine
            .apply(
                peasant,
                PlayerAction::DeclareAttackers {
                    attackers: vec![(attacker, Defender::Player(attacked))],
                },
            )
            .unwrap();
        for _ in 0..2 {
            let Pending::ChooseBlockers {
                player, blockers, ..
            } = until_blocks(&mut engine)
            else {
                unreachable!()
            };
            assert!(blockers.iter().any(|o| o.attackers.contains(&attacker)));
            let pairs = if player == helper {
                vec![(blocker, attacker)]
            } else {
                vec![]
            };
            engine
                .apply(player, PlayerAction::DeclareBlockers { blockers: pairs })
                .unwrap();
        }
        assert!(engine.state.combat.blocked_by(blocker).contains(&attacker));
    }
}

#[test]
fn a_phased_out_baron_protects_the_shared_total_but_a_phased_out_traitor_does_not_protect_the_baron()
 {
    for baron in [true, false] {
        let (mut engine, [baron_seat, traitor, _, _]) = game(0);
        engine.state.turn_up(traitor);
        rule(
            &mut engine,
            if baron { baron_seat } else { traitor },
            Modifier::LifeTotalCantChange {
                who: PlayerRel::You,
            },
        );
        engine.state.change_life(traitor, -5, Cause::Effect);
        engine.state.change_life(baron_seat, -3, Cause::Effect);
        let expected = if baron { 40 } else { 37 };
        assert_eq!(
            (life(&engine, traitor), life(&engine, baron_seat)),
            (expected, expected)
        );
        assert!(!engine.state.can_pay_life(traitor, 1));
    }
}

#[test]
fn a_forced_traitor_keeps_life_and_board_and_can_destroy_one_nonland_before_passing() {
    let (mut engine, [baron_seat, traitor, peasant, other]) = game(0);
    let bear = theirs(&engine, traitor, GRIZZLY_BEARS);
    engine.state.change_life(traitor, -3, Cause::Effect);
    engine.apply(baron_seat, PlayerAction::Concede).unwrap();
    assert_eq!(
        engine.state.traitor_table().unwrap().revealed,
        Some(traitor)
    );
    let target = theirs(&engine, peasant, GRIZZLY_BEARS);
    reveal(&mut engine, traitor, target);
    assert!(
        engine
            .state
            .zones
            .list(ZoneLocation::Graveyard(peasant))
            .contains(&target)
    );
    assert_eq!(life(&engine, traitor), 17);
    assert_eq!(theirs(&engine, traitor, GRIZZLY_BEARS), bear);
    assert!(engine.state.is_opponent(traitor, peasant));
    for seat in [peasant, other] {
        engine.apply(seat, PlayerAction::Concede).unwrap();
    }
    assert_eq!(
        engine.game_result().unwrap().winner,
        Some(Victor::Player(traitor))
    );
}

#[test]
fn a_forced_reveal_can_counter_a_spell_or_ability_once_at_the_first_priority() {
    for kind in [ObjectKind::Spell, ObjectKind::AbilityOnStack] {
        let (mut game, [baron, traitor, other, _]) = game(0);
        let name = game.state.names.intern("test");
        let target = game
            .state
            .create_bare(other, kind, name, ZoneLocation::Stack);
        game.apply(baron, PlayerAction::Concede).unwrap();
        reveal(&mut game, traitor, target);
        assert!(game.state.zones.stack_is_empty());
        assert!(!game.state.has_reveal_action(traitor));
    }
}

#[test]
fn holds_stop_for_a_forced_reveal_and_passing_that_priority_forfeits_the_action() {
    use crate::choice::PriorityHold;
    for hold in [
        PriorityHold::PassWhenNothingToDo,
        PriorityHold::UntilEndOfTurn { turn: 1 },
    ] {
        let (mut game, [baron, traitor, ..]) = game(0);
        game.apply(traitor, PlayerAction::SetPriorityHold(hold))
            .unwrap();
        game.apply(baron, PlayerAction::Concede).unwrap();
        until_priority(&mut game, traitor);
        assert!(matches!(game.pending(), Pending::Priority { legal, .. }
            if legal.granted_actions.iter().any(|g| matches!(g.effect, GrantedActionKind::ForcedTraitor { .. }))));
        let id = options(&game, traitor)[0].0;
        game.apply(traitor, PlayerAction::PassPriority).unwrap();
        assert!(!game.state.has_reveal_action(traitor));
        assert!(options(&game, traitor).is_empty());
        assert!(
            game.apply(traitor, PlayerAction::TakeGrantedAction { id })
                .is_err()
        );
    }
}

#[test]
fn a_forced_reveal_with_nobody_else_left_wins_at_once() {
    let (mut engine, [_, traitor, ..]) = game(0);
    for seat in &mut engine.state.players {
        if seat.id != traitor {
            seat.life = 0;
        }
    }
    assert_eq!(play_out(&mut engine).winner, Some(Victor::Player(traitor)));
    assert!(matches!(engine.pending(), Pending::GameOver(_)));
}

#[test]
fn the_traitor_out_before_the_reveal_wins_with_the_baron_when_all_loyal_peasants_are_out() {
    let (mut engine, [baron_seat, traitor, peasant, other]) = game(3);
    for s in [traitor, peasant, other] {
        engine.apply(s, PlayerAction::Concede).unwrap();
    }
    win(&engine, &[baron_seat, traitor]);
}

#[test]
fn all_loyal_peasants_out_ends_the_game_even_with_the_traitor_hidden() {
    let (mut engine, [baron_seat, traitor, peasant, other]) = game(0);
    for s in [peasant, other] {
        engine.apply(s, PlayerAction::Concede).unwrap();
    }
    win(&engine, &[baron_seat, traitor]);
}

#[test]
fn the_baron_out_after_reveal_ends_the_shared_life_and_the_peasants_win() {
    let (mut engine, [baron_seat, traitor, peasant, other]) = game(0);
    engine.state.turn_up(traitor);
    engine.apply(baron_seat, PlayerAction::Concede).unwrap();
    win(&engine, &[peasant, other]);
}

#[test]
fn simultaneous_deaths_settle_once_and_nobody_left_draws() {
    for draw in [false, true] {
        let (mut engine, [baron_seat, traitor, peasant, other]) = game(0);
        for seat in &mut engine.state.players {
            if draw || [baron_seat, traitor].contains(&seat.id) {
                seat.life = 0;
            }
        }
        let result = play_out(&mut engine);
        if draw {
            assert_eq!(result.winner, None);
        } else {
            win(&engine, &[peasant, other]);
        }
    }
}

#[test]
fn a_draw_shows_the_deal_without_changing_the_last_recorded_hash() {
    let (mut agreed, [_, traitor, ..]) = game(0);
    let proposer = agreed.pending().asked().unwrap();
    agreed.apply(proposer, PlayerAction::OfferDraw).unwrap();
    while let Pending::YesNo { player, .. } = *agreed.pending() {
        assert_eq!(agreed.state.final_traitor(), None);
        agreed.apply(player, PlayerAction::YesNo(true)).unwrap();
    }
    assert!(matches!(agreed.pending(), Pending::GameOver(_)));
    assert_eq!(agreed.state.final_traitor(), Some(traitor));
    let recorded = agreed.snapshot_hash();
    agreed.state.game_end = None;
    assert_eq!(agreed.snapshot_hash(), recorded);

    let (mut effect, [baron, traitor, ..]) = game(0);
    resolve_as(&mut effect, baron, vec![Effect::DrawGame]);
    let draw = effect.state.game_end.unwrap();
    effect.end_game(draw);
    assert_eq!(effect.state.final_traitor(), Some(traitor));
    let recorded = effect.snapshot_hash();
    effect.state.game_end = None;
    assert_ne!(effect.snapshot_hash(), recorded);
}

#[test]
fn a_mandatory_loop_also_shows_the_deal_without_changing_the_hash() {
    use crate::engine::loop_tests;
    use baylee_core::preset::LoopPolicy;
    let mut preset = loop_tests::looping_preset(LoopPolicy::CompRulesDraw);
    preset.seats.resize(5, preset.seats[1].clone());
    preset.house_rules.game_type = Some(SpecialGameType::Traitor(TraitorSettings::default()));
    let mut game = Engine::new(&preset, loop_tests::TestPool).unwrap();
    for seat in (0..5).map(PlayerId::new) {
        game.apply(seat, PlayerAction::MulliganKeep).unwrap();
    }
    loop_tests::play_passively(&mut game, loop_tests::ENOUGH_TO_CONFIRM);
    assert!(matches!(game.pending(), Pending::GameOver(end) if end.winner.is_none()));
    let traitor = game.state.final_traitor().unwrap();
    assert_eq!(game.state.own_role(traitor), Some(Role::Traitor));
    let recorded = game.snapshot_hash();
    game.state.game_end = None;
    assert_eq!(game.snapshot_hash(), recorded);
}

#[test]
fn an_ending_in_the_middle_of_an_instruction_stops_the_rest() {
    let (mut engine, [baron_seat, traitor, peasant, other]) = game(0);
    engine.state.turn_up(traitor);
    resolve_as(
        &mut engine,
        baron_seat,
        vec![Effect::LoseGame, Effect::DrawGame],
    );
    win(&engine, &[peasant, other]);
}
