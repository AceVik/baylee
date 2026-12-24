//! Entry choices invalidate characteristics before the next offered action.

use super::*;
use baylee_cards_dsl::{EnterModifier, Filter, Modifier, PtCount, ReplacementRule, TargetSpec};

static COUNT: &[AbilityDef] = &[baylee_cards_dsl::static_ability!(
    Filter::This,
    Modifier::CharacteristicPT {
        count: PtCount::ChosenPlayerControls(&Filter::CREATURE),
        toughness_plus: 1,
    }
)];

#[test]
fn choosing_an_opponent_at_entry_refreshes_the_characteristic_count_immediately() {
    let mut engine = bench_now(
        7955,
        vec![
            card(
                7955,
                FaceDef {
                    enter_modifiers: &[EnterModifier::ChooseOpponent],
                    ..creature_face("Chosen count", "{0}", 0, 1)
                },
                KeywordSet::EMPTY,
                COUNT,
            ),
            card(
                7956,
                creature_face("Counted creature", "{0}", 1, 2),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [Seat::default().holding(&[7955]), Seat::with(&[7956, 7956])],
    );
    to_main(&mut engine, me());
    let subject = the(&engine, ZoneLocation::Hand(me()), 7955);
    engine
        .apply(me(), PlayerAction::CastSpell { card: subject })
        .unwrap();
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChoosePlayer { .. })
    });
    assert_eq!(engine.decision_context().source, Some(subject));
    assert_eq!(
        engine.decision_note_for(me()).unwrap().source,
        Some(subject)
    );
    assert_eq!(engine.state().object(subject).unwrap().zone, Zone::Stack);
    assert!(!engine.journal().entries().iter().any(|entry| matches!(
        entry.event,
        crate::event::GameEvent::ZoneChanged {
            object, from: Zone::Stack, to: Zone::Battlefield, ..
        } if object == subject
    )));
    engine
        .apply(me(), PlayerAction::ChoosePlayer(them()))
        .unwrap();
    settle(&mut engine, me());
    assert_eq!(
        engine
            .journal()
            .entries()
            .iter()
            .filter(|entry| matches!(
                entry.event,
                crate::event::GameEvent::ZoneChanged {
                    object, from: Zone::Stack, to: Zone::Battlefield, ..
                } if object == subject
            ))
            .count(),
        1
    );
    let characteristics = engine.state().object(subject).unwrap().characteristics();
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(2), Some(3))
    );
}

