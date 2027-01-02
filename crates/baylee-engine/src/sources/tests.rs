//! Rules-level source identities and retention, independent of card scripts.
use super::*;
use crate::event::Cause;
use crate::object::{AbilityLoc, PaidRecord, Status};
use crate::prevention::{ChosenSource, Shield};
use crate::state::{CardLookup, DelayedTrigger};
use crate::zone::ZonePosition;
use baylee_core::ids::CardIndex;
use baylee_core::preset::{FormatId, GamePreset, SeatController, SeatSpec};

const P: PlayerId = PlayerId::new(0);

#[test]
fn reverse_stack_index_matches_each_reference_query() {
    let mut state = game();
    let sources: Vec<_> = (0..71)
        .map(|_| {
            let id = object(&mut state, ZoneLocation::Battlefield, ObjectKind::Permanent);
            identity(state.object(id).unwrap())
        })
        .collect();
    for n in 0..1_000 {
        let id = object(&mut state, ZoneLocation::Stack, ObjectKind::AbilityOnStack);
        let holder = identity(state.object(id).unwrap());
        let a = sources[n % sources.len()];
        let b = sources[(n * 17) % sources.len()];
        let refs = BTreeMap::from([
            (Slot::Source, a),
            (Slot::Target(0), a),
            (Slot::Second(0), a),
            (Slot::Event, b),
        ]);
        state
            .source_memory
            .stack
            .insert(holder, std::sync::Arc::new(refs));
        if n % 2 == 0 {
            state.source_memory.event_readers.insert(holder);
        }
        // Stale holders must disappear; stale sources remain exact references.
        if n % 11 == 0 {
            state.object_mut(id).unwrap().version += 1;
        }
        if n % 13 == 0 {
            state.object_mut(id).unwrap().zone = Zone::Graveyard;
        }
    }
    let index = state.stack_source_references();
    for source in sources {
        assert_eq!(
            index.get(&source).cloned().unwrap_or_default(),
            state.source_referenced_by(source)
        );
        let newer = DamageSourceRef {
            version: source.version + 1,
            ..source
        };
        assert!(!index.contains_key(&newer));
    }
}
struct NoCards;
impl CardLookup for NoCards {
    fn card(&self, _: CardIndex) -> Option<&'static baylee_cards_dsl::CardDef> {
        None
    }
}
fn game() -> GameState {
    GameState::from_preset(
        &GamePreset {
            rules: baylee_core::card_metadata::RulesMetadata::default(),
            format: FormatId::Freeform,
            seed: 15,
            house_rules: crate::engine::testkit::house_rules(),
            modifiers: vec![],
            prints: vec![],
            seats: (0..2)
                .map(|_| SeatSpec {
                    controller: SeatController::Open,
                    capabilities: baylee_core::preset::SeatCapabilities::default(),
                    deck: vec![],
                    sideboard: vec![],
                    commanders: vec![],
                    starting_life: Some(20),
                    starting_hand: None,
                    starting_battlefield: vec![],
                    emblems: vec![],
                    team: None,
                })
                .collect(),
        },
        &NoCards,
    )
    .unwrap()
}
fn object(state: &mut GameState, zone: ZoneLocation, kind: ObjectKind) -> ObjectId {
    let name = state.names.intern("source fixture");
    state.create_bare(P, kind, name, zone)
}
fn move_to(state: &mut GameState, id: ObjectId, zone: ZoneLocation) {
    state
        .move_object(id, zone, ZonePosition::Top, Cause::Effect)
        .unwrap();
}
fn refers(state: &mut GameState, source: DamageSourceRef) -> ObjectId {
    let id = object(state, ZoneLocation::Stack, ObjectKind::AbilityOnStack);
    let obj = state.object_mut(id).unwrap();
    obj.ability = Some(AbilityLoc {
        card: None,
        source: source.object,
        index: 0,
    });
    obj.riders.push(Rider::AbilitySourceVersion(source.version));
    id
}
fn offered(state: &mut GameState) -> Vec<DamageSourceRef> {
    options(state, &Filter::Any, P, ObjectId::NO_SOURCE)
}

