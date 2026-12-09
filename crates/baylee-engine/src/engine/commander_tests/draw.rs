//! A draw that would put its drawer's commander into their hand (CR
//! 903.9b): from rules revision 1 the owner is asked before the card moves,
//! a card at a time, and a yes replaces that one draw. Ported from Codex's
//! `codex/paper-commander-draw` (#534, 04.12.2026), whose Miracle half
//! landed separately; these tests play revision 1 except where they say
//! otherwise.

use super::*;
use crate::choice::{ChoicePrompt, PaymentStep, YesNoPrompt};
use crate::event::{Cause, GameEvent};
use crate::zone::{Zone, ZoneLocation, ZonePosition};
use baylee_core::generated::index::{
    BANISHING_STROKE, CONCENTRATE, GOLGARI_THUG, ISAMARU_HOUND_OF_KONDA, LICH, MIND_STONE,
    PRISTINE_TALISMAN, RHOX_FAITHMENDER, SINDBAD, SPIRIT_OF_THE_LABYRINTH, TEMPORAL_MASTERY,
    TIME_EBB, UNION_OF_THE_THIRD_PATH,
};
use baylee_core::preset::RULES_REVISION;

const ME: PlayerId = PlayerId::new(0);
const THEM: PlayerId = PlayerId::new(1);

fn table(deck: Duel) -> Engine<RegistryLookup> {
    table_at(deck, RULES_REVISION)
}

pub(super) fn table_at(deck: Duel, revision: u16) -> Engine<RegistryLookup> {
    let mut engine = deck.commander(0, &[ISAMARU_HOUND_OF_KONDA]).start();
    engine.state.rules_revision = revision;
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, ME);
    engine
}

/// `COMPAT(rules_revision 1)`: below it the commander on top of its owner's
/// library is drawn into their hand unasked, as every record from before
/// the revision played it.
#[test]
fn below_revision_1_a_commander_is_drawn_unasked() {
    let mut engine = table_at(Duel::new(9039, forest()).hand(0, &[CONCENTRATE]), 0);
    let card = commander_of(&engine, ME);
    top(&mut engine, card);
    float(
        &mut engine,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut engine, ME, CONCENTRATE);
    pass_until(&mut engine, |e| at_rest(e, ME));
    assert_eq!(zone_of(&engine, card), Zone::Hand);
    assert!(engine.state.draws_to_offer.is_empty());
}

pub(super) fn top(engine: &mut Engine<RegistryLookup>, card: ObjectId) {
    engine
        .state
        .move_object(
            card,
            ZoneLocation::Library(ME),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
}

pub(super) fn float(engine: &mut Engine<RegistryLookup>, mana: &[(ManaColor, u32)]) {
    for &(color, amount) in mana {
        engine.state.players[0].mana_pool.add(color, amount);
    }
    engine.refresh_offer();
}

fn cast_at(engine: &mut Engine<RegistryLookup>, spell: CardIndex, target: ObjectId) {
    cast_with_floating(engine, ME, spell);
    engine
        .apply(
            ME,
            PlayerAction::ChooseTargets {
                objects: vec![target],
                players: vec![],
            },
        )
        .unwrap();
}

fn ask(engine: &Engine<RegistryLookup>, card: ObjectId) -> bool {
    matches!(engine.pending(), Pending::YesNo {
        player: ME,
        prompt: YesNoPrompt::CommanderReplace { card: found, to_library: false },
        ..
    } if *found == card)
}

fn asks_to_reveal_miracle(engine: &Engine<RegistryLookup>, card: ObjectId) -> bool {
    matches!(engine.pending(), Pending::YesNo {
        player: ME,
        prompt: YesNoPrompt::RevealForMiracle { card: found },
        ..
    } if *found == card)
}

fn asks_to_cast_miracle(engine: &Engine<RegistryLookup>, card: ObjectId) -> bool {
    matches!(engine.pending(), Pending::YesNo {
        player: ME,
        prompt: YesNoPrompt::Miracle { card: found },
        ..
    } if *found == card)
}

#[test]
fn commander_draw_in_the_draw_step_leaves_the_first_draw_unused() {
    let mut engine = table(Duel::new(5041, forest()).hand(0, &[TIME_EBB]));
    let card = commander_of(&engine, ME);
    float(
        &mut engine,
        &[
            (ManaColor::White, 1),
            (ManaColor::Blue, 1),
            (ManaColor::Colorless, 2),
        ],
    );
    engine.apply(ME, PlayerAction::CastSpell { card }).unwrap();
    pass_until(&mut engine, |e| {
        resolved_and_back_to(e, ME, ISAMARU_HOUND_OF_KONDA)
    });
    cast_at(&mut engine, TIME_EBB, card);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo {
            player: ME,
            prompt: YesNoPrompt::CommanderReplace { card: found, to_library: true },
            ..
        } if *found == card)
    });
    assert_eq!(zone_of(&engine, card), Zone::Battlefield);
    engine.apply(ME, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, |e| at_rest(e, ME));
    assert_eq!(zone_of(&engine, card), Zone::Library);

    let size = engine.state.zones.list(ZoneLocation::Hand(ME)).len();
    pass_until(&mut engine, |e| ask(e, card));
    assert_eq!(engine.state.turn.step, crate::turn::Step::Draw);
    assert_eq!(engine.state.turn.active, ME);
    assert_eq!(zone_of(&engine, card), Zone::Library);
    engine.apply(ME, PlayerAction::YesNo(true)).unwrap();
    assert_eq!(zone_of(&engine, card), Zone::Command);
    assert_eq!(engine.state.zones.list(ZoneLocation::Hand(ME)).len(), size);
    assert!(engine.state.next_draw_is_first_in_draw_step(ME));
    assert_eq!(engine.state.per_turn.draws[0], 0);
}

