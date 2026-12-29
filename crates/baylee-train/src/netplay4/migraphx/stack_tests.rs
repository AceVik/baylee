//! Public observations only. Exercise the encoder and the fixed input check
//! without a game, an exported model or an execution provider.
use super::{Extents, LARGE, SHAPE};
use crate::cardstructure::{catalog, digest, refs::candidate_refs};
use crate::features4::{
    ENTITY_TOKEN_OFFSET, EdgeRel4, EncodedCandidates4, EncodedState4, MAX_ENTITIES,
    SEAT_TOKEN_OFFSET, pack_object_id,
};
use crate::features11::{encode_candidates11, encode_state11};
use crate::netplay4::{CatalogPolicy4, StepRow, structure};
use baylee_cards::{decks::by_name, tokens};
use baylee_client_core::test_support::{ViewBuilder, project_current_targets, token};
use baylee_core::color::{Color, ColorSet};
use baylee_core::ids::{AbilityRef, CardIndex, PlayerId, PrintRef};
use baylee_core::types::{SubtypeSet, TypeSet};
use baylee_engine::choice::{Pending, PlayerAction, TargetPrompt};
use baylee_view::{CardIdentity, PlayerView, PublicObject, RulesFace, StackItem, TargetRef};

fn target_one(view: &PlayerView) -> Pending {
    Pending::ChooseTargets {
        player: view.seat,
        options: view.stack.iter().map(|object| object.id).collect(),
        player_options: vec![],
        min: 1,
        max: 1,
        reason: TargetPrompt::Targets,
    }
}

fn stack_object(slot: u32, name: &str, item: StackItem) -> PublicObject {
    let mut object = token(slot, 1, name, 0, 0);
    object.types = TypeSet::EMPTY;
    object.power = None;
    object.toughness = None;
    object.stack_item = Some(item);
    object.targets = vec![TargetRef::Player(PlayerId::new(0))];
    object
}

/// One spell and its copies, all pointing at the viewing seat. A counterspell
/// can target any of them, including the last object (the next to resolve).
pub(super) fn spell_stack(size: usize) -> (PlayerView, Pending) {
    let name = "Lightning Bolt";
    let card = by_name(name).unwrap();
    let stack = (1..=u32::try_from(size).unwrap())
        .map(|slot| {
            let mut spell = stack_object(slot, name, StackItem::Spell);
            spell.types = TypeSet::INSTANT;
            spell.colors = ColorSet::of(Color::Red);
            spell.mana_value = 1;
            spell.rules = Some(RulesFace { card, face: 0 });
            if slot == 1 {
                spell.card = Some(CardIdentity {
                    index: card,
                    print: PrintRef::new(0),
                    face: 0,
                });
            }
            spell
        })
        .collect();
    let view = ViewBuilder::new(2).with_stack(stack).build();
    let pending = target_one(&view);
    (view, pending)
}

fn pack(
    state: &EncodedState4,
    menu: &EncodedCandidates4,
    card: CardIndex,
) -> anyhow::Result<StepRow> {
    let cards = [card.get()];
    let current = catalog(&cards)?;
    let roots = structure::bind(
        catalog(&cards)?,
        &current,
        &digest(&current)?,
        CatalogPolicy4::Exact,
    )?;
    let row = StepRow::pack(state, menu, &[], 11, 11, Some(&roots))?;
    assert_eq!(row.rules_left_out, 0);
    Ok(row)
}

