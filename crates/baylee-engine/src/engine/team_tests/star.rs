//! Star's house objective on top of CR 102, 104, 508, 800 and 802.

use super::{
    Engine, GamePreset, Pending, PlayerAction, PlayerId, RegistryLookup, Side, table_preset, theirs,
};
use crate::effects::{ContinuousEffect, EffectFilter, EffectOrigin};
use crate::engine::{checkpoint::Checkpoint, loop_tests, testkit::keep_mulligans};
use crate::eval::{self, target_player_options};
use crate::resolve::{self, Flow, Resolution};
use crate::win::{EndReason, GameResult, Victor};
use baylee_cards_dsl::{Duration, Effect, Filter, Modifier, PlayerRel, TargetSpec};
use baylee_core::generated::index::{
    GRIZZLY_BEARS, INVISIBLE_STALKER, JACE_WIELDER_OF_MYSTERIES, KARN_THE_GREAT_CREATOR,
};
use baylee_core::ids::{CardIndex, Defender, EffectId, ObjectId, SeatSet};
use baylee_core::preset::{LoopPolicy, SpecialGameType};
use baylee_core::types::TypeSet;

type Game = Engine<RegistryLookup>;

fn circle(i: u8) -> [PlayerId; 5] {
    [0, 1, 2, 3, 4].map(|d| PlayerId::new((i + d) % 5))
}

fn preset(first: u8, board: &[CardIndex]) -> GamePreset {
    // Choose a seed that seats this player first. Star uses the normal draw.
    let seed = (0..100)
        .find(|&s| crate::rng::GameRng::new(s).below(5) == u64::from(first))
        .unwrap();
    let mut preset = table_preset(&[None; 5], &[board; 5], seed);
    preset.house_rules.starting_player = None;
    preset.house_rules.game_type = Some(SpecialGameType::Star);
    preset
}

fn game(first: u8, board: &[CardIndex]) -> Game {
    let mut engine = Engine::new(&preset(first, board), RegistryLookup).unwrap();
    keep_mulligans(&mut engine);
    assert_eq!(engine.state.turn.active, PlayerId::new(first));
    engine
}

pub(super) fn rule(game: &mut Game, controller: PlayerId, modifier: Modifier) {
    game.state.effects.register(ContinuousEffect {
        id: EffectId::new(0),
        source: None,
        controller,
        origin: EffectOrigin::Resolution,
        layer: modifier.layer(),
        timestamp: 2,
        duration: Duration::UntilEndOfTurn,
        filter: EffectFilter::Dsl(&Filter::Any),
        modifier,
    });
}

pub(super) fn resolution(controller: PlayerId, effects: Vec<Effect>) -> Resolution {
    Resolution {
        source: ObjectId::NO_SOURCE,
        on_stack: ObjectId::NO_SOURCE,
        controller,
        effects,
        pc: 0,
        targets: smallvec::SmallVec::new(),
        second_targets: smallvec::SmallVec::new(),
        x: None,
        chosen_player: None,
        target_players: SeatSet::new(),
        event_object: None,
        awaiting: None,
        targeted: false,
        mana_ability: false,
        countered_source: None,
        target_lki: None,
        subject: resolve::SubjectContext::default(),
        text: crate::text_changes::TextChangeMap::IDENTITY,
        event_mana: None,
        retarget_left: None,
        loot: None,
        draw_watch: None,
        this_way_from: None,
        coin_stake: None,
    }
}

pub(super) fn resolve_as(game: &mut Game, controller: PlayerId, effects: Vec<Effect>) {
    let mut resolution = resolution(controller, effects);
    assert!(matches!(
        resolve::run(&mut game.state, &mut resolution),
        Flow::Complete
    ));
}

