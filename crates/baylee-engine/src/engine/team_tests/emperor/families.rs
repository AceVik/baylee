//! The same events, lists and effects as observed by near and far seats.
use super::super::{
    star::{resolve_as, rule},
    theirs,
};
use super::{game, p};
use crate::{
    eval,
    event::{Cause, GameEvent},
    trigger::influence::observes,
    turn::{Phase, Step},
    zone::{Zone, ZoneLocation},
};
use baylee_cards_dsl::{
    Amount, Condition, CounterKind, Effect, Filter, KeywordSet, Modifier, PlayerRel, StepKind,
    TargetSpec, Trigger,
};
use baylee_core::{generated::index::GRIZZLY_BEARS, ids::Defender};

#[test]
fn all_admitted_trigger_events_have_a_range_check() {
    let g = game(&[GRIZZLY_BEARS]);
    let state = &g.state;
    let scope = state.scope(p(0)).unwrap();
    let seen = |trigger, event| observes(state, p(0), scope, &trigger, &event, &[]);
    let near = theirs(&g, p(5), GRIZZLY_BEARS);
    for seat in [5, 3] {
        let player = p(seat);
        let object = theirs(&g, player, GRIZZLY_BEARS);
        let visible = seat == 5;
        let change = |from, to| GameEvent::ZoneChanged {
            object,
            from,
            to,
            cause: Cause::Effect,
            place: None,
        };
        for trigger in [
            Trigger::Dies(&Filter::Any),
            Trigger::LeavesBattlefield(&Filter::Any),
        ] {
            assert_eq!(
                seen(trigger, change(Zone::Battlefield, Zone::Graveyard)),
                visible
            );
        }
        assert_eq!(
            seen(
                Trigger::EntersBattlefield(&Filter::Any),
                change(Zone::Hand, Zone::Battlefield)
            ),
            visible
        );
        assert_eq!(
            seen(
                Trigger::SpellCast(&Filter::Any),
                GameEvent::SpellCast {
                    object,
                    player,
                    instant_number: 0,
                    number: 1
                }
            ),
            visible
        );
        assert_eq!(
            seen(
                Trigger::Draws(PlayerRel::EachPlayer),
                GameEvent::CardsDrawn {
                    player,
                    count: 1,
                    first_in_draw_step: false,
                    drawn_this_turn_after: 1
                }
            ),
            visible
        );
        assert_eq!(
            seen(
                Trigger::StepBegin {
                    step: StepKind::Upkeep,
                    whose: PlayerRel::EachPlayer
                },
                GameEvent::StepChanged {
                    active: player,
                    phase: Phase::Beginning,
                    step: Step::Upkeep
                }
            ),
            visible
        );
        assert_eq!(
            seen(
                Trigger::Attacks(&Filter::Any),
                GameEvent::BecameAttacker {
                    object,
                    defending: Defender::Player(p(4))
                }
            ),
            visible
        );
        let block = || GameEvent::BecameBlocker {
            object,
            attacker: near,
        };
        assert!(seen(Trigger::BecomesBlocked, block()));
        for trigger in [
            Trigger::Blocks(&Filter::Any),
            Trigger::BlocksCreature(&Filter::Any),
            Trigger::BecomesBlockedBy(&Filter::Any),
        ] {
            assert_eq!(seen(trigger, block()), visible);
        }
    }
}

#[test]
fn only_players_in_range_draw_or_gain_life() {
    let mut g = game(&[]);
    let hand = |g: &super::Game, i| g.state.zones.list(ZoneLocation::Hand(p(i))).len();
    let before = [0, 1, 2, 3, 4, 5].map(|i| hand(&g, i));
    let amount = Amount::Fixed(1);
    let who = PlayerRel::EachPlayer;
    resolve_as(
        &mut g,
        p(0),
        vec![
            Effect::DrawCards { amount },
            Effect::DrawCardsFor { amount, who },
            Effect::GainLife { amount },
            Effect::GainLifeFor { amount, who },
        ],
    );
    for (i, seat) in g.state.players.iter().enumerate() {
        let extra = u8::from(matches!(i, 0 | 1 | 5)) + u8::from(i == 0);
        assert_eq!(seat.life, 20 + i32::from(extra));
        assert_eq!(hand(&g, seat.id.get()), before[i] + usize::from(extra));
    }
}

#[test]
fn mass_exile_and_destruction_by_mana_value_stop_at_the_boundary() {
    for effect in [
        Effect::ExileAll {
            filter: &Filter::CREATURE,
            linked: false,
        },
        Effect::DestroyAllWithManaValue {
            filter: &Filter::CREATURE,
            value: Amount::Fixed(2),
        },
    ] {
        let mut g = game(&[GRIZZLY_BEARS]);
        let bears = [0, 1, 2, 3, 4, 5].map(|i| theirs(&g, p(i), GRIZZLY_BEARS));
        resolve_as(&mut g, p(0), vec![effect]);
        for (i, id) in bears.into_iter().enumerate() {
            assert_eq!(
                g.state.object(id).unwrap().zone == Zone::Battlefield,
                matches!(i, 2..=4)
            );
        }
    }
}

