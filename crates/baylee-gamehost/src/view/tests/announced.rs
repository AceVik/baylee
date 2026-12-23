use super::*;

#[test]
fn target_explanation_names_the_cast_and_is_only_sent_to_its_chooser() {
    let entry = |name: &str| DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::generated::ALL
            .iter()
            .find(|(_, c)| c.name() == name)
            .unwrap()
            .1
            .index,
        print: PrintRef::new(0),
    };
    let mut preset = mixed_print_preset();
    preset.seats[0].starting_hand = Some(vec![entry("Swords to Plowshares")]);
    preset.seats[0].starting_battlefield = vec![entry("Plains")];
    preset.seats[1].starting_battlefield = vec![entry("Ondu Cleric")];
    let mut engine = Engine::new(&preset, Registry).unwrap();
    let view = settle(&mut engine, None);
    let me = PlayerId::new(0);
    engine
        .apply(
            me,
            PlayerAction::ActivateManaAbility {
                source: view.battlefield[0].id,
            },
        )
        .unwrap();
    let spell = view.hand[0].id;
    engine
        .apply(me, PlayerAction::CastSpell { card: spell })
        .unwrap();
    let context = targeting_context(&engine, me).expect("target explanation");
    assert_eq!(context.source.id, spell);
    assert_eq!(context.source.name, "Swords to Plowshares");
    assert!(
        context.whole_spell,
        "all sentences of the spell explain the effect"
    );
    assert_eq!(
        context.batch_count, 0,
        "a cast is never an identical-trigger series"
    );
    assert!(!context.second);
    assert!(
        targeting_context(&engine, PlayerId::new(1)).is_none(),
        "no private casting choice crosses seats"
    );
}

#[test]
fn maximum_hand_size_status_is_public_and_expires_with_its_source() {
    use baylee_engine::{event::Cause, zone::ZonePosition};
    let mut preset = mixed_print_preset();
    preset.seats[0].starting_battlefield = vec![DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::decks::by_name("Reliquary Tower").unwrap(),
        print: PrintRef::new(0),
    }];
    let mut engine = Engine::new(&preset, Registry).unwrap();
    let initial = settle(&mut engine, None);
    let tower = initial.battlefield[0].id;
    let me = PlayerId::new(0);
    for seat in 0..2 {
        let view = seen_by(&engine, PlayerId::new(seat));
        assert!(view.seats[0].no_max_hand_size);
        assert!(!view.seats[1].no_max_hand_size);
    }
    engine
        .dev_state_mut(me)
        .unwrap()
        .move_object(
            tower,
            ZoneLocation::Graveyard(me),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    // A dev move bypasses the normal action boundary. Let the engine
    // synchronize continuous effects before publishing another view.
    engine
        .apply(me, baylee_engine::choice::PlayerAction::PassPriority)
        .unwrap();
    for seat in 0..2 {
        let view = seen_by(&engine, PlayerId::new(seat));
        assert!(view.seats.iter().all(|s| !s.no_max_hand_size));
    }
}

#[test]
fn courser_reveals_only_the_top_to_all_seats_and_hides_the_next_during_shock_choice() {
    use baylee_engine::{choice::PlayerAction, event::Cause, zone::ZonePosition};
    let entry = |name| DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::decks::by_name(name).unwrap(),
        print: PrintRef::new(0),
    };
    let mut preset = mixed_print_preset();
    preset.seats.push(preset.seats[1].clone());
    preset.seats[0].starting_battlefield = vec![entry("Courser of Kruphix")];
    preset.seats[0].starting_hand = Some(vec![entry("Breeding Pool")]);
    let mut engine = Engine::new(&preset, Registry).unwrap();
    let view = settle(&mut engine, None);
    let me = PlayerId::new(0);
    let shock = view
        .hand
        .iter()
        .find(|o| o.card.index == entry("Breeding Pool").card)
        .unwrap()
        .id;
    engine
        .dev_state_mut(me)
        .unwrap()
        .move_object(
            shock,
            ZoneLocation::Library(me),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    engine.refresh_offer();
    let hidden = engine
        .state()
        .zones
        .list(ZoneLocation::Library(me))
        .iter()
        .copied()
        .filter(|id| *id != shock)
        .collect::<Vec<_>>();
    for seat in 0..3 {
        let view = seen_by(&engine, PlayerId::new(seat));
        assert_eq!(view.library_tops.len(), 1);
        assert_eq!(view.library_tops[0].id, shock);
        assert!(view.cards().any(|c| c == entry("Breeding Pool").card));
        for id in &hidden {
            assert!(view.object(*id).is_none());
        }
    }
    engine
        .apply(me, PlayerAction::PlayLand { card: shock })
        .unwrap();
    for seat in 0..3 {
        let view = seen_by(&engine, PlayerId::new(seat));
        assert_eq!(view.library_tops.len(), 1);
        assert_eq!(
            view.library_tops[0].id, shock,
            "the pending entry has not moved the known top card yet"
        );
        for id in &hidden {
            assert!(
                view.object(*id).is_none(),
                "the next card remains hidden during the entry choice"
            );
        }
    }
    engine.apply(me, PlayerAction::YesNo(false)).unwrap();
    for seat in 0..3 {
        let view = seen_by(&engine, PlayerId::new(seat));
        assert_eq!(view.library_tops.len(), 1);
        assert_ne!(view.library_tops[0].id, shock);
    }
    let courser = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|id| {
            engine.state().object(*id).unwrap().card.unwrap().index
                == entry("Courser of Kruphix").card
        })
        .unwrap();
    engine
        .dev_state_mut(me)
        .unwrap()
        .move_object(
            courser,
            ZoneLocation::Graveyard(me),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    for seat in 0..3 {
        assert!(
            seen_by(&engine, PlayerId::new(seat))
                .library_tops
                .is_empty()
        );
    }
}