#[test]
fn cr_102_3_and_115_opponents_other_players_and_teams_are_distinct() {
    let game = game(0, &[GRIZZLY_BEARS]);
    let state = game.state();
    for i in 0..5 {
        let [me, left, a, b, right] = circle(i);
        let enemies: SeatSet = [a, b].into_iter().collect();
        let others: SeatSet = [left, a, b, right].into_iter().collect();
        let players = |relation| {
            eval::players(relation, state, me)
                .unwrap()
                .into_iter()
                .collect::<SeatSet>()
        };
        assert_eq!(players(PlayerRel::EachOpponent), enemies);
        assert_eq!(players(PlayerRel::EachOtherPlayer), others);
        assert_eq!(
            target_player_options(state, &TargetSpec::AnyOpponent, me),
            enemies.iter().collect::<Vec<_>>()
        );
        assert_eq!(
            target_player_options(state, &TargetSpec::AnyPlayer, me).len(),
            5
        );
        for chair in circle(i) {
            assert_eq!(state.side_of(chair), Side::Solo(chair));
            assert_eq!(state.is_opponent(chair, me), enemies.contains(chair));
            let id = theirs(&game, chair, GRIZZLY_BEARS);
            assert_eq!(
                eval::matches(
                    &Filter::ControlledByYourTeam,
                    state,
                    state.object(id).unwrap(),
                    me,
                    id
                ),
                me == chair
            );
        }
    }
}

#[test]
fn cr_702_11_hexproof_stops_both_enemies_and_neither_neighbor() {
    let mut game = game(0, &[INVISIBLE_STALKER]);
    for chair in circle(0) {
        rule(
            &mut game,
            chair,
            Modifier::PlayerHexproof {
                who: PlayerRel::You,
            },
        );
    }
    for i in 0..5 {
        let [me, left, a, b, right] = circle(i);
        let targets = target_player_options(game.state(), &TargetSpec::AnyPlayer, me);
        assert_eq!(targets.len(), 3);
        let objects = eval::target_options(
            &TargetSpec::AnyTarget,
            game.state(),
            me,
            ObjectId::NO_SOURCE,
        );
        for chair in [left, me, right, a, b] {
            let legal = chair != a && chair != b;
            assert_eq!(targets.contains(&chair), legal);
            assert_eq!(
                objects.contains(&theirs(&game, chair, INVISIBLE_STALKER)),
                legal
            );
        }
    }
}

#[test]
fn cr_508_1_and_802_split_attacks_and_refuse_forged_defenders_in_every_rotation() {
    for i in 0..5 {
        let [me, left, a, b, right] = circle(i);
        let mut game = game(i, &[GRIZZLY_BEARS, GRIZZLY_BEARS, KARN_THE_GREAT_CREATOR]);
        let attackers = super::until_attack(&mut game, me);
        let Pending::ChooseAttackers { defenders, .. } = game.pending() else {
            unreachable!()
        };
        let walker = |chair| Defender::Planeswalker(theirs(&game, chair, KARN_THE_GREAT_CREATOR));
        assert_eq!(defenders.len(), 4);
        for enemy in [a, b] {
            assert!(
                defenders.contains(&Defender::Player(enemy)) && defenders.contains(&walker(enemy))
            );
        }
        let before = game.snapshot_hash();
        for target in [
            Defender::Player(left),
            Defender::Player(right),
            walker(left),
            walker(right),
        ] {
            let forged = PlayerAction::DeclareAttackers {
                attackers: vec![(attackers[0], target)],
            };
            assert!(game.apply(me, forged).is_err());
            assert_eq!(game.snapshot_hash(), before);
        }
        game.apply(
            me,
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (attackers[0], Defender::Player(a)),
                    (attackers[1], Defender::Player(b)),
                ],
            },
        )
        .unwrap();
        for (defender, attacker) in [(a, attackers[0]), (b, attackers[1])] {
            let Pending::ChooseBlockers {
                player, blockers, ..
            } = super::until_blocks(&mut game)
            else {
                unreachable!()
            };
            assert_eq!(player, defender);
            assert!(
                !blockers.is_empty() && blockers.iter().all(|block| block.attackers == [attacker])
            );
            game.apply(player, PlayerAction::DeclareBlockers { blockers: vec![] })
                .unwrap();
        }
    }
}

#[test]
fn cr_310_9_and_508_battles_follow_the_protector() {
    let mut game = game(0, &[GRIZZLY_BEARS]);
    for i in 0..5 {
        let [me, neighbor, enemy, _, _] = circle(i);
        let id = theirs(&game, me, GRIZZLY_BEARS);
        game.state.object_mut(id).unwrap().base_mut().types = TypeSet::BATTLE;
        let reference = game.state.source_identity(id).unwrap();
        for (protector, legal) in [(neighbor, false), (enemy, true)] {
            crate::battle::set_protector(&mut game.state, reference, protector);
            assert_eq!(
                crate::combat::defender_options(game.state(), me).contains(&Defender::Battle(id)),
                legal
            );
        }
    }
}