#[test]
fn ability_loss_prevents_the_printed_entry_player_choice() {
    static SILENCE: &[AbilityDef] = &[baylee_cards_dsl::static_ability!(
        Filter::CREATURE,
        Modifier::LoseAllAbilities
    )];
    let mut engine = bench_now(
        7961,
        vec![
            card(
                7955,
                FaceDef {
                    enter_modifiers: &[EnterModifier::ChooseOpponent],
                    ..creature_face("Chosen count", "{0}", 0, 1)
                },
                KeywordSet::EMPTY,
                COUNT,
            ),
            card(
                7961,
                face("Ability suppressor", "{0}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                SILENCE,
            ),
        ],
        [Seat::with(&[7961]).holding(&[7955]), Seat::default()],
    );
    to_main(&mut engine, me());
    let subject = the(&engine, ZoneLocation::Hand(me()), 7955);
    engine
        .apply(me(), PlayerAction::CastSpell { card: subject })
        .unwrap();
    settle(&mut engine, me());
    let object = engine.state().object(subject).unwrap();
    assert_eq!(object.zone, Zone::Battlefield);
    assert_eq!(object.chosen_opponent(), None);
}

#[test]
fn entry_replacement_sees_the_chosen_players_prospective_power() {
    static LARGE_CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::PowerAtLeast(2)]);
    static TAP_LARGE: &[AbilityDef] = &[AbilityDef::Replacement(ReplacementRule::EnterTapped(
        &LARGE_CREATURE,
    ))];
    for (count, tapped) in [(1, false), (2, true)] {
        let mut engine = bench_now(
            7957,
            vec![
                card(
                    7955,
                    FaceDef {
                        enter_modifiers: &[EnterModifier::ChooseOpponent],
                        ..creature_face("Chosen count", "{0}", 0, 1)
                    },
                    KeywordSet::EMPTY,
                    COUNT,
                ),
                card(
                    7956,
                    creature_face("Counted creature", "{0}", 1, 2),
                    KeywordSet::EMPTY,
                    &[],
                ),
                card(
                    7957,
                    face("Tap large arrivals", "{0}", TypeSet::ENCHANTMENT),
                    KeywordSet::EMPTY,
                    TAP_LARGE,
                ),
            ],
            [
                Seat::with(&[7957]).holding(&[7955]),
                Seat::with(&vec![7956; count]),
            ],
        );
        to_main(&mut engine, me());
        let subject = the(&engine, ZoneLocation::Hand(me()), 7955);
        engine
            .apply(me(), PlayerAction::CastSpell { card: subject })
            .unwrap();
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChoosePlayer { .. })
        });
        engine
            .apply(me(), PlayerAction::ChoosePlayer(them()))
            .unwrap();
        settle(&mut engine, me());
        let subject = engine.state().object(subject).unwrap();
        assert_eq!(
            subject.characteristics().power,
            Some(i16::try_from(count).unwrap())
        );
        assert_eq!(
            subject.status.contains(crate::object::Status::TAPPED),
            tapped
        );
    }
}