#[test]
fn suspended_cards_and_their_countdowns_are_public_to_every_seat() {
    let vision = baylee_cards::decks::by_name("Ancestral Vision").unwrap();
    let mut preset = mixed_print_preset();
    preset.seats.push(preset.seats[1].clone());
    preset.seats[0].starting_hand = Some(vec![DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: vision,
        print: PrintRef::new(0),
    }]);
    preset.seats[0].starting_battlefield = vec![DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: island(),
        print: PrintRef::new(0),
    }];
    let mut engine = Engine::new(&preset, Registry).unwrap();
    let view = settle(&mut engine, None);
    let me = PlayerId::new(0);
    let card = view
        .hand
        .iter()
        .find(|o| o.card.index == vision)
        .unwrap()
        .id;
    engine
        .apply(
            me,
            PlayerAction::ActivateManaAbility {
                source: view.battlefield[0].id,
            },
        )
        .unwrap();
    engine.apply(me, PlayerAction::Suspend { card }).unwrap();
    for seat in 0..3 {
        let view = seen_by(&engine, PlayerId::new(seat));
        let shown = view.exile[0].iter().find(|o| o.id == card).unwrap();
        assert!(shown.suspended);
        assert_eq!(shown.name, "Ancestral Vision");
        assert!(
            shown
                .counters
                .iter()
                .any(|c| c.kind == CounterKind::Time && c.count == 4)
        );
        assert!(view.battlefield.iter().all(|o| !o.suspended));
    }
}

/// A card that prints suspend and was exiled with time counters by something
/// else is suspended too (CR 702.62b); the views of a game before rules
/// revision 6 did not say so and stay what they were.
#[test]
fn a_card_exiled_with_time_counters_by_an_effect_is_suspended() {
    let vision = baylee_cards::decks::by_name("Ancestral Vision").unwrap();
    for (revision, suspended) in [(6, true), (5, false)] {
        let mut preset = mixed_print_preset();
        preset.house_rules.rules_revision = revision;
        preset.seats[0].starting_hand = Some(vec![DeckEntry {
            rule_print: None,
            choices: baylee_core::card_metadata::DeckChoices::default(),
            card: vision,
            print: PrintRef::new(0),
        }]);
        let mut engine = Engine::new(&preset, Registry).unwrap();
        let view = settle(&mut engine, None);
        let me = PlayerId::new(0);
        let card = view
            .hand
            .iter()
            .find(|o| o.card.index == vision)
            .unwrap()
            .id;
        let state = engine.dev_state_mut(me).expect("dev commands");
        state
            .move_object(
                card,
                baylee_engine::zone::ZoneLocation::Exile(me),
                baylee_engine::zone::ZonePosition::Top,
                baylee_engine::event::Cause::Effect,
            )
            .unwrap();
        let object = state.object_mut(card).unwrap();
        object.counters.add(baylee_cards_dsl::CounterKind::Time, 2);
        let view = seen_by(&engine, me);
        let shown = view.exile[0].iter().find(|o| o.id == card).unwrap();
        assert_eq!(shown.suspended, suspended, "revision {revision}");
    }
}

#[test]
fn reflections_chosen_type_reaches_every_seat_after_casting() {
    let reflections = baylee_cards::decks::by_name("Reflections of Littjara").unwrap();
    let mut preset = mixed_print_preset();
    preset.seats[0].starting_hand = Some(vec![DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: reflections,
        print: PrintRef::new(0),
    }]);
    preset.seats[0].starting_battlefield = vec![
        DeckEntry {
            rule_print: None,
            choices: baylee_core::card_metadata::DeckChoices::default(),
            card: island(),
            print: PrintRef::new(0)
        };
        5
    ];
    let mut engine = Engine::new(&preset, Registry).unwrap();
    let view = settle(&mut engine, None);
    let me = PlayerId::new(0);
    for object in &view.battlefield {
        engine
            .apply(me, PlayerAction::ActivateManaAbility { source: object.id })
            .unwrap();
    }
    let card = view
        .hand
        .iter()
        .find(|o| o.card.index == reflections)
        .unwrap()
        .id;
    engine.apply(me, PlayerAction::CastSpell { card }).unwrap();
    for _ in 0..5 {
        if let Pending::Priority { player, .. } = engine.pending() {
            engine.apply(*player, PlayerAction::PassPriority).unwrap();
        } else {
            break;
        }
    }
    assert!(matches!(engine.pending(), Pending::ChooseSubtype { .. }));
    let ally = baylee_core::generated::subtypes::creature::ALLY;
    engine.apply(me, PlayerAction::ChooseSubtype(ally)).unwrap();
    for seat in [me, PlayerId::new(1)] {
        let view = seen_by(&engine, seat);
        assert_eq!(view.object(card).unwrap().chosen_subtype, Some(ally));
        assert!(
            view.battlefield
                .iter()
                .filter(|o| o.id != card)
                .all(|o| o.chosen_subtype.is_none())
        );
    }
}