#[test]
fn commander_draw_stops_at_the_second_or_third_card_and_accepts_either_answer() {
    for drawn_before_commander in [1, 2] {
        for redirect in [false, true] {
            let mut engine = table(Duel::new(9039, forest()).hand(0, &[CONCENTRATE]));
            let card = commander_of(&engine, ME);
            let above = engine
                .state
                .zones
                .list(ZoneLocation::Library(ME))
                .iter()
                .rev()
                .take(drawn_before_commander)
                .copied()
                .collect::<Vec<_>>();
            top(&mut engine, card);
            for id in above.into_iter().rev() {
                top(&mut engine, id);
            }
            let zone_version = engine.state.object(card).unwrap().version;
            let initial = engine.state.per_turn.draws[0];
            float(
                &mut engine,
                &[(ManaColor::Blue, 2), (ManaColor::Colorless, 2)],
            );
            cast_with_floating(&mut engine, ME, CONCENTRATE);
            pass_until(&mut engine, |e| ask(e, card));
            assert_eq!(zone_of(&engine, card), Zone::Library);
            assert_eq!(
                engine.state.per_turn.draws[0],
                initial + u32::try_from(drawn_before_commander).unwrap()
            );
            assert!(engine.pending_for(THEM).is_none());
            assert!(engine.apply(THEM, PlayerAction::YesNo(redirect)).is_err());
            assert!(
                engine
                    .apply(
                        ME,
                        PlayerAction::ChooseObjects {
                            objects: vec![card]
                        }
                    )
                    .is_err()
            );
            assert!(ask(&engine, card));

            engine.apply(ME, PlayerAction::YesNo(redirect)).unwrap();
            assert!(stack_is_empty(&engine));
            assert_eq!(
                zone_of(&engine, card),
                if redirect { Zone::Command } else { Zone::Hand }
            );
            assert_ne!(engine.state.object(card).unwrap().version, zone_version);
            assert_eq!(
                engine.state.per_turn.draws[0],
                initial + 3 - u32::from(redirect)
            );
            assert_eq!(
                engine
                    .state
                    .per_turn
                    .drawn
                    .iter()
                    .any(|&(id, _)| id == card),
                !redirect
            );
            assert_eq!(
                engine
                    .state
                    .per_turn
                    .instruction_drawn
                    .iter()
                    .any(|&(id, _)| id == card),
                !redirect
            );
        }
    }
}

