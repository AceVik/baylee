//! Adjacent runs for opt-in G3 inference. The view and its action menu remain intact.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use baylee_core::ids::{DamageSourceRef, ObjectId, TargetRef};
use baylee_engine::choice::Pending;
use baylee_view::{PlayerView, PublicObject, StackItem};

/// Object-specific facts carried beside the projected stack objects.
#[derive(Default)]
struct Context {
    singletons: BTreeSet<ObjectId>,
    targets: BTreeSet<ObjectId>,
    references: BTreeMap<ObjectId, Vec<DamageSourceRef>>,
}

impl Context {
    fn new(view: &PlayerView, pending: Option<&Pending>) -> Self {
        let mut context = Self::default();
        let keep = &mut context.singletons;
        keep.extend(view.stack.last().map(|o| o.id));
        keep.extend(view.casting);
        keep.extend(view.announced_cast);
        keep.extend(view.sorcery_lock);
        keep.extend(view.targeting.as_ref().map(|t| t.source.id));
        keep.extend(view.held_choices.iter().filter_map(|choice| choice.object));
        keep.extend(view.ballots.iter().map(|vote| vote.choice));
        keep.extend(&view.foreign_targets);
        for division in &view.divided {
            keep.insert(division.object);
            for &(target, _) in &division.shares {
                if let TargetRef::Object(r) = target {
                    keep.insert(r.object);
                }
            }
        }
        for trigger in &view.trigger_order {
            keep.extend(trigger.about_object);
            if let StackItem::Ability { source, .. } = trigger.item {
                keep.insert(source);
            }
        }
        for object in view
            .stack
            .iter()
            .chain(&view.battlefield)
            .chain(view.command.iter().flatten())
            .chain(view.exile.iter().flatten())
            .chain(view.graveyards.iter().flatten())
            .chain(&view.looking_at)
            .chain(&view.library_tops)
            .chain(view.targeting.iter().map(|t| &t.source))
        {
            keep.extend(object.attached_to);
            keep.extend(
                object
                    .board_mana
                    .as_ref()
                    .and_then(|mana| mana.restricted_to),
            );
            keep.extend(&object.linked_exile);
            keep.extend(object.grants.iter().filter_map(|g| g.source));
            if let Some(StackItem::Ability { source, .. }) = object.stack_item {
                keep.insert(source);
            }
            for target in &object.targets {
                if let TargetRef::Object(r) = target {
                    keep.insert(r.object);
                }
            }
        }
        // A snapshot by itself need not be a reference. When it is, preserve
        // both its destination and the incarnation each referrer points at.
        for snapshot in view.target_objects.iter().chain(&view.damage_sources) {
            for &id in &snapshot.referenced_by {
                keep.insert(snapshot.source.object);
                context
                    .references
                    .entry(id)
                    .or_default()
                    .push(snapshot.source);
            }
        }
        context.pending(pending);
        context
    }

    fn pending(&mut self, pending: Option<&Pending>) {
        let keep = &mut self.singletons;
        match pending {
            // These are independently enumerated actions. The offered bit on
            // the state row must still agree for every member.
            Some(Pending::ChooseTargets { options, .. }) => self.targets.extend(options),
            Some(Pending::ChooseCastMode { object, .. }) => {
                keep.insert(*object);
            }
            Some(Pending::ChooseDamageSource { options, .. }) => {
                keep.extend(options.iter().map(|source| source.object));
            }
            Some(Pending::ChooseDamageEffect { options, .. }) => {
                keep.extend(options.iter().filter_map(|effect| effect.source));
            }
            Some(
                Pending::ChooseCards { options, .. }
                | Pending::LegendChoice { options, .. }
                | Pending::Arrange { cards: options, .. },
            ) => keep.extend(options),
            Some(Pending::Priority { legal, .. }) => {
                keep.extend(&legal.castable);
                keep.extend(&legal.suspendable);
                keep.extend(&legal.foretellable);
                keep.extend(&legal.payable);
                keep.extend(&legal.lands);
                keep.extend(&legal.mana_abilities);
                keep.extend(legal.abilities.iter().map(|&(source, _)| source));
                keep.extend(legal.granted_actions.iter().map(|a| a.source.object));
            }
            _ => {}
        }
    }