#[test]
fn delayed_reference_retains_a_departed_source_across_cleanup_and_expires_with_the_trigger() {
    let mut state = game();
    let source = object(&mut state, ZoneLocation::Battlefield, ObjectKind::Permanent);
    let was = state.source_identity(source).unwrap();
    state.delayed.push(DelayedTrigger {
        controller: P,
        when: DelayedWhen::NextUpkeep,
        action: DelayedAction::Trigger {
            source,
            source_version: was.version,
            effects: &[],
            text: crate::text_changes::TextChangeMap::IDENTITY,
        },
    });
    move_to(&mut state, source, ZoneLocation::Graveyard(P));
    move_to(&mut state, source, ZoneLocation::Hand(P));
    state.prune_damage_sources();
    assert!(offered(&mut state).contains(&was));
    assert_eq!(state.source_object(was).unwrap().zone, Zone::Battlefield);
    state.delayed.clear();
    state.prune_damage_sources();
    assert!(!offered(&mut state).contains(&was));
    assert!(state.source_object(was).is_none());
}

#[test]
fn ceased_source_and_stack_target_references_are_exact_and_copyable() {
    let mut state = game();
    let token = object(&mut state, ZoneLocation::Battlefield, ObjectKind::Permanent);
    let was = state.source_identity(token).unwrap();
    let ability = refers(&mut state, was);
    let target = object(&mut state, ZoneLocation::Battlefield, ObjectKind::Permanent);
    let old_target = state.source_identity(target).unwrap();
    state.object_mut(ability).unwrap().targets.push(target);
    move_to(&mut state, token, ZoneLocation::Graveyard(P));
    state.remember_damage_source(token);
    state.zones.remove(token, ZoneLocation::Graveyard(P));
    state.arena.remove(token);
    move_to(&mut state, target, ZoneLocation::Hand(P));
    move_to(&mut state, target, ZoneLocation::Battlefield);
    let copy = refers(&mut state, was);
    state.object_mut(copy).unwrap().targets.push(target);
    state.copy_source_references(state.source_identity(ability).unwrap(), copy);
    state.zones.remove(ability, ZoneLocation::Stack);
    state.arena.remove(ability);
    state.prune_damage_sources();
    assert!(offered(&mut state).contains(&was));
    assert!(offered(&mut state).contains(&old_target));
    assert_eq!(state.source_referenced_by(old_target), vec![copy]);
    state.bind_target_references(
        copy,
        &TargetReferences {
            first: vec![state.source_identity(target).unwrap()],
            second: Vec::new(),
            extra: Vec::new(),
        },
    );
    state.prune_damage_sources();
    assert!(!offered(&mut state).contains(&old_target));
    assert!(offered(&mut state).contains(&state.source_identity(target).unwrap()));
}

#[test]
fn loop_signature_distinguishes_the_departed_spell_decisions_a_live_trigger_can_copy() {
    let mut state = game();
    let spell = object(&mut state, ZoneLocation::Stack, ObjectKind::Spell);
    let reference = state.source_identity(spell).unwrap();
    let target = object(&mut state, ZoneLocation::Battlefield, ObjectKind::Permanent);
    state.object_mut(spell).unwrap().targets.push(target);
    state.object_mut(spell).unwrap().x_value = 3;
    state.divided.push((
        spell,
        vec![(
            crate::choice::TargetRef::Object(state.source_identity(target).unwrap()),
            3,
        )],
    ));
    refers(&mut state, reference);
    move_to(&mut state, spell, ZoneLocation::Graveyard(P));
    state.prune_damage_sources();
    let baseline = state.loop_signature();
    let mut changed_division = state.clone();
    changed_division
        .source_memory
        .divisions
        .get_mut(&reference)
        .unwrap()[0]
        .1 = 2;
    assert_ne!(baseline, changed_division.loop_signature());
    let mut changed_x = state.clone();
    changed_x
        .damage_sources
        .iter_mut()
        .find(|o| identity(o) == reference)
        .map(std::sync::Arc::make_mut)
        .unwrap()
        .x_value = 2;
    assert_ne!(baseline, changed_x.loop_signature());
}

#[test]
fn only_an_actual_resolving_permanent_spell_extends_the_selected_source() {
    for resolves in [false, true] {
        let mut state = game();
        let spell = object(&mut state, ZoneLocation::Stack, ObjectKind::Spell);
        let chosen = ChosenSource::new(
            &state,
            state.source_identity(spell).unwrap(),
            &Filter::Any,
            P,
            spell,
        )
        .unwrap();
        if resolves {
            state.begin_permanent_resolution(spell);
        }
        state.object_mut(spell).unwrap().kind = ObjectKind::Permanent;
        move_to(&mut state, spell, ZoneLocation::Battlefield);
        assert_eq!(
            chosen.deals_as(&state, state.object(spell).unwrap()),
            resolves
        );
        move_to(&mut state, spell, ZoneLocation::Hand(P));
        move_to(&mut state, spell, ZoneLocation::Battlefield);
        assert!(!chosen.deals_as(&state, state.object(spell).unwrap()));
    }
}