#[test]
fn cr_104_3a_and_800_4_concessions_never_move_the_opposite_seats() {
    for i in 0..5 {
        let [me, _, a, b, _] = circle(i);
        for before_keep in [true, false] {
            let mut game = Engine::new(&preset(i, &[]), RegistryLookup).unwrap();
            if !before_keep {
                keep_mulligans(&mut game);
            }
            game.apply(a, PlayerAction::Concede).unwrap();
            assert!(game.game_result().is_none());
            assert_eq!(
                crate::combat::defender_options(game.state(), me),
                [Defender::Player(b)]
            );
            game.apply(b, PlayerAction::Concede).unwrap();
            assert!(matches!(game.pending(), Pending::GameOver(result)
                if result.winner == Some(Victor::Player(me)) && result.reason == EndReason::Star));
            assert_eq!(
                game.state.players.iter().filter(|p| !p.has_lost()).count(),
                3
            );
            assert!(game.apply(me, PlayerAction::Concede).is_err());
        }
    }
}

#[test]
fn cr_704_3_and_104_2a_only_survivors_win_and_the_whole_batch_counts() {
    for i in 0..5 {
        let [me, neighbor, a, b, other] = circle(i);
        let mut game = game(i, &[]);
        game.state.players[usize::from(a.get())].life = 0;
        game.state.players[usize::from(b.get())].poison = 10;
        game.state.players[usize::from(other.get())].tried_empty_draw = true;
        let result = super::play_out(&mut game);
        let winners: SeatSet = [me, neighbor].into_iter().collect();
        assert_eq!(
            result,
            GameResult {
                winner: Some(Victor::Seats(winners)),
                reason: EndReason::Star
            }
        );
        for seat in circle(i) {
            assert_eq!(
                result.winner.unwrap().includes(seat, Some(1)),
                winners.contains(seat)
            );
        }
        assert_eq!(game.game_result(), Some(result));
    }
}

#[test]
fn cr_104_2a_a_seat_losing_with_its_last_opponent_cannot_win() {
    for i in 0..5 {
        let [me, neighbor, a, b, other] = circle(i);
        let mut game = game(i, &[]);
        for seat in [neighbor, a, b, other] {
            game.state.players[usize::from(seat.get())].life = 0;
        }
        assert_eq!(
            super::play_out(&mut game),
            GameResult {
                winner: Some(Victor::Player(me)),
                reason: EndReason::Star,
            }
        );
    }
}

#[test]
fn cr_104_4a_everyone_leaving_together_draws() {
    let mut game = game(0, &[]);
    for player in &mut game.state.players {
        player.life = 0;
    }
    assert_eq!(
        super::play_out(&mut game),
        GameResult {
            winner: None,
            reason: EndReason::Draw
        }
    );
}

#[test]
fn cr_104_4i_both_neighbors_also_have_to_agree_to_a_draw() {
    let mut game = game(0, &[]);
    let proposer = PlayerId::new(0);
    crate::engine::testkit::reach_main_phase(&mut game, proposer);
    game.apply(proposer, PlayerAction::OfferDraw).unwrap();
    let mut asked = SeatSet::new();
    while let Pending::YesNo { player, .. } = *game.pending() {
        assert!(!asked.contains(player) && player != proposer);
        asked.insert(player);
        game.apply(player, PlayerAction::YesNo(true)).unwrap();
    }
    assert_eq!(asked.len(), 4);
    assert!(
        matches!(game.pending(), Pending::GameOver(result) if result.reason == EndReason::Draw)
    );
}

#[test]
fn cr_104_4b_mandatory_loops_still_draw() {
    let mut preset = loop_tests::looping_preset(LoopPolicy::CompRulesDraw);
    preset.seats.resize(5, preset.seats[1].clone());
    preset.house_rules.game_type = Some(SpecialGameType::Star);
    let mut game = Engine::new(&preset, loop_tests::TestPool).unwrap();
    for chair in circle(0) {
        game.apply(chair, PlayerAction::MulliganKeep).unwrap();
    }
    loop_tests::play_passively(&mut game, loop_tests::ENOUGH_TO_CONFIRM);
    assert!(matches!(
        game.pending(),
        Pending::GameOver(GameResult {
            winner: None,
            reason: EndReason::Draw
        })
    ));
    assert!(game.state.players.iter().all(|p| !p.has_lost()));
}

