//! "They may discard their hand. If they do, they draw seven cards and get a
//! contract counter. For as long as they have a contract counter, when they
//! lose the game, for each artifact and creature they controlled, create a
//! token that's a copy of it."

use super::*;
use baylee_cards_dsl::counters::CONTRACT;
use baylee_cards_dsl::prelude::triggered;
use baylee_cards_dsl::{Amount, Filter, PlayerRel, Trigger};
use baylee_core::ids::Defender;

const BROKER: u32 = 99_880;
const BEAR: u32 = 99_881;
const RELIC: u32 = 99_882;
const CHARM: u32 = 99_883;

static BROKERS: &[AbilityDef] = &[triggered!(
    Trigger::DealsCombatDamageToPlayerWithout {
        source: &Filter::This,
        counter: CONTRACT,
    },
    &[
        Effect::AsPlayer {
            who: PlayerRel::EventPlayer,
            effects: &[Effect::MayDo {
                effects: &[
                    Effect::DiscardHand {
                        who: PlayerRel::You,
                    },
                    Effect::DrawCards {
                        amount: Amount::Fixed(7),
                    },
                    Effect::PlayerCounters {
                        who: PlayerRel::You,
                        kind: CONTRACT,
                        amount: Amount::Fixed(1),
                    },
                ],
            }],
        },
        Effect::WhenPlayerLoses {
            who: PlayerRel::EventPlayer,
            while_counter: Some(CONTRACT),
            remember: &Filter::Or(&[Filter::CREATURE, Filter::ARTIFACT]),
            effects: &[Effect::CreateCopyOfEachRemembered],
        },
    ]
)];

/// Three seats. Mine has the broker; the next a Bear, a relic, a charm and
/// two cards in hand; the third a Bear of its own.
fn table() -> Bench {
    let plain = |index, name, types| card(index, face(name, "{0}", types), KeywordSet::EMPTY, &[]);
    bench_now(
        99_880,
        vec![
            card(
                BROKER,
                creature_face("Test broker", "{0}", 5, 3),
                KeywordSet::EMPTY,
                BROKERS,
            ),
            card(
                BEAR,
                creature_face("Bear", "{0}", 2, 2),
                KeywordSet::EMPTY,
                &[],
            ),
            plain(RELIC, "Relic", TypeSet::ARTIFACT),
            plain(CHARM, "Charm", TypeSet::ENCHANTMENT),
        ],
        [
            Seat::with(&[BROKER]),
            Seat::with(&[BEAR, RELIC, CHARM]).holding(&[CHARM, CHARM]),
            Seat::with(&[BEAR]),
        ],
    )
}

fn contracts(engine: &Bench, seat: PlayerId) -> u16 {
    engine.state().players[usize::from(seat.get())].counters_of(CONTRACT)
}

fn hand(engine: &Bench, seat: PlayerId) -> usize {
    engine.state().zones.list(ZoneLocation::Hand(seat)).len()
}

/// The broker attacks the second seat, which takes the offer or not. `false`
/// if none was made.
fn attack(engine: &mut Bench, takes: bool) -> bool {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    let broker = the(engine, ZoneLocation::Battlefield, BROKER);
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(broker, Defender::Player(them()))],
            },
        )
        .expect("the broker attacks");
    walk_until(engine, |e| {
        life(e, them()) < 20 && e.state().zones.stack_is_empty()
            || matches!(e.pending(), Pending::YesNo { .. })
    });
    assert_eq!(life(engine, them()), 15);
    let offered = matches!(engine.pending(), Pending::YesNo { player, .. } if *player == them());
    if offered {
        engine
            .apply(them(), PlayerAction::YesNo(takes))
            .expect("the damaged player decides");
        settle(engine, me());
    }
    offered
}

/// My tokens after the second seat has conceded, by what they copy.
fn copies_after_their_loss(engine: &mut Bench) -> [usize; 3] {
    engine
        .apply(them(), PlayerAction::Concede)
        .expect("anyone may concede");
    settle(engine, me());
    let state = engine.state();
    assert!(state.has_left(them()));
    assert!(state.delayed.is_empty(), "spent, or over");
    [TypeSet::CREATURE, TypeSet::ARTIFACT, TypeSet::ENCHANTMENT].map(|kind| {
        state
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .filter_map(|id| state.object(*id))
            .filter(|object| object.controller == me() && object.card.is_none())
            .filter(|object| object.characteristics().types.contains(kind))
            .count()
    })
}