#[test]
fn commander_draw_replacement_leaves_the_first_draw_for_miracle_and_the_cap() {
    let mut engine = table(
        Duel::new(9038, forest())
            .battlefield(1, &[SPIRIT_OF_THE_LABYRINTH])
            .hand(0, &[CONCENTRATE, TEMPORAL_MASTERY]),
    );
    let card = commander_of(&engine, ME);
    let miracle = in_hand(&engine, ME, TEMPORAL_MASTERY);
    top(&mut engine, miracle);
    top(&mut engine, card);
    float(
        &mut engine,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut engine, ME, CONCENTRATE);
    pass_until(&mut engine, |e| ask(e, card));
    assert_eq!(engine.state.per_turn.draws[0], 0);
    engine.apply(ME, PlayerAction::YesNo(true)).unwrap();

    assert_eq!(zone_of(&engine, card), Zone::Command);
    assert_eq!(zone_of(&engine, miracle), Zone::Hand);
    assert_eq!(engine.state.per_turn.draws[0], 1);
    assert!(asks_to_reveal_miracle(&engine, miracle));
    engine.apply(ME, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, |e| asks_to_cast_miracle(e, miracle));
    engine.apply(ME, PlayerAction::YesNo(false)).unwrap();
    assert!(!engine.state.hand_card_revealed(miracle));
}

#[test]
fn commander_draw_declined_uses_first_draw_before_the_miracle_card() {
    let mut engine = table(Duel::new(70294, forest()).hand(0, &[CONCENTRATE, TEMPORAL_MASTERY]));
    let commander = commander_of(&engine, ME);
    let miracle = in_hand(&engine, ME, TEMPORAL_MASTERY);
    top(&mut engine, miracle);
    top(&mut engine, commander);
    float(
        &mut engine,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut engine, ME, CONCENTRATE);
    pass_until(&mut engine, |e| ask(e, commander));
    assert_eq!(zone_of(&engine, miracle), Zone::Library);
    engine.apply(ME, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, |e| at_rest(e, ME));
    assert_eq!(engine.state.per_turn.draws[0], 3);
    assert_eq!(zone_of(&engine, commander), Zone::Hand);
    assert_eq!(zone_of(&engine, miracle), Zone::Hand);
    assert!(!engine.state.hand_card_revealed(miracle));
}

#[test]
fn commander_draw_waits_for_the_first_cards_miracle_reveal_decision() {
    for (miracle_spell, reveal, expect_cast_offer) in [
        (TEMPORAL_MASTERY, false, false),
        (TEMPORAL_MASTERY, true, true),
        (BANISHING_STROKE, true, false),
    ] {
        let mut engine = table(Duel::new(70294, forest()).hand(0, &[CONCENTRATE, miracle_spell]));
        let commander = commander_of(&engine, ME);
        let miracle = in_hand(&engine, ME, miracle_spell);
        let concentrate = in_hand(&engine, ME, CONCENTRATE);
        top(&mut engine, commander);
        top(&mut engine, miracle);
        float(
            &mut engine,
            &[(ManaColor::Blue, 2), (ManaColor::Colorless, 2)],
        );
        cast_with_floating(&mut engine, ME, CONCENTRATE);
        pass_until(&mut engine, |e| {
            matches!(e.pending(), Pending::YesNo { .. })
        });
        assert!(asks_to_reveal_miracle(&engine, miracle));
        assert_eq!(zone_of(&engine, miracle), Zone::Hand);
        assert_eq!(zone_of(&engine, commander), Zone::Library);
        assert_eq!(zone_of(&engine, concentrate), Zone::Stack);
        assert!(!engine.state.hand_card_revealed(miracle));
        assert!(engine.pending_for(THEM).is_none());
        assert_eq!(engine.state.per_turn.draws[0], 1);

        engine.apply(ME, PlayerAction::YesNo(reveal)).unwrap();
        assert!(ask(&engine, commander));
        assert_eq!(engine.state.hand_card_revealed(miracle), reveal);
        assert_eq!(zone_of(&engine, concentrate), Zone::Stack);
        engine.apply(ME, PlayerAction::YesNo(true)).unwrap();
        assert_eq!(zone_of(&engine, commander), Zone::Command);
        assert_eq!(engine.state.per_turn.draws[0], 2);

        if expect_cast_offer {
            pass_until(&mut engine, |e| asks_to_cast_miracle(e, miracle));
            assert_eq!(zone_of(&engine, concentrate), Zone::Graveyard);
            assert!(engine.state.hand_card_revealed(miracle));
            engine.apply(ME, PlayerAction::YesNo(false)).unwrap();
        }
        pass_until(&mut engine, |e| at_rest(e, ME));
        assert_eq!(zone_of(&engine, miracle), Zone::Hand);
        assert!(!engine.state.hand_card_revealed(miracle));
    }
}

