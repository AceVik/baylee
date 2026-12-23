//! Two-Headed Giant totals and loss events (CR 810.8–10).

use super::{Engine, HouseRules, Pending, PlayerAction, PlayerId, RegistryLookup, Victor};
use crate::damage::{Assignment, DamageWork};
use crate::effects::{ContinuousEffect, EffectFilter, EffectOrigin};
use crate::engine::testkit::{Duel, keep_mulligans};
use crate::event::{Cause, DamageTarget, GameEvent, LossReason};
use crate::resolve::{self, Flow, Resolution};
use crate::sba;
use crate::state::{Commander, GameState};
use baylee_cards_dsl::{Amount, CounterKind, Duration, Effect, Filter, Modifier, PlayerRel};
use baylee_core::ids::{EffectId, ObjectId, SeatSet};

const A: PlayerId = PlayerId::new(0);
const B: PlayerId = PlayerId::new(1);
const ALLY: PlayerId = PlayerId::new(2);
const FOE: PlayerId = PlayerId::new(3);

fn opening() -> Engine<RegistryLookup> {
    Duel::table(63, super::forest(), 4)
        .team(0, 1)
        .team(1, 2)
        .team(2, 1)
        .team(3, 2)
        .battlefield(1, &[super::creature()])
        .house_rules(HouseRules {
            two_headed_giant: true,
            ..crate::engine::testkit::house_rules()
        })
        .start()
}

fn game() -> Engine<RegistryLookup> {
    let mut engine = opening();
    keep_mulligans(&mut engine);
    engine
}

fn effect(state: &mut GameState, modifier: Modifier) {
    state.effects.register(ContinuousEffect {
        id: EffectId::new(0),
        source: None,
        controller: ALLY,
        origin: EffectOrigin::Resolution,
        layer: modifier.layer(),
        timestamp: 2,
        duration: Duration::UntilEndOfTurn,
        filter: EffectFilter::Dsl(&Filter::Any),
        modifier,
    });
}

fn damage(state: &mut GameState, source: ObjectId, hits: &[(PlayerId, u32)]) {
    let assignments = hits
        .iter()
        .map(|&(player, amount)| Assignment {
            source,
            source_version: None,
            recipient: DamageTarget::Player(player),
            amount,
            is_combat: true,
        })
        .collect();
    let mut work = DamageWork::new(state, assignments);
    assert!(work.advance(state).is_none());
}

#[test]
fn payments_gains_and_damage_share_a_total_but_keep_their_recipients() {
    let mut engine = game();
    let source = super::theirs(&engine, B, super::creature());
    let state = &mut engine.state;
    assert!(
        state
            .players
            .iter()
            .all(|p| p.life == 30 && p.starting_life == 30)
    );
    state.change_life(ALLY, -8, Cause::Cost);
    assert!(state.can_pay_life(A, 22));
    assert!(!state.can_pay_life(A, 23));
    state.change_life(A, 2, Cause::Effect);
    damage(state, source, &[(A, 4), (ALLY, 3)]);
    for seat in [0, 2] {
        assert_eq!(state.players[seat].life, 17);
    }
    assert_eq!(state.players[1].life, 30);
    assert_eq!(state.per_turn.life_lost_amount[0], 4);
    assert_eq!(state.per_turn.life_lost_amount[2], 11);
    assert_eq!(state.per_turn.life_gained_amount[0], 2);
    assert_eq!(state.per_turn.life_gained_amount[2], 0);
    assert_eq!(state.per_turn.damage_dealt_to[0], 4);
    assert_eq!(state.per_turn.damage_dealt_to[2], 3);
    assert_eq!(
        state
            .journal
            .entries()
            .iter()
            .filter(|e| matches!(e.event, GameEvent::LifeChanged { .. }))
            .count(),
        4
    );
}

#[test]
fn one_floor_limits_the_combined_damage_result() {
    let mut engine = game();
    let source = super::theirs(&engine, B, super::creature());
    let state = &mut engine.state;
    effect(
        state,
        Modifier::DamageLifeLossFloor {
            players: PlayerRel::You,
            minimum: 1,
        },
    );
    damage(state, source, &[(A, 20), (ALLY, 20)]);
    assert_eq!(state.players[0].life, 1);
    assert_eq!(state.players[2].life, 1);
    assert_eq!(state.per_turn.damage_dealt_to[0], 20);
    assert_eq!(state.per_turn.damage_dealt_to[2], 20);
}