#[test]
fn cr_104_2b_and_104_4c_an_explicit_card_result_stands() {
    for i in 0..5 {
        let mut game = game(i, &[]);
        let me = PlayerId::new(i);
        resolve_as(&mut game, me, vec![Effect::WinGame, Effect::DrawGame]);
        assert_eq!(
            game.game_result(),
            Some(GameResult {
                winner: Some(Victor::Player(me)),
                reason: EndReason::EffectWin
            })
        );
    }
    let mut game = game(0, &[]);
    resolve_as(
        &mut game,
        PlayerId::new(1),
        vec![Effect::DrawGame, Effect::WinGame],
    );
    assert_eq!(
        game.game_result(),
        Some(GameResult {
            winner: None,
            reason: EndReason::Draw
        })
    );
}

#[test]
fn cr_104_2a_and_614_replacements_precede_the_objective_and_concession_is_final() {
    let mut game = game(0, &[]);
    let [me, _, a, b, _] = circle(0);
    rule(&mut game, me, Modifier::PlayersCantWin(PlayerRel::You));
    resolve_as(&mut game, me, vec![Effect::WinGame]);
    assert!(game.game_result().is_none());
    rule(
        &mut game,
        a,
        Modifier::ReplaceNextGameLoss {
            draw: 0,
            set_life: 5,
        },
    );
    rule(&mut game, b, Modifier::NamedPlayersCantLose(PlayerRel::You));
    assert!(!crate::sba::lose_by_effect(&mut game.state, a));
    assert!(!crate::sba::lose_by_effect(&mut game.state, b));
    assert_eq!(game.state.players[2].life, 5);
    game.apply(b, PlayerAction::Concede).unwrap();
    assert!(game.game_result().is_none());
    resolve_as(&mut game, a, vec![Effect::LoseGame, Effect::DrawGame]);
    assert_eq!(
        game.game_result(),
        Some(GameResult {
            winner: Some(Victor::Player(me)),
            reason: EndReason::Star
        })
    );
}

#[test]
fn cr_614_a_win_in_place_of_an_empty_draw_belongs_to_the_drawer() {
    let mut preset = preset(0, &[]);
    let mut jace = preset.seats[0].deck[0];
    jace.card = JACE_WIELDER_OF_MYSTERIES;
    preset.seats[0].starting_battlefield.push(jace);
    preset.seats[0].deck.truncate(7);
    let mut game = Engine::new(&preset, RegistryLookup).unwrap();
    keep_mulligans(&mut game);
    let result = super::play_out(&mut game);
    assert_eq!(result.winner, Some(Victor::Player(PlayerId::new(0))));
    assert_eq!(result.reason, EndReason::EffectWin);
}

#[test]
fn the_variant_is_hashed_and_restored_without_using_a_random_number() {
    let mut preset = preset(3, &[]);
    let mut star = Engine::new(&preset, RegistryLookup).unwrap();
    preset.house_rules.game_type = None;
    let plain = Engine::new(&preset, RegistryLookup).unwrap();
    assert_eq!(star.state.turn.active, plain.state.turn.active);
    for player in circle(0) {
        for zone in [
            crate::zone::ZoneLocation::Library(player),
            crate::zone::ZoneLocation::Hand(player),
        ] {
            assert_eq!(star.state.zones.list(zone), plain.state.zones.list(zone));
        }
    }
    let hash = star.snapshot_hash();
    assert_ne!(hash, plain.snapshot_hash());
    assert_ne!(star.state.snapshot_hash(), plain.state.snapshot_hash());
    assert_ne!(star.state.loop_signature(), plain.state.loop_signature());
    let checkpoint = Checkpoint::capture(&star);
    star.apply(PlayerId::new(0), PlayerAction::Concede).unwrap();
    checkpoint.restore(&mut star);
    assert_eq!(star.snapshot_hash(), hash);
    assert!(!star.state.is_opponent(PlayerId::new(0), PlayerId::new(1)));
}