/// The card name chosen for a Pithing Needle is announced as it is chosen
/// (CR 201.4), so every seat is told it, on that permanent and no other.
#[test]
fn a_needle_s_chosen_name_reaches_every_seat() {
    let needle = baylee_cards::decks::by_name("Pithing Needle").unwrap();
    let named = baylee_cards::decks::by_name("Karn, the Great Creator").unwrap();
    let mut preset = mixed_print_preset();
    preset.seats[0].starting_hand = Some(vec![DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: needle,
        print: PrintRef::new(0),
    }]);
    preset.seats[0].starting_battlefield = vec![DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: island(),
        print: PrintRef::new(0),
    }];
    let mut engine = Engine::new(&preset, Registry).unwrap();
    let view = settle(&mut engine, None);
    let me = PlayerId::new(0);
    engine
        .apply(
            me,
            PlayerAction::ActivateManaAbility {
                source: view.battlefield[0].id,
            },
        )
        .unwrap();
    let card = view
        .hand
        .iter()
        .find(|o| o.card.index == needle)
        .unwrap()
        .id;
    engine.apply(me, PlayerAction::CastSpell { card }).unwrap();
    for _ in 0..5 {
        if let Pending::Priority { player, .. } = engine.pending() {
            engine.apply(*player, PlayerAction::PassPriority).unwrap();
        } else {
            break;
        }
    }
    assert!(matches!(engine.pending(), Pending::ChooseCardName { .. }));
    engine
        .apply(
            me,
            PlayerAction::ChooseCardName {
                card: named,
                face: 0,
            },
        )
        .unwrap();
    for seat in [me, PlayerId::new(1)] {
        let view = seen_by(&engine, seat);
        assert_eq!(
            view.object(card).unwrap().chosen_name,
            Some(baylee_view::NamedFace {
                card: named,
                face: 0
            }),
            "seat {seat:?} is told the name"
        );
        assert!(
            view.battlefield
                .iter()
                .filter(|o| o.id != card)
                .all(|o| o.chosen_name.is_none())
        );
    }
}

#[test]
fn black_vise_announces_its_chosen_opponent_to_every_seat() {
    let vise = baylee_cards::decks::by_name("Black Vise").unwrap();
    let mut preset = mixed_print_preset();
    preset.seats.push(preset.seats[1].clone());
    preset.seats[0].starting_hand = Some(vec![DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: vise,
        print: PrintRef::new(0),
    }]);
    preset.seats[0].starting_battlefield = vec![DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: island(),
        print: PrintRef::new(0),
    }];
    let mut engine = Engine::new(&preset, Registry).unwrap();
    let view = settle(&mut engine, None);
    let me = PlayerId::new(0);
    engine
        .apply(
            me,
            PlayerAction::ActivateManaAbility {
                source: view.battlefield[0].id,
            },
        )
        .unwrap();
    let card = view.hand.iter().find(|o| o.card.index == vise).unwrap().id;
    engine.apply(me, PlayerAction::CastSpell { card }).unwrap();
    for _ in 0..6 {
        if let Pending::Priority { player, .. } = engine.pending() {
            engine.apply(*player, PlayerAction::PassPriority).unwrap();
        } else {
            break;
        }
    }
    let chosen = PlayerId::new(2);
    engine
        .apply(me, PlayerAction::ChoosePlayer(chosen))
        .unwrap();
    for seat in [me, PlayerId::new(1), chosen] {
        let view = seen_by(&engine, seat);
        assert_eq!(view.object(card).unwrap().chosen_opponent, Some(chosen));
        assert!(
            view.battlefield
                .iter()
                .filter(|o| o.id != card)
                .all(|o| o.chosen_opponent.is_none())
        );
    }
}

/// A Room's doors are designations (CR 709.5c), as public as the
/// permanent: every seat is told which halves are unlocked, on that
/// permanent alone. Put onto the battlefield uncast, neither is
/// (CR 709.5d); its controller unlocks the left one, and both seats see
/// it open.
#[test]
fn a_rooms_doors_reach_every_seat() {
    let room = baylee_cards::decks::by_name("Walk-In Closet").unwrap();
    let entry = |card| DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card,
        print: PrintRef::new(0),
    };
    let mut preset = mixed_print_preset();
    preset.seats[0].starting_battlefield = vec![
        entry(room),
        entry(forest()),
        entry(forest()),
        entry(forest()),
    ];
    let mut engine = Engine::new(&preset, Registry).unwrap();
    let view = settle(&mut engine, None);
    let me = PlayerId::new(0);
    let id = view
        .battlefield
        .iter()
        .find(|o| o.card.is_some_and(|c| c.index == room))
        .unwrap()
        .id;
    for seat in [me, PlayerId::new(1)] {
        assert_eq!(
            seen_by(&engine, seat).object(id).unwrap().unlocked_doors,
            Some([false, false]),
            "uncast, seat {seat:?} is told both doors are locked"
        );
    }
    for land in view
        .battlefield
        .iter()
        .filter(|o| o.card.is_some_and(|c| c.index == forest()))
    {
        engine
            .apply(me, PlayerAction::ActivateManaAbility { source: land.id })
            .unwrap();
    }
    engine
        .apply(
            me,
            PlayerAction::ActivateAbility {
                source: id,
                ability_index: baylee_engine::choice::unlock_door(0),
            },
        )
        .unwrap();
    for seat in [me, PlayerId::new(1)] {
        let view = seen_by(&engine, seat);
        assert_eq!(
            view.object(id).unwrap().unlocked_doors,
            Some([true, false]),
            "seat {seat:?} is told the left door is open"
        );
        assert!(
            view.battlefield
                .iter()
                .filter(|o| o.id != id)
                .all(|o| o.unlocked_doors.is_none()),
            "and nothing else is a Room"
        );
    }
}