#[test]
fn commander_combat_damage_is_combined_across_heads() {
    let mut engine = game();
    let source = super::theirs(&engine, B, super::creature());
    let state = &mut engine.state;
    state.commanders[1].push(Commander {
        object: source,
        casts: 0,
        answered: 0,
    });
    damage(state, source, &[(ALLY, 12)]);
    sba::run(state, &RegistryLookup);
    assert!(!state.has_left(ALLY));
    damage(state, source, &[(A, 9)]);
    for seat in [0, 2] {
        assert_eq!(state.players[seat].commander_damage, [(source, 21)]);
        assert_eq!(state.players[seat].life, 9);
    }
    sba::run(state, &RegistryLookup);
    for seat in [0, 2] {
        assert_eq!(state.players[seat].loss, Some(LossReason::CommanderDamage));
    }
    assert_eq!(engine.game_result().unwrap().winner, Some(Victor::Team(2)));
}

#[test]
fn poison_is_counted_once_per_team_and_fifteen_eliminates_both_heads() {
    let mut engine = game();
    let state = &mut engine.state;
    state.change_player_counters(B, CounterKind::Poison, 10);
    state.change_player_counters(FOE, CounterKind::Poison, 4);
    state.change_player_counters(FOE, CounterKind::Energy, 2);
    assert_eq!(state.players[1].energy, 0);
    assert_eq!(state.players[3].energy, 2);
    assert_eq!(state.players[1].poison, 14);
    assert_eq!(state.players[3].poison, 14);
    assert_eq!(
        crate::eval::player_counter_total(state, &[FOE, B], CounterKind::Poison),
        14
    );
    sba::run(state, &RegistryLookup);
    assert!(!state.has_left(FOE));
    state.change_player_counters(B, CounterKind::Poison, 1);
    sba::run(state, &RegistryLookup);
    assert_eq!(state.players[1].loss, Some(LossReason::Poison));
    assert_eq!(state.players[3].loss, Some(LossReason::Poison));
    assert_eq!(
        state
            .journal
            .entries()
            .iter()
            .filter(|e| matches!(e.event, GameEvent::PlayerLost { .. }))
            .count(),
        2
    );
    assert_eq!(engine.game_result().unwrap().winner, Some(Victor::Team(1)));
}

#[test]
fn a_poison_prohibition_protects_the_team_but_an_extra_counter_is_personal() {
    let mut engine = game();
    let source = super::theirs(&engine, B, super::creature());
    let state = &mut engine.state;
    for op in [
        baylee_cards_dsl::CounterReplaceOp::Add(1),
        baylee_cards_dsl::CounterReplaceOp::Sub(u16::MAX),
    ] {
        state
            .replacement_rules
            .push(crate::state::ReplacementEntry {
                source,
                controller: B,
                rule: baylee_cards_dsl::ReplacementRule::ModifyPlayerCounterPlacement {
                    recipient: PlayerRel::You,
                    kind: Some(CounterKind::Poison),
                    placer: None,
                    op,
                },
            });
        state.put_player_counters_by(A, B, CounterKind::Poison, 1);
        state.put_player_counters_by(A, FOE, CounterKind::Poison, 1);
        assert_eq!(state.players[1].poison, 3);
        assert_eq!(state.players[3].poison, 3);
    }
}

#[test]
fn a_failed_draw_and_lethal_damage_at_the_same_check_draw_the_game() {
    let mut engine = game();
    let state = &mut engine.state;
    state.players[2].tried_empty_draw = true;
    state.change_life(B, -30, Cause::Effect);
    sba::run(state, &RegistryLookup);
    assert_eq!(state.players[0].loss, Some(LossReason::EmptyDraw));
    assert_eq!(state.players[2].loss, Some(LossReason::EmptyDraw));
    assert_eq!(state.players[1].loss, Some(LossReason::Life));
    assert_eq!(state.players[3].loss, Some(LossReason::Life));
    assert_eq!(engine.game_result().unwrap().winner, None);
}

#[test]
fn a_loss_replacement_saves_the_partner_but_its_controller_draws() {
    use crate::zone::ZoneLocation;
    let mut engine = game();
    let state = &mut engine.state;
    let hand = |state: &GameState, seat| state.zones.list(ZoneLocation::Hand(seat)).len();
    let before = (hand(state, A), hand(state, ALLY));
    effect(
        state,
        Modifier::ReplaceNextGameLoss {
            draw: 7,
            set_life: 1,
        },
    );
    state.players[0].tried_empty_draw = true;
    sba::run(state, &RegistryLookup);
    assert_eq!(
        (hand(state, A), hand(state, ALLY)),
        (before.0, before.1 + 7)
    );
    assert_eq!(state.players[0].life, 1);
    assert_eq!(state.players[2].life, 1);
    assert_eq!(state.per_turn.life_lost_amount[2], 29);
    assert_eq!(state.per_turn.life_lost_amount[0], 0);
    assert!(!state.players[0].tried_empty_draw);
    assert!(!state.has_left(ALLY));
    assert!(sba::lose_by_effect(state, A), "the replacement was spent");
}