#[test]
fn shield_references_and_face_up_command_objects_are_sources_but_unrelated_graveyards_are_not() {
    let mut state = game();
    let source = object(&mut state, ZoneLocation::Battlefield, ObjectKind::Permanent);
    let was = state.source_identity(source).unwrap();
    let selected = ChosenSource::new(&state, was, &Filter::Any, P, source).unwrap();
    state.shields.push(Shield {
        protects: Shielded::Player(P),
        controller: P,
        kind: ShieldKind::NextFrom {
            source: selected,
            all_but: 0,
            gain_life: false,
            combat_only: false,
        },
    });
    move_to(&mut state, source, ZoneLocation::Graveyard(P));
    let other = object(&mut state, ZoneLocation::Graveyard(P), ObjectKind::Card);
    let command = object(&mut state, ZoneLocation::Command(P), ObjectKind::Card);
    let command_ref = state.source_identity(command).unwrap();
    let choices = offered(&mut state);
    assert!(choices.contains(&was));
    assert!(choices.contains(&command_ref));
    assert!(!choices.iter().any(|r| r.object == other));
    state
        .object_mut(command)
        .unwrap()
        .status
        .insert(Status::FACE_DOWN);
    assert!(!offered(&mut state).contains(&command_ref));
    state.shields.clear();
    state.prune_damage_sources();
    assert!(!offered(&mut state).contains(&was));
}

#[test]
fn paid_sacrifice_and_linked_return_refer_to_exact_objects_not_all_cards_linked_to_a_source() {
    let mut state = game();
    let source = object(&mut state, ZoneLocation::Battlefield, ObjectKind::Permanent);
    let was = state.source_identity(source).unwrap();
    let ability = refers(&mut state, was);
    let victim = object(&mut state, ZoneLocation::Battlefield, ObjectKind::Permanent);
    let sacrificed = state.source_identity(victim).unwrap();
    state.object_mut(ability).unwrap().paid = Some(Box::new(PaidRecord {
        sacrificed: Some((victim, sacrificed.version)),
        ..PaidRecord::default()
    }));
    move_to(&mut state, victim, ZoneLocation::Graveyard(P));
    let held = object(&mut state, ZoneLocation::Exile(P), ObjectKind::Card);
    state.object_mut(held).unwrap().riders.push(Rider::Linked {
        host: source,
        until: None,
    });
    let held_ref = state.source_identity(held).unwrap();
    state.capture_linked_references(
        ability,
        &[baylee_cards_dsl::Effect::GainLife {
            amount: baylee_cards_dsl::Amount::Fixed(1),
        }],
    );
    assert!(offered(&mut state).contains(&sacrificed));
    assert!(!offered(&mut state).contains(&held_ref));
    state.capture_linked_references(
        ability,
        &[baylee_cards_dsl::Effect::ReturnLinkedToBattlefield],
    );
    move_to(&mut state, held, ZoneLocation::Hand(P));
    assert!(offered(&mut state).contains(&held_ref));
    assert_eq!(state.source_referenced_by(held_ref), vec![ability]);
}

#[test]
fn exact_source_decisions_are_deterministic_and_snapshots_include_reference_history() {
    let mut state = game();
    let source = object(&mut state, ZoneLocation::Battlefield, ObjectKind::Permanent);
    let old = state.source_identity(source).unwrap();
    refers(&mut state, old);
    move_to(&mut state, source, ZoneLocation::Hand(P));
    move_to(&mut state, source, ZoneLocation::Battlefield);
    let mut replay = state.clone();
    assert_eq!(offered(&mut state), offered(&mut replay));
    assert_eq!(state.next_source_choice(), replay.next_source_choice());
    assert_eq!(state.snapshot_hash(), replay.snapshot_hash());
    assert_eq!(state.loop_signature(), replay.loop_signature());
    replay.next_source_choice();
    assert_eq!(
        state.loop_signature(),
        replay.loop_signature(),
        "choice counters do not break rules loops"
    );
    replay.source_memory.stack.clear();
    assert_ne!(state.loop_signature(), replay.loop_signature());
    assert_ne!(state.snapshot_hash(), replay.snapshot_hash());
}