/// A preset with a Teferi, Time Raveler standing on seat 1's battlefield.
fn a_table_under_teferi() -> GamePreset {
    let mut preset = mixed_print_preset();
    preset.seats[1].starting_battlefield = vec![DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: teferi_time_raveler(),
        print: PrintRef::new(0),
    }];
    preset
}

/// The seat Teferi is holding to sorcery speed is told so, and told by
/// which card.
///
/// This is the one timing fact a client cannot work out for itself. Its
/// own rule is written to err in the direction that costs the player
/// nothing — offer a spell the engine then refuses, rather than hide one
/// it would have allowed — and for this effect it erred the expensive way
/// round: an instant was offered unconditionally, the tap ran, the lands
/// were spent, and only then was the spell refused.
///
/// The object and not a flag, because the answer a player is owed is
/// *which card*, and the bystander is the seat across the table: Teferi's
/// own controller casts at whatever speed they like (CR 613 — the static
/// says "each opponent"), so a view that named it for both seats would be
/// a lock nobody could ever be outside of.
#[test]
fn the_seat_teferi_locks_is_told_which_card_is_locking_it() {
    use baylee_engine::choice::{Pending, PlayerAction};

    let preset = a_table_under_teferi();
    let mut engine = Engine::new(&preset, Registry).expect("game starts");
    // Past the mulligans, because a static is registered by a pass of the
    // machine and not by dealing the cards: the effect table is empty
    // until the game has actually started.
    for _ in 0..2 {
        let Pending::Mulligan { player, .. } = engine.pending().clone() else {
            panic!("expected a mulligan")
        };
        engine.apply(player, PlayerAction::MulliganKeep).unwrap();
    }
    let locked = player_view(
        engine.state(),
        PlayerId::new(0),
        0,
        None,
        &SeatContext::default(),
        &[],
    );
    let theirs = player_view(
        engine.state(),
        PlayerId::new(1),
        0,
        None,
        &SeatContext::default(),
        &[],
    );

    let teferi = theirs
        .battlefield
        .iter()
        .find(|o| o.controller == PlayerId::new(1))
        .expect("their walker is on the table");

    assert_eq!(
        locked.sorcery_lock,
        Some(teferi.id),
        "the seat it holds is told which permanent holds it"
    );
    assert_eq!(
        theirs.sorcery_lock, None,
        "and its own controller is not held by it"
    );
    assert!(
        !locked.sorceries_have_flash && !theirs.sorceries_have_flash,
        "the static is the lock, not the +1: nobody's sorceries have flash"
    );
}

/// A reflexive or synthetic trigger (`AbilityRef::SYNTHETIC`) asking for its
/// target as it goes on the stack (CR 603.12, CR 603.3d) exposes its source
/// card, effect slice, and exact Oracle sentence to the choosing seat.
#[test]
fn reflexive_synthetic_trigger_target_exposes_source_and_sentence_in_targeting_context() {
    let entry = |name: &str| DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::decks::by_name(name).unwrap(),
        print: PrintRef::new(0),
    };
    let mut preset = mixed_print_preset();
    preset.seats[0].starting_battlefield = vec![
        entry("Eden, Seat of the Sanctum"),
        entry("Forest"),
        entry("Forest"),
        entry("Forest"),
        entry("Forest"),
        entry("Forest"),
    ];
    let mut engine = Engine::new(&preset, Registry).unwrap();
    let view = settle(&mut engine, None);
    let me = PlayerId::new(0);
    let eden = view
        .battlefield
        .iter()
        .find(|o| o.name == "Eden, Seat of the Sanctum")
        .unwrap()
        .id;
    for land in view.battlefield.iter().filter(|o| o.name == "Forest") {
        engine
            .apply(me, PlayerAction::ActivateManaAbility { source: land.id })
            .unwrap();
    }
    engine
        .apply(
            me,
            PlayerAction::ActivateAbility {
                source: eden,
                ability_index: 1,
            },
        )
        .unwrap();
    while let Pending::Priority { player, .. } = engine.pending().clone() {
        engine.apply(player, PlayerAction::PassPriority).unwrap();
    }
    assert!(matches!(engine.pending(), Pending::YesNo { .. }));
    engine.apply(me, PlayerAction::YesNo(true)).unwrap();
    assert!(
        matches!(engine.pending(), Pending::ChooseTargets { .. }),
        "expected reflexive ChooseTargets, got {:?}",
        engine.pending()
    );
    let dctx = engine.decision_context();
    assert_eq!(dctx.source, Some(eden));
    assert_eq!(
        dctx.ability_index,
        Some(baylee_core::ids::AbilityRef::SYNTHETIC)
    );
    assert!(
        !dctx.effects.is_empty(),
        "synthetic trigger decision_context must carry its effects for AI target evaluation"
    );
    let context = targeting_context(&engine, me).expect("targeting_context for reflexive trigger");
    assert_eq!(context.source.id, eden);
    assert_eq!(context.source.name, "Eden, Seat of the Sanctum");
    let text = context
        .text
        .expect("reflexive trigger should resolve to its Oracle sentence");
    let sentence = baylee_cards::oracle::sentence(
        baylee_cards::decks::by_name("Eden, Seat of the Sanctum").unwrap(),
        usize::from(text.face),
        text.line,
    )
    .unwrap();
    assert!(
        sentence.contains("When you do, return another target permanent card"),
        "unexpected sentence: {sentence}"
    );
    assert!(targeting_context(&engine, PlayerId::new(1)).is_none());
}