#[test]
fn prohibitions_reach_the_other_head_but_do_not_stop_concessions() {
    let mut engine = game();
    let state = &mut engine.state;
    effect(
        state,
        Modifier::CantLoseLife {
            who: PlayerRel::You,
        },
    );
    effect(state, Modifier::PlayersCantGainLife(PlayerRel::You));
    effect(state, Modifier::NamedPlayersCantLose(PlayerRel::You));
    effect(state, Modifier::PlayersCantWin(PlayerRel::You));
    assert!(!state.can_pay_life(A, 1));
    assert!(state.can_pay_life(A, 0));
    state.change_life(A, 3, Cause::Effect);
    assert_eq!(state.players[0].life, 30);
    assert!(sba::player_cant_win(state, A));
    assert!(!sba::player_cant_win(state, B));
    assert!(!sba::lose_by_effect(state, A));
    engine.apply(A, PlayerAction::Concede).unwrap();
    assert_eq!(engine.state.players[2].loss, Some(LossReason::Conceded));
    assert!(
        matches!(engine.pending(), Pending::GameOver(result) if result.winner == Some(Victor::Team(2)))
    );
}

#[test]
fn concession_during_mulligans_and_loss_by_effect_both_end_the_team_game() {
    let mut engine = opening();
    engine.apply(FOE, PlayerAction::Concede).unwrap();
    assert_eq!(engine.state.players[1].loss, Some(LossReason::Conceded));
    assert!(
        matches!(engine.pending(), Pending::GameOver(result) if result.winner == Some(Victor::Team(1)))
    );

    let mut engine = game();
    assert!(sba::lose_by_effect(&mut engine.state, ALLY));
    assert_eq!(engine.state.players[0].loss, Some(LossReason::Effect));
    assert_eq!(engine.game_result().unwrap().winner, Some(Victor::Team(2)));
}

fn resolution(engine: &Engine<RegistryLookup>, instruction: Effect) -> Resolution {
    Resolution {
        source: super::theirs(engine, B, super::creature()),
        on_stack: ObjectId::NO_SOURCE,
        controller: B,
        effects: vec![instruction],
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

#[test]
fn proliferating_both_heads_adds_poison_once_but_energy_to_each() {
    let mut engine = game();
    let mut res = resolution(&engine, Effect::Proliferate);
    let state = &mut engine.state;
    state.change_player_counters(A, CounterKind::Poison, 2);
    for head in [A, ALLY] {
        state.change_player_counters(head, CounterKind::Energy, 1);
    }
    assert!(matches!(
        resolve::run(state, &mut res),
        Flow::Wait(Pending::YesNo { .. })
    ));
    assert!(matches!(
        resolve::resume_yes_no(state, &mut res, true),
        Flow::Wait(Pending::YesNo { .. })
    ));
    assert!(
        matches!(resolve::resume_yes_no(state, &mut res, true), Flow::Wait(Pending::ChoosePlayer { player: B, options }) if options == [A, ALLY])
    );
    assert!(matches!(
        resolve::resume_chosen_player(state, &mut res, ALLY),
        Flow::Complete
    ));
    for seat in [0, 2] {
        assert_eq!(state.players[seat].energy, 2);
        assert_eq!(state.players[seat].poison, 3);
    }
    assert!(state.journal.entries().iter().any(|entry| matches!(
        entry.event,
        GameEvent::PlayerCountersChanged {
            player: ALLY,
            kind: CounterKind::Poison,
            old: 2,
            new: 3
        }
    )));
}

#[test]
fn setting_all_life_totals_asks_each_team_before_the_changes() {
    let mut engine = game();
    let mut res = resolution(
        &engine,
        Effect::SetLifeTotal {
            who: PlayerRel::EachPlayer,
            amount: Amount::Fixed(7),
        },
    );
    let state = &mut engine.state;
    assert!(
        matches!(resolve::run(state, &mut res), Flow::Wait(Pending::ChoosePlayer { player: A, options }) if options == [A, ALLY])
    );
    assert!(
        matches!(resolve::resume_chosen_player(state, &mut res, ALLY), Flow::Wait(Pending::ChoosePlayer { player: B, options }) if options == [B, FOE])
    );
    assert!(state.players.iter().all(|p| p.life == 30));
    assert!(matches!(
        resolve::resume_chosen_player(state, &mut res, B),
        Flow::Complete
    ));
    assert!(state.players.iter().all(|p| p.life == 7));
    assert_eq!(state.per_turn.life_lost_amount[0], 0);
    assert_eq!(state.per_turn.life_lost_amount[2], 23);
    assert_eq!(state.per_turn.life_lost_amount[1], 23);
    assert_eq!(state.per_turn.life_lost_amount[3], 0);
}