#[test]
fn event_context_requires_an_actual_reader_and_copy_preserves_that_entitlement() {
    use baylee_cards_dsl::{Effect, PlayerRel, TargetSpec};
    for effects in [
        &[Effect::gain_life(1)][..],
        &[Effect::GainLife {
            amount: baylee_cards_dsl::Amount::Plus {
                base: &baylee_cards_dsl::Amount::Negated(
                    &baylee_cards_dsl::Amount::SaturatingSub {
                        base: &baylee_cards_dsl::Amount::EventLastToughness,
                        subtract: 1,
                    },
                ),
                offset: 1,
            },
        }][..],
        &[Effect::BecomeMonarch(PlayerRel::ControllerOfEvent)][..],
        &[Effect::EventObjectDealsDamageEqualToPower {
            target: TargetSpec::Player(PlayerRel::You),
        }][..],
        &[Effect::ReturnToBattlefieldTapped {
            target: TargetSpec::EventObject,
        }][..],
    ] {
        let mut state = game();
        let source = object(&mut state, ZoneLocation::Battlefield, ObjectKind::Permanent);
        let victim = object(&mut state, ZoneLocation::Graveyard(P), ObjectKind::Card);
        let event = state.source_identity(victim).unwrap();
        let source_ref = state.source_identity(source).unwrap();
        let original = refers(&mut state, source_ref);
        state.object_mut(original).unwrap().event_object = Some(victim);
        let effects = Box::leak(effects.to_vec().into_boxed_slice());
        state.capture_linked_references(original, effects);
        let reads = !matches!(
            effects[0],
            Effect::GainLife {
                amount: baylee_cards_dsl::Amount::Fixed(1)
            }
        );
        assert_eq!(offered(&mut state).contains(&event), reads);
        assert_eq!(state.source_referenced_by(event).contains(&original), reads);
        let copy = refers(&mut state, source_ref);
        state.object_mut(copy).unwrap().event_object = Some(victim);
        state.copy_source_references(state.source_identity(original).unwrap(), copy);
        move_to(&mut state, original, ZoneLocation::Graveyard(P));
        assert_eq!(offered(&mut state).contains(&event), reads);
        assert_eq!(
            state.source_referenced_by(event),
            if reads { vec![copy] } else { vec![] }
        );
    }
}

#[test]
fn a_chosen_source_criterion_freezes_words_but_rechecks_the_damage_sources_color() {
    use crate::text_changes::{RuleContext, TextReplacement};
    use baylee_core::color::{Color, ColorSet};
    static RED: Filter = Filter::HasColor(ColorSet::of(Color::Red));
    let mut state = game();
    let circle = object(&mut state, ZoneLocation::Battlefield, ObjectKind::Permanent);
    let dealer = object(&mut state, ZoneLocation::Battlefield, ObjectKind::Permanent);
    let untouched = object(&mut state, ZoneLocation::Battlefield, ObjectKind::Permanent);
    state.object_mut(dealer).unwrap().base_mut().colors = ColorSet::of(Color::Blue);
    state.object_mut(untouched).unwrap().base_mut().colors = ColorSet::of(Color::Red);
    let circle_identity = state.source_identity(circle).unwrap();
    let dealer_identity = state.source_identity(dealer).unwrap();
    state.text_changes.replace(
        circle_identity,
        TextReplacement {
            kind: baylee_cards_dsl::TextWordKind::Color,
            from: 3,
            to: 1,
        },
    );
    let context = RuleContext {
        source: circle,
        text: state.text_changes.get(circle_identity),
        resolved_name: None,
        resolved_subtype: None,
        reference: None,
        event_mana_value: None,
        event_amount: None,
    };
    assert_eq!(
        options_with_context(&mut state, &RED, P, context),
        vec![dealer_identity]
    );
    let chosen = ChosenSource::new_with_context(&state, dealer_identity, &RED, P, context).unwrap();
    state.text_changes.replace(
        circle_identity,
        TextReplacement {
            kind: baylee_cards_dsl::TextWordKind::Color,
            from: 1,
            to: 4,
        },
    );
    assert!(
        chosen.deals_as(&state, state.object(dealer).unwrap()),
        "the resolved shield still waits for blue"
    );
    state.object_mut(dealer).unwrap().base_mut().colors = ColorSet::of(Color::Red);
    assert!(
        !chosen.deals_as(&state, state.object(dealer).unwrap()),
        "the chosen source must still match at damage time"
    );
    state.object_mut(dealer).unwrap().base_mut().colors = ColorSet::of(Color::Blue);
    assert!(
        chosen.deals_as(&state, state.object(dealer).unwrap()),
        "a nonmatching event did not consume the criterion"
    );
}