/// Deciding for a controlled player, a seat is told that player's timing:
/// Teferi's own controller making the locked opponent's decision (CR 724.5)
/// sees the lock the opponent is under, and is free again on its own
/// question.
#[test]
fn a_seat_deciding_for_a_locked_player_is_told_that_players_lock() {
    use baylee_engine::choice::{Pending, PlayerAction};

    let preset = a_table_under_teferi();
    let mut engine = Engine::new(&preset, Registry).expect("game starts");
    for _ in 0..2 {
        let Pending::Mulligan { player, .. } = engine.pending().clone() else {
            panic!("expected a mulligan")
        };
        engine.apply(player, PlayerAction::MulliganKeep).unwrap();
    }
    let (locked, teferi) = (PlayerId::new(0), PlayerId::new(1));
    let view = |decision_player| {
        player_view(
            engine.state(),
            teferi,
            0,
            None,
            &SeatContext {
                awaiting: Some(teferi),
                decision_player: Some(decision_player),
                ..SeatContext::default()
            },
            &[],
        )
    };
    assert!(
        view(locked).sorcery_lock.is_some(),
        "the controlled player's"
    );
    assert_eq!(view(teferi).sorcery_lock, None, "its own");
}

/// Confusion in the Ranks under one player, set off by the other: the
/// ability is its controller's, its target the other player's choice, and
/// every seat is told so while it stands on the stack.
#[test]
fn an_ability_aimed_by_someone_else_is_told_while_it_is_on_the_stack() {
    let entry = |name: &str| DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::decks::by_name(name).unwrap(),
        print: PrintRef::new(0),
    };
    let mut preset = mixed_print_preset();
    preset.seats[0].starting_hand = Some(vec![entry("Ornithopter")]);
    preset.seats[1].starting_battlefield =
        vec![entry("Confusion in the Ranks"), entry("Ondu Cleric")];
    let mut engine = Engine::new(&preset, Registry).unwrap();
    let view = settle(&mut engine, None);
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let cleric = view
        .battlefield
        .iter()
        .find(|object| object.name == "Ondu Cleric")
        .unwrap()
        .id;
    engine
        .apply(
            me,
            PlayerAction::CastSpell {
                card: view.hand[0].id,
            },
        )
        .unwrap();
    assert!(
        player_view(engine.state(), me, 0, None, &SeatContext::default(), &[])
            .foreign_targets
            .is_empty(),
        "a spell's targets are its caster's"
    );
    while !matches!(engine.pending(), Pending::ChooseTargets { .. }) {
        let Pending::Priority { player, .. } = *engine.pending() else {
            panic!("the spell resolves on passes: {:?}", engine.pending());
        };
        engine.apply(player, PlayerAction::PassPriority).unwrap();
    }
    engine
        .apply(
            me,
            PlayerAction::ChooseObjects {
                objects: vec![cleric],
            },
        )
        .unwrap();
    for seat in [me, them] {
        let view = player_view(engine.state(), seat, 0, None, &SeatContext::default(), &[]);
        assert_eq!(view.stack.len(), 1);
        assert_eq!(view.stack[0].controller, them);
        assert_eq!(view.foreign_targets, vec![view.stack[0].id]);
    }
}

/// The division of a spell's damage is announced as it is cast (CR 601.2d),
/// so every seat reads it on the stack, not only its caster in the question
/// it answered. Fire Covenant's split of 5 among two Zombies and Bloodflow
/// Connoisseur read "targets Zombie, Zombie, Bloodflow Connoisseur" to the
/// opponent, who could not tell which one died (Carbon block 3, attempt 18,
/// q210-q216).
#[test]
fn a_divided_spell_on_the_stack_shows_every_seat_its_division() {
    let entry = |name: &str| DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::decks::by_name(name).expect(name),
        print: PrintRef::new(0),
    };
    let mut preset = mixed_print_preset();
    preset.seats[0].starting_hand = Some(vec![entry("Arc Lightning")]);
    preset.seats[0].starting_battlefield =
        vec![entry("Mountain"), entry("Mountain"), entry("Mountain")];
    preset.seats[1].starting_battlefield = vec![entry("Grizzly Bears"), entry("Hill Giant")];
    let mut engine = Engine::new(&preset, Registry).unwrap();
    let view = settle(&mut engine, None);
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    for land in view.battlefield.iter().filter(|o| o.controller == me) {
        engine
            .apply(me, PlayerAction::ActivateManaAbility { source: land.id })
            .unwrap();
    }
    let named = |name: &str| {
        view.battlefield
            .iter()
            .find(|object| object.name == name)
            .unwrap()
            .id
    };
    let (bears, giant) = (named("Grizzly Bears"), named("Hill Giant"));
    let spell = view
        .hand
        .iter()
        .find(|card| card.name == "Arc Lightning")
        .unwrap()
        .id;
    engine
        .apply(me, PlayerAction::CastSpell { card: spell })
        .unwrap();
    engine
        .apply(
            me,
            PlayerAction::ChooseTargets {
                objects: vec![bears, giant],
                players: vec![them],
            },
        )
        .unwrap();
    // One to the Bears, the rest asked of the Giant, the player takes what is left.
    for share in [1, 1] {
        assert!(
            matches!(
                engine.pending(),
                Pending::ChooseNumber {
                    reason: baylee_engine::choice::NumberPrompt::DivideDamage { .. },
                    ..
                }
            ),
            "{:?}",
            engine.pending()
        );
        engine.apply(me, PlayerAction::ChooseNumber(share)).unwrap();
    }
    for seat in [me, them] {
        let view = seen_by(&engine, seat);
        assert_eq!(view.stack.len(), 1, "{:?}", engine.pending());
        let spell = &view.stack[0];
        let [division] = view.divided.as_slice() else {
            panic!("seat {seat:?}: one division, not {:?}", view.divided);
        };
        assert_eq!(division.object, spell.id);
        let shares: Vec<u32> = division.shares.iter().map(|(_, share)| *share).collect();
        assert_eq!(shares, vec![1, 1, 1], "seat {seat:?}: {division:?}");
        let targets: Vec<TargetRef> = division.shares.iter().map(|(target, _)| *target).collect();
        assert_eq!(
            targets, spell.targets,
            "the division names the targets by the stack's own handles"
        );
    }
    let watching = spectator_view(
        engine.state(),
        1,
        None,
        baylee_core::ids::SeatSet::new(),
        baylee_core::ids::SeatSet::new(),
        &[],
        &[],
    );
    assert_eq!(
        watching.divided,
        seen_by(&engine, them).divided,
        "a spectator is told it as every seat is"
    );
    // Gone with the spell.
    while !view_stack_empty(&engine) {
        let Pending::Priority { player, .. } = *engine.pending() else {
            panic!("the spell resolves on passes: {:?}", engine.pending());
        };
        engine.apply(player, PlayerAction::PassPriority).unwrap();
    }
    assert!(seen_by(&engine, them).divided.is_empty());
}