fn check_target_links(view: &PlayerView, state: &EncodedState4, menu: &EncodedCandidates4) {
    assert_eq!(menu.candidates.len(), view.stack.len());
    let mut linked = 0;
    for (object, candidate) in view.stack.iter().zip(&menu.candidates) {
        assert!(matches!(
            &candidate.action,
            Some(PlayerAction::ChooseTargets { objects, players })
                if objects.as_slice() == [object.id] && players.is_empty()
        ));
        if let Ok(index) = usize::try_from(candidate.entity_idx) {
            linked += 1;
            assert_eq!(state.entity_object_ids[index], pack_object_id(object.id));
            assert_eq!(
                candidate_refs(candidate, state),
                state.entity_rule_refs[index]
            );
            assert!(!state.entity_rule_refs[index].is_empty());
        } else {
            assert_eq!(candidate.entity_idx, -1);
        }
    }
    let field_rows = state
        .entity_zone_ids
        .iter()
        .filter(|&&zone| zone == crate::features4::EntityZone4::Battlefield as u8)
        .count();
    assert_eq!(linked, view.stack.len().min(MAX_ENTITIES - field_rows));
    let top = view.top_of_stack().unwrap();
    let top_index = state.find_entity(top.id);
    eprintln!(
        "E11 stack={} linked={linked} top={top_index:?} edges={} choices={}",
        view.stack.len(),
        state.edges.len(),
        menu.candidates.len()
    );
    if let Some(index) = top_index {
        let src = ENTITY_TOKEN_OFFSET + i16::try_from(index).unwrap();
        assert!(
            state
                .edges
                .contains(&[src, SEAT_TOKEN_OFFSET, EdgeRel4::StackTarget as i16])
        );
        assert_eq!(state.entity_feat[index][125].to_bits(), 0.0_f32.to_bits());
    } else {
        // The current encoder fills its entity budget from the bottom. A
        // future top-first policy can retain the top even under overflow.
        assert!(
            view.stack.len() > linked,
            "lost the top despite free capacity"
        );
    }
}

#[test]
fn spells_keep_individual_targets_and_rules_up_to_the_entity_limit() -> anyhow::Result<()> {
    for size in [128, 512, MAX_ENTITIES, 2_000] {
        let (view, pending) = spell_stack(size);
        let state = encode_state11(&view, Some(&pending), None, &[None, None]);
        let menu = encode_candidates11(&state, &view, &pending);
        check_target_links(&view, &state, &menu);
        let row = pack(&state, &menu, view.stack[0].card.unwrap().index)?;
        let used = Extents::for_call(&[&row], None)?;
        let entities = size.min(MAX_ENTITIES);
        assert_eq!(used.entities, entities);
        // Controller and target per spell, plus a chain between copies.
        assert_eq!(used.edges, 3 * entities - 1);
        assert_eq!(used.candidates, size);
        assert_eq!((used.entity_rules, used.candidate_rules), (2, 2));
        assert!(Extents::for_call(&[&row], Some(SHAPE)).is_err());
        let large = Extents::for_call(&[&row], Some(LARGE));
        if size <= LARGE.candidates {
            assert_eq!(large?, LARGE);
        } else {
            // The action list still names every spell even if some have
            // no entity. This oversized menu must fail before dispatch.
            assert!(
                large
                    .unwrap_err()
                    .to_string()
                    .contains("exceeds fixed dimensions")
            );
        }
    }
    Ok(())
}

fn trigger_stack(size: u32) -> (PlayerView, Pending) {
    let name = "Blood Artist";
    let card = by_name(name).unwrap();
    let mut source = token(1, 1, name, 0, 1);
    source.colors = ColorSet::of(Color::Black);
    source.mana_value = 2;
    source.card = Some(CardIdentity {
        index: card,
        print: PrintRef::new(0),
        face: 0,
    });
    source.rules = Some(RulesFace { card, face: 0 });
    let item = StackItem::Ability {
        source: source.id,
        ability: Some(AbilityRef::new(card, 0)),
        text: None,
        rules: source.rules,
        token: None,
    };
    let stack = (2..size + 2)
        .map(|slot| stack_object(slot, name, item))
        .collect();
    let view = ViewBuilder::new(2)
        .with_battlefield(1, [source])
        .with_stack(stack)
        .build();
    let pending = target_one(&view);
    (view, pending)
}

#[test]
fn each_trigger_already_on_the_stack_has_a_source_and_target() -> anyhow::Result<()> {
    let (view, pending) = trigger_stack(512);
    let card = view.battlefield[0].card.unwrap().index;
    let state = encode_state11(&view, Some(&pending), None, &[None, None]);
    let menu = encode_candidates11(&state, &view, &pending);
    check_target_links(&view, &state, &menu);
    let top = state.find_entity(view.top_of_stack().unwrap().id).unwrap();
    let src = state.find_entity(view.battlefield[0].id).unwrap();
    assert!(state.edges.contains(&[
        ENTITY_TOKEN_OFFSET + i16::try_from(top)?,
        ENTITY_TOKEN_OFFSET + i16::try_from(src)?,
        EdgeRel4::StackSource as i16,
    ]));
    let refs = &state.entity_rule_refs[top];
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].role, 5);
    assert_eq!(refs[0].key, format!("a/{}/0/0", card.get()));
    let row = pack(&state, &menu, card)?;
    let used = Extents::for_call(&[&row], None)?;
    assert_eq!(
        (used.entities, used.edges, used.candidates),
        (513, 1537, 512)
    );
    assert_eq!((used.entity_rules, used.candidate_rules), (2, 1));
    assert_eq!(Extents::for_call(&[&row], Some(LARGE))?, LARGE);
    Ok(())
}