#[test]
fn wording_and_copy_metadata_keep_phased_readers_and_release_retired_incarnations() {
    use crate::effects::{ContinuousEffect, EffectOrigin};
    use crate::text_changes::{TextChangeMap, TextOrigin, TextReplacement};
    use baylee_cards_dsl::{Duration, KeywordSet, Layer, TextWordKind};
    use baylee_core::color::Color;
    use baylee_core::ids::EffectId;
    let mut state = game();
    let source = object(&mut state, ZoneLocation::Battlefield, ObjectKind::Permanent);
    let old = state.source_identity(source).unwrap();
    state.text_changes.replace(
        old,
        TextReplacement {
            kind: TextWordKind::Color,
            from: 0,
            to: 1,
        },
    );
    let target = object(&mut state, ZoneLocation::Battlefield, ObjectKind::Permanent);
    let filter = EffectFilter::object(&state, target);
    let effect = state.effects.register(ContinuousEffect {
        id: EffectId::new(0),
        source: Some(target),
        controller: P,
        origin: EffectOrigin::Static,
        layer: Layer::Ability,
        timestamp: 1,
        duration: Duration::Indefinitely,
        filter,
        modifier: Modifier::AddKeyword(KeywordSet::FLYING),
    });
    state
        .effect_text_overrides
        .push((effect, TextOrigin::Live(old)));
    state.copy_snapshots.push((
        effect,
        std::sync::Arc::clone(&state.object(target).unwrap().base),
    ));
    move_to(&mut state, source, ZoneLocation::Graveyard(P));
    move_to(&mut state, source, ZoneLocation::Hand(P));
    state.effects.follow_phasing(|id| id == target);
    assert!(state.effects.iter().next().is_none());
    state.prune_damage_sources();
    assert_eq!(
        state.text_changes.get(old).color_word(Color::White),
        Color::Blue
    );
    assert_eq!(state.copy_snapshots.len(), 1);
    assert!(
        !offered(&mut state).contains(&old),
        "wording provenance alone is not source eligibility"
    );
    state.effects.follow_phasing(|_| false);
    let registered = state.effects.iter().next().unwrap();
    assert_eq!(
        state.effect_text(registered).color_word(Color::White),
        Color::Blue
    );
    state.effects.remove_where(|entry| entry.id == effect);
    state.prune_damage_sources();
    assert!(state.copy_snapshots.is_empty());
    assert!(state.effect_text_overrides.is_empty());
    // The most recent departure still supports look-back trigger collection.
    // A later departure replaces that bounded record with another incarnation.
    move_to(&mut state, source, ZoneLocation::Battlefield);
    move_to(&mut state, source, ZoneLocation::Graveyard(P));
    state.prune_damage_sources();
    assert_eq!(state.text_changes.get(old), TextChangeMap::IDENTITY);
}

#[test]
fn targeting_spell_predicate_keeps_second_targets_lki_and_exact_incarnations() {
    let mut state = game();
    let target = object(&mut state, ZoneLocation::Battlefield, ObjectKind::Permanent);
    let spell = object(&mut state, ZoneLocation::Stack, ObjectKind::Spell);
    let reference = identity(state.object(target).unwrap());
    state.bind_target_references(
        spell,
        &TargetReferences {
            first: vec![],
            second: vec![reference],
            extra: Vec::new(),
        },
    );
    let original = state.object(spell).unwrap().clone();
    assert!(state.spell_targets_affected(&original, target));
    state.object_mut(spell).unwrap().kind = ObjectKind::AbilityOnStack;
    assert!(!state.spell_targets_affected(state.object(spell).unwrap(), target));
    assert!(
        state.spell_targets_affected(&original, target),
        "retained spell kind and decisions"
    );
    state.object_mut(target).unwrap().version += 1;
    assert!(!state.spell_targets_affected(&original, target));
}