#[test]
fn a_new_hand_costs_a_contract_and_a_lost_game_the_board() {
    let mut engine = table();
    assert!(attack(&mut engine, true));
    assert_eq!((hand(&engine, them()), contracts(&engine, them())), (7, 1));
    assert_eq!(contracts(&engine, me()), 0);
    assert_eq!(copies_after_their_loss(&mut engine), [1, 1, 0]);
}

/// What is phased out as they lose is treated as though it did not exist (CR
/// 702.26b), so they did not control it.
#[test]
fn a_phased_out_permanent_was_not_theirs_to_lose() {
    let mut engine = table();
    assert!(attack(&mut engine, true));
    let relic = the(&engine, ZoneLocation::Battlefield, RELIC);
    engine.state.phase_out(&[relic]);
    assert_eq!(copies_after_their_loss(&mut engine), [1, 0, 0]);
}

#[test]
fn who_keeps_their_hand_signs_nothing() {
    let mut engine = table();
    assert!(attack(&mut engine, false));
    assert_eq!((hand(&engine, them()), contracts(&engine, them())), (2, 0));
    assert_eq!(copies_after_their_loss(&mut engine), [0, 0, 0]);
}

#[test]
fn a_player_with_a_contract_is_offered_no_other() {
    let mut engine = table();
    engine.state.change_player_counters(them(), CONTRACT, 1);
    assert!(!attack(&mut engine, true));
    assert_eq!((hand(&engine, them()), contracts(&engine, them())), (2, 1));
}

/// "You may discard your hand" with none in it may be said yes to, and is
/// done.
#[test]
fn an_empty_hand_may_be_discarded_for_a_new_one() {
    let mut engine = table();
    let held = engine
        .state()
        .zones
        .list(ZoneLocation::Hand(them()))
        .clone();
    for card in held {
        engine
            .state
            .move_object(
                card,
                ZoneLocation::Graveyard(them()),
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Setup,
            )
            .expect("a card moves");
    }
    assert!(attack(&mut engine, true));
    assert_eq!((hand(&engine, them()), contracts(&engine, them())), (7, 1));
}

/// Dead by life total, with a creature of mine in their hands and a relic of
/// theirs in mine: what they controlled is copied, not what they owned.
#[test]
fn a_board_lost_with_the_last_life_is_what_they_controlled() {
    let mut engine = table();
    assert!(attack(&mut engine, true));
    to_main(&mut engine, them());
    let on = |engine: &Bench, index, seat| {
        *objects(engine, ZoneLocation::Battlefield, index)
            .iter()
            .find(|id| engine.state().object(**id).unwrap().controller == seat)
            .unwrap()
    };
    let broker = the(&engine, ZoneLocation::Battlefield, BROKER);
    let relic = the(&engine, ZoneLocation::Battlefield, RELIC);
    for (id, to) in [(broker, them()), (relic, me())] {
        engine.state.object_mut(id).unwrap().set_controller(to);
    }
    assert_eq!(on(&engine, BROKER, them()), broker);
    engine.state.players[1].life = 0;
    walk_until(&mut engine, |e| e.state().has_left(them()));
    settle(&mut engine, me());
    let state = engine.state();
    let mut copies: Vec<_> = state
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .filter_map(|id| state.object(*id))
        .filter(|object| object.controller == me() && object.card.is_none())
        .map(|object| object.characteristics().power)
        .collect();
    copies.sort_unstable();
    assert_eq!(copies, [Some(2), Some(5)], "the Bear and my broker");
}

/// The duration ends with the counter, and another counter does not begin it
/// again (CR 611.2b).
#[test]
fn a_contract_that_was_given_up_is_over() {
    let mut engine = table();
    assert!(attack(&mut engine, true));
    engine.state.change_player_counters(them(), CONTRACT, -1);
    walk_until(&mut engine, |e| e.state().delayed.is_empty());
    engine.state.change_player_counters(them(), CONTRACT, 1);
    assert_eq!(copies_after_their_loss(&mut engine), [0, 0, 0]);
}