#[test]
fn commander_draw_checks_dredge_before_the_move_and_sindbad_needs_the_draw() {
    for dredge in [false, true] {
        let mut engine = table(
            Duel::new(1216, forest())
                .battlefield(0, &[SINDBAD])
                .hand(0, &[GOLGARI_THUG]),
        );
        let card = commander_of(&engine, ME);
        let thug = in_hand(&engine, ME, GOLGARI_THUG);
        let sindbad = on_battlefield(&engine, ME, SINDBAD).unwrap();
        engine
            .state
            .move_object(
                thug,
                ZoneLocation::Graveyard(ME),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
        top(&mut engine, card);
        engine.refresh_offer();
        let before = engine.state.journal.len();
        engine
            .apply(
                ME,
                PlayerAction::ActivateAbility {
                    source: sindbad,
                    ability_index: 0,
                },
            )
            .unwrap();
        pass_until(&mut engine, |e| {
            matches!(
                e.pending(),
                Pending::ChooseCards {
                    prompt: ChoicePrompt::Dredge,
                    ..
                }
            )
        });
        let objects = if dredge { vec![thug] } else { vec![] };
        engine
            .apply(ME, PlayerAction::ChooseObjects { objects })
            .unwrap();

        if dredge {
            pass_until(&mut engine, asking_about_a_commander);
            assert_eq!(zone_of(&engine, card), Zone::Graveyard);
            assert_eq!(zone_of(&engine, thug), Zone::Hand);
            assert_eq!(answer_commander_zone(&mut engine, true), ME);
        } else {
            assert!(ask(&engine, card));
            assert_eq!(zone_of(&engine, card), Zone::Library);
            engine.apply(ME, PlayerAction::YesNo(true)).unwrap();
            assert_eq!(zone_of(&engine, thug), Zone::Graveyard);
        }
        assert_eq!(zone_of(&engine, card), Zone::Command);
        assert_eq!(engine.state.per_turn.draws[0], 0);
        assert!(
            engine.state.journal.entries()[before..]
                .iter()
                .all(|entry| {
                    !matches!(
                        entry.event,
                        GameEvent::Revealed { .. } | GameEvent::CardsDrawn { .. }
                    )
                })
        );
    }
}

#[test]
fn commander_draw_replacement_leaves_the_following_life_gain_in_place() {
    let mut engine = table(Duel::new(611, forest()).hand(0, &[UNION_OF_THE_THIRD_PATH, forest()]));
    let card = commander_of(&engine, ME);
    top(&mut engine, card);
    let life = engine.state.players[0].life;
    float(
        &mut engine,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut engine, ME, UNION_OF_THE_THIRD_PATH);
    pass_until(&mut engine, |e| ask(e, card));
    assert_eq!(engine.state.players[0].life, life);

    engine.apply(ME, PlayerAction::YesNo(true)).unwrap();
    assert_eq!(engine.state.players[0].life, life + 1);
    assert_eq!(zone_of(&engine, card), Zone::Command);
    assert_eq!(engine.state.per_turn.draws[0], 0);
}

#[test]
fn commander_draw_replacement_can_finish_inside_a_cast_mana_window() {
    let mut engine = table(
        Duel::new(1218, forest())
            .battlefield(0, &[LICH, PRISTINE_TALISMAN])
            .hand(0, &[MIND_STONE]),
    );
    let card = commander_of(&engine, ME);
    let spell = in_hand(&engine, ME, MIND_STONE);
    let source = on_battlefield(&engine, ME, PRISTINE_TALISMAN).unwrap();
    top(&mut engine, card);
    float(&mut engine, &[(ManaColor::Colorless, 1)]);
    engine
        .apply(ME, PlayerAction::CastSpell { card: spell })
        .unwrap();
    assert!(engine.payment_window().is_some());
    assert!(
        engine
            .apply(
                ME,
                PlayerAction::PayWindow {
                    steps: vec![PaymentStep::ActivateAbility {
                        source,
                        ability_index: 0
                    }],
                }
            )
            .is_err()
    );
    assert_eq!(zone_of(&engine, card), Zone::Library);
    assert_eq!(engine.state.players[0].mana_pool.total(), 1);
    assert!(
        !engine
            .state
            .object(source)
            .unwrap()
            .status
            .contains(crate::object::Status::TAPPED)
    );
    engine
        .apply(
            ME,
            PlayerAction::ActivateAbility {
                source,
                ability_index: 0,
            },
        )
        .unwrap();
    assert!(ask(&engine, card));
    assert_eq!(zone_of(&engine, card), Zone::Library);
    assert!(stack_is_empty(&engine));

    engine.apply(ME, PlayerAction::YesNo(true)).unwrap();
    assert_eq!(zone_of(&engine, card), Zone::Command);
    assert_eq!(engine.state.per_turn.draws[0], 0);
    assert!(engine.payment_window().is_some());
    engine.apply(ME, PlayerAction::PassPriority).unwrap();
    assert_eq!(zone_of(&engine, spell), Zone::Stack);
    assert_eq!(engine.state.players[0].mana_pool.total(), 0);
}

#[test]
fn miracle_decision_precedes_commander_while_public_reveal_waits_for_payment() {
    for reveal in [false, true] {
        let mut engine = table(
            Duel::new(1218, forest())
                .battlefield(0, &[LICH, PRISTINE_TALISMAN, RHOX_FAITHMENDER])
                .hand(0, &[MIND_STONE, TEMPORAL_MASTERY]),
        );
        let commander = commander_of(&engine, ME);
        let spell = in_hand(&engine, ME, MIND_STONE);
        let miracle = in_hand(&engine, ME, TEMPORAL_MASTERY);
        let talisman = on_battlefield(&engine, ME, PRISTINE_TALISMAN).unwrap();
        let faithmender = on_battlefield(&engine, ME, RHOX_FAITHMENDER).unwrap();
        top(&mut engine, commander);
        top(&mut engine, miracle);
        let journal_before = engine.state.journal.len();
        let revealed_in_journal = |e: &Engine<RegistryLookup>| {
            e.state.journal.entries()[journal_before..]
                .iter()
                .any(|entry| {
                    matches!(&entry.event, GameEvent::Revealed { player, cards }
                if *player == ME && cards.contains(&miracle))
                })
        };
        float(&mut engine, &[(ManaColor::Colorless, 1)]);
        engine
            .apply(ME, PlayerAction::CastSpell { card: spell })
            .unwrap();
        engine
            .apply(
                ME,
                PlayerAction::ActivateAbility {
                    source: talisman,
                    ability_index: 0,
                },
            )
            .unwrap();
        assert!(matches!(
            engine.pending(),
            Pending::ChooseCards {
                player: ME,
                prompt: ChoicePrompt::LifeGainReplacement,
                ..
            }
        ));
        engine
            .apply(
                ME,
                PlayerAction::ChooseObjects {
                    objects: vec![faithmender],
                },
            )
            .unwrap();
        assert!(engine.payment_window().is_some());
        assert!(asks_to_reveal_miracle(&engine, miracle));
        assert!(engine.pending_for(THEM).is_none());
        assert!(!engine.state.hand_card_revealed(miracle));
        assert!(!revealed_in_journal(&engine));
        engine.apply(ME, PlayerAction::YesNo(reveal)).unwrap();
        assert!(ask(&engine, commander));
        assert!(engine.payment_window().is_some());
        assert!(!engine.state.hand_card_revealed(miracle));
        assert!(!revealed_in_journal(&engine));
        engine.apply(ME, PlayerAction::YesNo(true)).unwrap();
        assert_eq!(zone_of(&engine, commander), Zone::Command);
        assert!(engine.payment_window().is_some());
        assert!(!asks_to_reveal_miracle(&engine, miracle));

        engine.apply(ME, PlayerAction::PassPriority).unwrap();
        assert_eq!(zone_of(&engine, spell), Zone::Stack);
        assert_eq!(engine.state.hand_card_revealed(miracle), reveal);
        assert_eq!(revealed_in_journal(&engine), reveal);
        let stack = engine.state.zones.list(ZoneLocation::Stack);
        assert_eq!(stack.len(), 1 + usize::from(reveal));
        assert_eq!(stack.first(), Some(&spell));
    }
}