/// Stack choices for the full menu. Only the trigger case needs a separate
/// permanent for the source. Every Soldier has its own public object id.
pub(super) fn huge_stack(triggered: bool) -> (PlayerView, Pending) {
    let (mut view, pending) = if triggered {
        trigger_stack(5_000)
    } else {
        spell_stack(5_000)
    };
    let soldier = &tokens::SOLDIER_1_1_WHITE;
    let token_id = tokens::token_id(soldier);
    assert_ne!(token_id, u16::MAX);
    view.battlefield.extend((6_000..6_500).map(|slot| {
        let mut object = token(slot, 0, soldier.name, 1, 1);
        object.token = Some(token_id);
        object.colors = soldier.colors;
        object.subtypes = SubtypeSet::from_slice(soldier.subtypes);
        object
    }));
    project_current_targets(&mut view);
    (view, pending)
}

#[test]
fn grouped_soldiers_and_five_thousand_stack_objects_have_separate_menu_limits() -> anyhow::Result<()>
{
    for triggered in [false, true] {
        let (view, all_targets) = huge_stack(triggered);
        let card = if triggered {
            view.battlefield[0].card.unwrap().index
        } else {
            view.stack[0].card.unwrap().index
        };
        let grouped =
            crate::features11::encode_stack11(&view, Some(&all_targets), None, &[None, None])?;
        let menu = encode_candidates11(&grouped, &view, &all_targets);
        let mut row = pack(&grouped, &menu, card)?;
        let slots = crate::netplay4::inference::repeated::compact(&mut row, &grouped, &menu)?;
        assert_eq!(slots.len(), 5000);
        assert!(row.fits(SHAPE));
        assert_ne!(slots[4999], slots[4998]);
        let players = Pending::ChooseTargets {
            player: view.seat,
            options: vec![],
            player_options: vec![PlayerId::new(0), PlayerId::new(1)],
            min: 1,
            max: 1,
            reason: TargetPrompt::Targets,
        };
        assert_eq!(view.stack.len(), 5_000);
        let field_rows = 1 + usize::from(triggered);
        for (pending, choices) in [(&all_targets, 5_000), (&players, 2)] {
            let state = encode_state11(&view, Some(pending), None, &[None, None]);
            let menu = encode_candidates11(&state, &view, pending);
            let group = state
                .find_entity(view.battlefield.last().unwrap().id)
                .unwrap();
            assert_eq!(state.entity_group_members[group].len(), 500);
            assert_eq!(state.entity_feat[group][122].to_bits(), 500.0_f32.to_bits());
            assert_eq!(state.entity_rule_refs[group].len(), 1);
            let row = pack(&state, &menu, card)?;
            let used = Extents::for_call(&[&row], None)?;
            assert_eq!(used.entities, MAX_ENTITIES);
            assert_eq!(used.candidates, choices);
            let stack_rows = MAX_ENTITIES - field_rows;
            // Same-card links between spells make one less edge than
            // abilities, which each link directly to their shared source.
            assert_eq!(
                used.edges,
                field_rows + 3 * stack_rows - usize::from(!triggered)
            );
            let top = state.find_entity(view.top_of_stack().unwrap().id);
            eprintln!("E11 triggered={triggered} soldiers=500 stack=5000 top={top:?} {used:?}");
            let large = Extents::for_call(&[&row], Some(LARGE));
            if choices > LARGE.candidates {
                check_target_links(&view, &state, &menu);
                assert!(
                    large
                        .unwrap_err()
                        .to_string()
                        .contains("exceeds fixed dimensions")
                );
            } else {
                // Shape validation sees only the rows that survived encoding.
                // A fitting two-player prompt cannot prove a complete view.
                assert_eq!(large?, LARGE);
                assert!(stack_rows < view.stack.len());
            }
        }
    }
    Ok(())
}