fn view_stack_empty(engine: &Engine<Registry>) -> bool {
    engine.state().zones.list(ZoneLocation::Stack).is_empty()
}

fn entry_of(name: &str) -> DeckEntry {
    DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::decks::by_name(name).unwrap(),
        print: PrintRef::new(0),
    }
}

#[test]
fn public_class_levels_reach_players_and_spectators_without_leaking_the_printing() {
    use baylee_engine::object::{CounterKind, Rider, Status};

    let mut preset = mixed_print_preset();
    preset.seats[0].starting_battlefield = vec![entry_of("Druid Class"), entry_of("Forest")];
    let mut state = GameState::from_preset(&preset, &Registry).unwrap();
    let find = |name| {
        let card = entry_of(name).card;
        state
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .copied()
            .find(|&id| {
                state
                    .object(id)
                    .unwrap()
                    .card
                    .is_some_and(|identity| identity.index == card)
            })
            .unwrap()
    };
    let class = find("Druid Class");
    let forest = find("Forest");
    let me = PlayerId::new(0);
    let check = |state: &GameState, class_level, forest_level, counters| {
        let check_objects = |battlefield: &[baylee_view::PublicObject]| {
            let class = battlefield.iter().find(|o| o.id == class).unwrap();
            let forest = battlefield.iter().find(|o| o.id == forest).unwrap();
            assert_eq!(class.class_level, class_level);
            assert_eq!(forest.class_level, forest_level);
            assert_eq!(
                class.counter_count(baylee_view::CounterKind::Level),
                counters
            );
        };
        for seat in [me, PlayerId::new(1)] {
            let view = player_view(state, seat, 0, None, &SeatContext::default(), &[]);
            check_objects(&view.battlefield);
        }
        let view = spectator_view(state, 0, None, SeatSet::new(), SeatSet::new(), &[], &[]);
        check_objects(&view.battlefield);
    };

    check(&state, Some(1), None, 0);
    state
        .object_mut(class)
        .unwrap()
        .status
        .insert(Status::FACE_DOWN);
    check(&state, None, None, 0);
    let class_obj = state.object_mut(class).unwrap();
    class_obj.status.remove(Status::FACE_DOWN);
    class_obj.riders.push(Rider::ClassLevel(2));
    class_obj.counters.add(CounterKind::Level, 4);
    state
        .object_mut(forest)
        .unwrap()
        .riders
        .push(Rider::ClassLevel(3));
    check(&state, Some(2), Some(3), 4);

    state
        .object_mut(class)
        .unwrap()
        .status
        .insert(Status::FACE_DOWN);
    check(&state, Some(2), Some(3), 4);
    let view = spectator_view(&state, 0, None, SeatSet::new(), SeatSet::new(), &[], &[]);
    let face_down = view.battlefield.iter().find(|o| o.id == class).unwrap();
    assert_eq!(face_down.card, None);
    assert_eq!(face_down.rules, None);
}