#[test]
fn simultaneous_player_choices_finish_before_either_permanent_enters() {
    let mut engine = bench_now(
        7958,
        vec![
            card(
                7955,
                FaceDef {
                    enter_modifiers: &[EnterModifier::ChooseOpponent],
                    ..creature_face("Chosen count", "{0}", 0, 1)
                },
                KeywordSet::EMPTY,
                COUNT,
            ),
            card(
                7956,
                creature_face("Counted creature", "{0}", 1, 2),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [
            Seat::default().holding(&[7955, 7955]),
            Seat::with(&[7956, 7956]),
        ],
    );
    to_main(&mut engine, me());
    let cards = engine.state().zones.list(ZoneLocation::Hand(me())).clone();
    assert_eq!(cards.len(), 2);
    let seq = engine.state.journal.last_seq();
    engine.state.entries.begin_event(seq, Some(me()));
    for &card in &cards {
        engine
            .state
            .move_object(
                card,
                ZoneLocation::Battlefield,
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
    }
    engine.apply(me(), PlayerAction::PassPriority).unwrap();
    if let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    {
        assert_eq!(player, me());
        assert!(options.contains(&cards[0]));
        engine
            .apply(
                player,
                PlayerAction::ChooseObjects {
                    objects: vec![cards[0]],
                },
            )
            .unwrap();
    }
    for _ in 0..2 {
        assert!(
            matches!(engine.pending(), Pending::ChoosePlayer { player, .. } if *player == me())
        );
        assert!(
            cards
                .iter()
                .all(|id| engine.state().object(*id).unwrap().zone == Zone::Hand)
        );
        assert!(cards.iter().all(|id| {
            engine
                .state()
                .object(*id)
                .unwrap()
                .chosen_opponent()
                .is_none()
        }));
        assert!(
            cards
                .iter()
                .all(|id| engine.state().object(*id).unwrap().characteristics().power == Some(0))
        );
        engine
            .apply(me(), PlayerAction::ChoosePlayer(them()))
            .unwrap();
    }
    assert!(
        cards
            .iter()
            .all(|id| engine.state().object(*id).unwrap().zone == Zone::Battlefield)
    );
}

#[test]
fn a_copy_asks_only_for_the_chosen_copiable_entry_text() {
    static COPY: &[AbilityDef] = &[AbilityDef::CopyOnEnter {
        target: TargetSpec::Object(&Filter::CREATURE),
        mods: &[],
    }];
    for (copies, from_spell) in [(false, true), (true, true), (false, false), (true, false)] {
        let mut engine = bench_now(
            7959,
            vec![
                card(
                    7955,
                    FaceDef {
                        enter_modifiers: &[EnterModifier::ChooseOpponent],
                        ..creature_face("Chosen count", "{0}", 0, 1)
                    },
                    KeywordSet::EMPTY,
                    COUNT,
                ),
                card(
                    7956,
                    creature_face("Counted creature", "{0}", 1, 2),
                    KeywordSet::EMPTY,
                    &[],
                ),
                card(
                    7959,
                    creature_face("Copy entrant", "{0}", 1, 1),
                    KeywordSet::EMPTY,
                    COPY,
                ),
            ],
            [
                Seat::with(&[7955]).holding(&[7959]),
                Seat::with(&[7956, 7956]),
            ],
        );
        // The counted permanent set up on the battlefield makes its own
        // entry choice as the game begins.
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChoosePlayer { .. })
        });
        engine
            .apply(me(), PlayerAction::ChoosePlayer(them()))
            .unwrap();
        to_main(&mut engine, me());
        let target = the(&engine, ZoneLocation::Battlefield, 7955);
        let copier = the(&engine, ZoneLocation::Hand(me()), 7959);
        if from_spell {
            engine
                .apply(me(), PlayerAction::CastSpell { card: copier })
                .unwrap();
        } else {
            engine
                .state
                .move_object(
                    copier,
                    ZoneLocation::Battlefield,
                    ZonePosition::Top,
                    Cause::Effect,
                )
                .unwrap();
            engine.apply(me(), PlayerAction::PassPriority).unwrap();
        }
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        let objects = if copies { vec![target] } else { vec![] };
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects,
                    players: vec![],
                },
            )
            .unwrap();
        if copies {
            assert!(
                matches!(engine.pending(), Pending::ChoosePlayer { player, .. } if *player == me())
            );
            assert_eq!(
                engine.state().object(copier).unwrap().zone,
                if from_spell { Zone::Stack } else { Zone::Hand }
            );
            engine
                .apply(me(), PlayerAction::ChoosePlayer(them()))
                .unwrap();
        }
        settle(&mut engine, me());
        let object = engine.state().object(copier).unwrap();
        assert_eq!(object.zone, Zone::Battlefield);
        assert_eq!(object.chosen_opponent(), copies.then_some(them()));
        assert_eq!(
            object.characteristics().power,
            Some(if copies { 2 } else { 1 })
        );
    }
}

/// `COMPAT(rules_revision 1)`: below it the player is chosen after the
/// permanent has entered, as every record from before the revision was
/// played, and the count still follows the choice at once.
#[test]
fn below_revision_1_the_entry_player_is_chosen_after_the_move() {
    let mut engine = bench_at(
        0,
        7955,
        vec![
            card(
                7955,
                FaceDef {
                    enter_modifiers: &[EnterModifier::ChooseOpponent],
                    ..creature_face("Chosen count", "{0}", 0, 1)
                },
                KeywordSet::EMPTY,
                COUNT,
            ),
            card(
                7956,
                creature_face("Counted creature", "{0}", 1, 2),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [Seat::default().holding(&[7955]), Seat::with(&[7956, 7956])],
    );
    assert_eq!(engine.state().rules_revision, 0);
    to_main(&mut engine, me());
    let subject = the(&engine, ZoneLocation::Hand(me()), 7955);
    engine
        .apply(me(), PlayerAction::CastSpell { card: subject })
        .unwrap();
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChoosePlayer { .. })
    });
    assert_eq!(
        engine.state().object(subject).unwrap().zone,
        Zone::Battlefield
    );
    engine
        .apply(me(), PlayerAction::ChoosePlayer(them()))
        .unwrap();
    settle(&mut engine, me());
    let characteristics = engine.state().object(subject).unwrap().characteristics();
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(2), Some(3))
    );
}