    fn equivalent(&self, a: &PublicObject, b: &PublicObject) -> bool {
        if a.stack_item.is_none()
            || a.stack_item != b.stack_item
            || self.singletons.contains(&a.id)
            || self.singletons.contains(&b.id)
            || self.targets.contains(&a.id) != self.targets.contains(&b.id)
            || self.references.get(&a.id) != self.references.get(&b.id)
        {
            return false;
        }
        // Compare the entire projection so new visible fields also distinguish
        // rows. Only the handle is carried separately in entity_group_members.
        let mut other = b.clone();
        other.id = a.id;
        a == &other
    }
}

pub(super) fn groups(view: &PlayerView, pending: Option<&Pending>) -> Vec<Range<usize>> {
    let context = Context::new(view, pending);
    let mut runs = Vec::new();
    let mut start = 0;
    for run in view.stack.chunk_by(|a, b| context.equivalent(a, b)) {
        runs.push(start..start + run.len());
        start += run.len();
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::groups;
    use baylee_client_core::test_support::{ViewBuilder, token};
    use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId, TargetRef};
    use baylee_engine::choice::{Pending, TargetPrompt};
    use baylee_view::{PlayerView, StackItem};

    fn ability(source: u32) -> StackItem {
        StackItem::Ability {
            source: ObjectId::new(source, 0),
            ability: None,
            text: None,
            rules: None,
            token: None,
        }
    }

    fn stack(size: u32) -> PlayerView {
        let rows = (0..size)
            .map(|slot| {
                let mut row = token(slot, 0, "Trigger", 0, 0);
                row.stack_item = Some(ability(10_000));
                row
            })
            .collect();
        ViewBuilder::new(2).with_stack(rows).build()
    }

    #[test]
    fn stack_groups_preserve_the_top_and_every_incoming_reference() {
        let mut view = stack(10);
        assert_eq!(groups(&view, None), [0..9, 9..10]);
        let target = TargetRef::Object(DamageSourceRef {
            object: view.stack[2].id,
            version: 1,
        });
        view.stack[9].targets.push(target);
        view.stack[9].stack_item = Some(ability(5));
        assert_eq!(groups(&view, None), [0..2, 2..3, 3..5, 5..6, 6..9, 9..10]);
    }

    #[test]
    fn stack_groups_split_on_visible_differences_in_place() {
        let mut view = stack(10);
        view.stack[1].chosen_x = Some(2);
        view.stack[3].controller = PlayerId::new(1);
        view.stack[5]
            .targets
            .push(TargetRef::Player(PlayerId::new(1)));
        view.stack[7].stack_item = Some(ability(10_001));
        assert!(groups(&view, None).iter().all(|run| run.len() == 1));
    }

    #[test]
    fn stack_groups_separate_offered_and_unoffered_copies() {
        let mut view = stack(8);
        for object in &mut view.stack {
            object.stack_item = Some(StackItem::Spell);
        }
        let pending = Pending::ChooseTargets {
            player: view.seat,
            options: view.stack[2..5].iter().map(|o| o.id).collect(),
            player_options: vec![],
            min: 1,
            max: 1,
            reason: TargetPrompt::Targets,
        };
        assert_eq!(groups(&view, Some(&pending)), [0..2, 2..5, 5..7, 7..8]);
    }

    #[cfg(feature = "onnx")]
    #[test]
    fn stack_groups_reject_an_overfull_board_before_losing_the_top() {
        use super::super::{MAX_ENTITIES, encode_stack7};

        let mut view = stack(u32::try_from(MAX_ENTITIES).unwrap());
        for (i, object) in view.stack.iter_mut().enumerate() {
            object.chosen_x = Some(u32::try_from(i).unwrap());
        }
        view.battlefield.push(token(10_000, 0, "Source", 1, 1));
        assert!(encode_stack7(&view, None, None, &[]).is_err());
    }
}