#[test]
fn local_conditions_stay_local() {
    let g = game(&[GRIZZLY_BEARS]);
    let source = theirs(&g, p(0), GRIZZLY_BEARS);
    for (cond, holds) in [
        (Condition::ControlCount(&Filter::CREATURE, 1), true),
        (Condition::ControlCountAtMost(&Filter::CREATURE, 1), true),
        (Condition::ControlCount(&Filter::CREATURE, 2), false),
        (Condition::LifeAtMost(20), true),
        (Condition::LifeBelowStarting, false),
        (Condition::YourTurn, false),
        (Condition::CountersOnSelf(CounterKind::P1P1, 1), false),
    ] {
        assert_eq!(
            eval::condition_holds(&g.state, p(0), source, cond),
            holds,
            "{cond:?}"
        );
    }
}

#[test]
fn player_modifiers_follow_the_controller_of_the_effect() {
    let mut g = game(&[GRIZZLY_BEARS]);
    let who = PlayerRel::EachPlayer;
    for modifier in [
        Modifier::PlayersCantWin(who),
        Modifier::NamedPlayersCantLose(who),
        Modifier::PlayerHexproof { who },
        Modifier::AddKeyword(KeywordSet::FLYING),
        Modifier::SetPT(4, 4),
        Modifier::CantAttack,
        Modifier::DoesNotUntap,
    ] {
        rule(&mut g, p(0), modifier);
    }
    g.state.refresh_characteristics();
    for seat in 0..6 {
        let near = matches!(seat, 0 | 1 | 5);
        let player = p(seat);
        assert_eq!(crate::sba::player_cant_win(&g.state, player), near);
        assert_eq!(crate::sba::player_cant_lose(&g.state, player), near);
        let id = theirs(&g, player, GRIZZLY_BEARS);
        let face = g.state.object(id).unwrap().characteristics();
        assert_eq!(face.power, Some(if near { 4 } else { 2 }));
        assert_eq!(face.keywords.contains(KeywordSet::FLYING), near);
        let object = g.state.object(id).unwrap();
        assert_eq!(
            crate::effects::keeps_tapped(
                &g.state,
                crate::effects::untap_holds(&g.state),
                object,
                player
            ),
            near
        );
        let cant_attack = g.state.effects.iter().any(|effect| {
            effect.modifier == Modifier::CantAttack
                && crate::effects::applies_to(&g.state, effect, object)
        });
        assert_eq!(cant_attack, near);
    }
    // Emperor 4 reaches both 0 and 2. Only 0 has hexproof.
    assert_eq!(
        eval::target_player_options(&g.state, &TargetSpec::AnyOpponent, p(4)),
        [p(2)]
    );
}

#[test]
fn moving_a_card_to_a_distant_graveyard_is_not_replaced() {
    let mut g = game(&[GRIZZLY_BEARS]);
    g.state
        .replacement_rules
        .push(crate::state::ReplacementEntry {
            source: theirs(&g, p(0), GRIZZLY_BEARS),
            controller: p(0),
            rule: baylee_cards_dsl::ReplacementRule::ExileOpponentsGraveyard { counter: None },
        });
    for seat in 0..6 {
        let player = p(seat);
        let id = theirs(&g, player, GRIZZLY_BEARS);
        let intended = ZoneLocation::Graveyard(player);
        let replacement = crate::replacement::graveyard_destination(&g.state, id, intended);
        assert_eq!(
            replacement.destination,
            if seat == 5 {
                ZoneLocation::Exile(player)
            } else {
                intended
            }
        );
    }
}

#[test]
fn the_entering_objects_controller_must_be_in_range() {
    use baylee_cards_dsl::ReplacementRule;
    for (replacement, tapped) in [
        (ReplacementRule::EnterTapped(&Filter::CREATURE), true),
        (ReplacementRule::EnterUntapped(&Filter::CREATURE), false),
    ] {
        for seat in [5, 3] {
            let mut g = game(&[GRIZZLY_BEARS]);
            let id = theirs(&g, p(seat), GRIZZLY_BEARS);
            let source = theirs(&g, p(0), GRIZZLY_BEARS);
            g.state
                .move_object(
                    id,
                    ZoneLocation::Hand(p(seat)),
                    crate::zone::ZonePosition::Top,
                    Cause::Effect,
                )
                .unwrap();
            g.state
                .replacement_rules
                .push(crate::state::ReplacementEntry {
                    source,
                    controller: p(0),
                    rule: replacement,
                });
            g.state
                .move_object(
                    id,
                    ZoneLocation::Battlefield,
                    crate::zone::ZonePosition::Top,
                    Cause::Effect,
                )
                .unwrap();
            assert!(crate::entry::advance(&mut g.state).is_none());
            let entrant = g.state.object(id).unwrap();
            assert_eq!(entrant.zone, Zone::Battlefield);
            assert_eq!(
                entrant.status.contains(crate::object::Status::TAPPED),
                tapped && seat == 5
            );
        }
    }
}

#[test]
fn lose_game_takes_the_emperors_team() {
    let mut g = game(&[]);
    resolve_as(&mut g, p(4), vec![Effect::LoseGame]);
    assert_eq!(
        g.game_result().unwrap().winner,
        Some(crate::win::Victor::Team(1))
    );
}