#[test]
fn chosen_card_type_second_subtype_and_number_reach_every_seat_and_hide_when_face_down() {
    let mut preset = mixed_print_preset();
    preset.seats[0].starting_hand =
        Some(vec![entry_of("Serra's Emissary"), entry_of("Shapeshifter")]);
    preset.seats[0].starting_battlefield = vec![entry_of("Plains"); 13];
    let mut engine = Engine::new(&preset, Registry).unwrap();
    let view = settle(&mut engine, None);
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    for object in &view.battlefield {
        engine
            .apply(me, PlayerAction::ActivateManaAbility { source: object.id })
            .unwrap();
    }
    let emissary = view.hand[0].id;
    let shifter = view.hand[1].id;
    engine
        .apply(me, PlayerAction::CastSpell { card: emissary })
        .unwrap();
    while let Pending::Priority { player, .. } = engine.pending() {
        engine.apply(*player, PlayerAction::PassPriority).unwrap();
    }
    engine
        .apply(
            me,
            PlayerAction::ChooseCardType(baylee_core::types::TypeSet::CREATURE),
        )
        .unwrap();

    engine
        .apply(me, PlayerAction::CastSpell { card: shifter })
        .unwrap();
    while let Pending::Priority { player, .. } = engine.pending() {
        engine.apply(*player, PlayerAction::PassPriority).unwrap();
    }
    engine.apply(me, PlayerAction::ChooseNumber(4)).unwrap();

    let mut state = engine.state().clone();
    let mountain_sub = baylee_core::generated::subtypes::land::MOUNTAIN;
    state.object_mut(emissary).unwrap().riders.push(
        baylee_engine::object::Rider::SecondChosenSubtype(mountain_sub),
    );

    for seat in [me, them] {
        let shown = player_view(&state, seat, 0, None, &SeatContext::default(), &[]);
        let em = shown.object(emissary).unwrap();
        assert_eq!(
            em.chosen_card_type,
            Some(baylee_core::types::TypeSet::CREATURE)
        );
        assert_eq!(em.second_chosen_subtype, Some(mountain_sub));
        assert_eq!(shown.object(shifter).unwrap().chosen_number, Some(4));
    }

    for id in [emissary, shifter] {
        state
            .object_mut(id)
            .unwrap()
            .status
            .insert(baylee_engine::object::Status::FACE_DOWN);
    }
    for seat in [me, them] {
        let shown = player_view(&state, seat, 0, None, &SeatContext::default(), &[]);
        let em = shown.object(emissary).unwrap();
        assert_eq!(em.chosen_card_type, None);
        assert_eq!(em.second_chosen_subtype, None);
        assert_eq!(shown.object(shifter).unwrap().chosen_number, None);
    }
}

fn setup_barter_in_blood() -> (Engine<Registry>, crate::log::GameLog) {
    let mut preset = mixed_print_preset();
    preset.seats[0].starting_hand = Some(vec![entry_of("Barter in Blood")]);
    preset.seats[0].starting_battlefield = vec![
        entry_of("Swamp"),
        entry_of("Swamp"),
        entry_of("Swamp"),
        entry_of("Swamp"),
        entry_of("Grizzly Bears"),
        entry_of("Grizzly Bears"),
        entry_of("Grizzly Bears"),
    ];
    preset.seats[1].starting_battlefield = vec![
        entry_of("Grizzly Bears"),
        entry_of("Grizzly Bears"),
        entry_of("Grizzly Bears"),
    ];
    let mut engine = Engine::new(&preset, Registry).unwrap();
    let mut log = crate::log::GameLog::new(engine.state());
    let view = settle(&mut engine, None);
    log.consume(engine.state());
    let me = PlayerId::new(0);
    for object in view
        .battlefield
        .iter()
        .filter(|o| o.controller == me && o.name == "Swamp")
    {
        engine
            .apply(me, PlayerAction::ActivateManaAbility { source: object.id })
            .unwrap();
    }
    let barter = view.hand[0].id;
    engine
        .apply(me, PlayerAction::CastSpell { card: barter })
        .unwrap();
    while let Pending::Priority { player, .. } = engine.pending() {
        engine.apply(*player, PlayerAction::PassPriority).unwrap();
    }
    (engine, log)
}

#[test]
fn barter_in_blood_exposes_earlier_apnap_permanent_choices_until_simultaneous_sacrifice() {
    let (mut engine, mut log) = setup_barter_in_blood();
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let log_from = log.len();
    let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseCards for seat 0: {:?}", engine.pending());
    };
    assert_eq!(player, me);
    assert_eq!(options.len(), 3);
    let kept = options[0];
    let doomed = [options[1], options[2]];
    engine
        .apply(
            me,
            PlayerAction::ChooseObjects {
                objects: vec![kept],
            },
        )
        .unwrap();
    log.consume(engine.state());

    let expected = vec![
        baylee_view::HeldChoice {
            player: me,
            object: Some(doomed[0]),
            action: baylee_view::ChosenAction::Sacrifice,
        },
        baylee_view::HeldChoice {
            player: me,
            object: Some(doomed[1]),
            action: baylee_view::ChosenAction::Sacrifice,
        },
    ];
    for seat in [me, them] {
        let shown = seen_by(&engine, seat);
        assert_eq!(shown.held_choices, expected);
        assert!(shown.object(doomed[0]).is_some(), "still on battlefield");
    }
    let lines = log.told(them, log_from, log.len());
    assert!(lines.iter().any(|e| matches!(
        &e.event,
        baylee_view::LogEvent::CardsKept { player, cards }
            if *player == me && matches!(cards.as_slice(), [baylee_view::LogObject::Known { id, .. }] if *id == kept)
    )));

    let Pending::ChooseCards {
        player: second,
        options: their_opts,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseCards for seat 1: {:?}", engine.pending());
    };
    assert_eq!(second, them);
    engine
        .apply(
            them,
            PlayerAction::ChooseObjects {
                objects: vec![their_opts[0]],
            },
        )
        .unwrap();
    assert!(seen_by(&engine, me).held_choices.is_empty());
    assert!(
        seen_by(&engine, me)
            .battlefield
            .iter()
            .all(|o| !doomed.contains(&o.id))
    );
}

fn venture_descent(
    engine: &mut Engine<Registry>,
    me: PlayerId,
    descent: baylee_core::ids::ObjectId,
    legend: baylee_core::ids::ObjectId,
    mode_pick: Option<usize>,
) {
    engine
        .dev_state_mut(me)
        .unwrap()
        .object_mut(descent)
        .unwrap()
        .status
        .remove(baylee_engine::object::Status::TAPPED);
    engine
        .apply(
            me,
            PlayerAction::ActivateAbility {
                source: descent,
                ability_index: 1,
            },
        )
        .unwrap_or_else(|e| panic!("activate descent: {e:?}; pending={:?}", engine.pending()));
    engine
        .apply(
            me,
            PlayerAction::ChooseObjects {
                objects: vec![legend],
            },
        )
        .unwrap_or_else(|e| panic!("tap legend: {e:?}; pending={:?}", engine.pending()));
    while let Pending::Priority { player, .. } = engine.pending() {
        engine.apply(*player, PlayerAction::PassPriority).unwrap();
    }
    if let Some(pick) = mode_pick {
        assert!(
            matches!(engine.pending(), Pending::ChooseCastMode { .. }),
            "expected dungeon mode choice, got {:?}",
            engine.pending()
        );
        engine.apply(me, PlayerAction::ChooseMode(pick)).unwrap();
    }
    while !view_stack_empty(engine) {
        let Pending::Priority { player, .. } = *engine.pending() else {
            break;
        };
        engine.apply(player, PlayerAction::PassPriority).unwrap();
    }
}

fn assert_sandfall_sacrifice(
    engine: &mut Engine<Registry>,
    log: &mut crate::log::GameLog,
    me: PlayerId,
    them: PlayerId,
    descent: baylee_core::ids::ObjectId,
    legend: baylee_core::ids::ObjectId,
) {
    venture_descent(engine, me, descent, legend, None);
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!(
            "expected Sandfall Cell sacrifice choice: {:?}",
            engine.pending()
        );
    };
    let sac = options[0];
    let sac_from = log.len();
    engine
        .apply(me, PlayerAction::ChooseObjects { objects: vec![sac] })
        .unwrap();
    log.consume(engine.state());
    assert_eq!(
        seen_by(engine, them).held_choices,
        vec![baylee_view::HeldChoice {
            player: me,
            object: Some(sac),
            action: baylee_view::ChosenAction::Sacrifice,
        }]
    );
    assert!(log.told(them, sac_from, log.len()).iter().any(|e| matches!(
        &e.event,
        baylee_view::LogEvent::CardsChosen {
            player,
            cards,
            action: baylee_view::ChosenAction::Sacrifice,
        } if *player == me && matches!(cards.as_slice(), [baylee_view::LogObject::Known { id, .. }] if *id == sac)
    )));
    engine
        .apply(them, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
}

#[test]
fn dungeon_tax_discard_announces_choice_without_revealing_the_hand_card() {
    let mut preset = mixed_print_preset();
    preset.seats[0].starting_hand = Some(vec![entry_of("Lightning Bolt"), entry_of("Plains")]);
    preset.seats[1].starting_hand = Some(vec![entry_of("Island")]);
    let mut bf = vec![
        entry_of("Dungeon Descent"),
        entry_of("Dungeon Descent"),
        entry_of("Dungeon Descent"),
        entry_of("Isamaru, Hound of Konda"),
        entry_of("Seshiro the Anointed"),
        entry_of("Zo-Zu the Punisher"),
    ];
    bf.extend(std::iter::repeat_n(entry_of("Plains"), 12));
    preset.seats[0].starting_battlefield = bf;
    preset.seats[1].starting_battlefield = vec![entry_of("Plains")];
    let mut engine = Engine::new(&preset, Registry).unwrap();
    let mut log = crate::log::GameLog::new(engine.state());
    let view = settle(&mut engine, None);
    log.consume(engine.state());
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    for p in view
        .battlefield
        .iter()
        .filter(|o| o.controller == me && o.name == "Plains")
    {
        engine
            .apply(me, PlayerAction::ActivateManaAbility { source: p.id })
            .unwrap();
    }
    let descents: Vec<_> = view
        .battlefield
        .iter()
        .filter(|o| o.name == "Dungeon Descent")
        .map(|o| o.id)
        .collect();
    let legends: Vec<_> = view
        .battlefield
        .iter()
        .filter(|o| {
            o.supertypes
                .contains(baylee_core::types::SupertypeSet::LEGENDARY)
        })
        .map(|o| o.id)
        .collect();
    // Mode 2 enters Tomb of Annihilation; mode 0 advances to Veils of Fear.
    venture_descent(&mut engine, me, descents[0], legends[0], Some(2));
    venture_descent(&mut engine, me, descents[1], legends[1], Some(0));

    let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected Veils of Fear discard choice: {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, me);
    let log_from = log.len();
    engine
        .apply(
            me,
            PlayerAction::ChooseObjects {
                objects: vec![options[0]],
            },
        )
        .unwrap();
    log.consume(engine.state());

    assert_eq!(
        seen_by(&engine, them).held_choices,
        vec![baylee_view::HeldChoice {
            player: me,
            object: None,
            action: baylee_view::ChosenAction::Discard,
        }],
        "CR 101.4d withholds the chosen hand card handle"
    );
    assert!(log.told(them, log_from, log.len()).iter().any(|e| matches!(
        &e.event,
        baylee_view::LogEvent::CardsChosen {
            player,
            cards,
            action: baylee_view::ChosenAction::Discard,
        } if *player == me && cards == &[baylee_view::LogObject::Hidden]
    )));
    engine
        .apply(them, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();

    assert_sandfall_sacrifice(&mut engine, &mut log, me, them, descents[2], legends[2]);
    let forked = engine
        .fork_for(them, baylee_engine::engine::DeckKnowledge::Known, 99)
        .expect("fork succeeds");
    assert!(forked.state().journal.entries().iter().any(|entry| matches!(
        &entry.event,
        baylee_engine::event::GameEvent::CardsChosen { cards, action: baylee_engine::event::ChosenAction::Discard, .. }
            if cards == &[baylee_core::ids::ObjectId::NO_SOURCE]
    )));
}
