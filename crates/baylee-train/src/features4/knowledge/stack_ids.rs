//! The history vector is serialized in first-seen order. Only the index of
//! the current stack may be sorted, and it lives for one observation.

use super::{MAX_SEATS, PublicObject, SeatKnowledge4, StackItem, pack_object_id};

const INDEX_FROM: usize = 256;

impl SeatKnowledge4 {
    pub(super) fn observe_stack(&mut self, stack: &[PublicObject]) {
        if stack.len() < INDEX_FROM {
            self.observe_small_stack(stack);
            return;
        }

        // Index only this view, even if the game has a very long history.
        // Sorting by position within each ID keeps the first object's metadata.
        let mut index: Vec<_> = stack
            .iter()
            .enumerate()
            .map(|(pos, obj)| (pack_object_id(obj.id), pos))
            .collect();
        index.sort_unstable();
        index.dedup_by_key(|entry| entry.0);
        let mut first = vec![false; stack.len()];
        for &(_, pos) in &index {
            first[pos] = true;
        }
        for id in &self.seen_stack_ids {
            if let Ok(i) = index.binary_search_by_key(id, |entry| entry.0) {
                first[index[i].1] = false;
            }
        }
        for (obj, new) in stack.iter().zip(first) {
            self.record_stack_object(obj, pack_object_id(obj.id), new);
        }
    }

    fn observe_small_stack(&mut self, stack: &[PublicObject]) {
        for obj in stack {
            let id = pack_object_id(obj.id);
            self.record_stack_object(obj, id, !self.seen_stack_ids.contains(&id));
        }
    }

    fn record_stack_object(&mut self, obj: &PublicObject, id: u64, new: bool) {
        if new {
            self.seen_stack_ids.push(id);
            if matches!(obj.stack_item, Some(StackItem::Spell)) {
                let seat = (obj.controller.get() as usize).min(MAX_SEATS - 1);
                let history = &mut self.seat_history[seat];
                history.spells_cast_total = history.spells_cast_total.saturating_add(1);
                history.spells_cast_this_turn = history.spells_cast_this_turn.saturating_add(1);
            }
        }
        // Even a previously counted object may have reappeared in memory.
        self.known_cards.remove(&(obj.owner.get(), id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features4::{KnownCardMemory4, SeatHistoryStats4};
    use baylee_client_core::test_support::token;
    use baylee_core::ids::{ObjectId, PlayerId};
    use std::{hint::black_box, time::Instant};

    fn stack(size: u32) -> Vec<PublicObject> {
        (0..size)
            .map(|i| {
                let mut obj = token(
                    (73 * i + 17) % size,
                    u8::from(i.is_multiple_of(2)),
                    "",
                    1,
                    1,
                );
                obj.stack_item = Some(StackItem::Spell);
                obj
            })
            .collect()
    }

    #[test]
    fn stack_ids_preserve_first_occurrence_and_serialized_history() {
        for size in [8, 127, 128, 255, 256, 512, 2000, 5000] {
            let mut objects = stack(size);
            let first = objects[0].id;
            objects[0].stack_item = None;
            objects[1].id = first;
            objects[2].id = ObjectId::new(first.slot(), 1);
            let mut old = SeatKnowledge4::empty(PlayerId::new(0), 2);
            old.seen_stack_ids.push(pack_object_id(objects[3].id));
            let mut new = old.clone();
            for _ in 0..2 {
                for knowledge in [&mut old, &mut new] {
                    knowledge.known_cards.insert(
                        (objects[1].owner.get(), pack_object_id(first)),
                        KnownCardMemory4 {
                            owner_seat: objects[1].owner.get(),
                            card_index: 0,
                            last_seen_turn: 1,
                            origin_zone: 1,
                        },
                    );
                }
                old.observe_small_stack(&objects);
                new.observe_stack(&objects);
                assert_eq!(new.seen_stack_ids.len(), objects.len() - 1);
                assert_eq!(new.seen_stack_ids[1], pack_object_id(first));
                assert_eq!(new.seen_stack_ids[2], pack_object_id(objects[2].id));
                assert_eq!(
                    new.seat_history
                        .iter()
                        .map(|h| u32::from(h.spells_cast_total))
                        .sum::<u32>(),
                    size - 3
                );
                assert!(new.known_cards.is_empty());
                assert_eq!(
                    serde_json::to_vec(&old).unwrap(),
                    serde_json::to_vec(&new).unwrap()
                );
            }
        }
    }

    #[test]
    #[ignore = "release timing comparison, run with --ignored --nocapture"]
    fn stack_ids_bench_two_passes() {
        for size in [8, 128, 512, 2000, 5000] {
            let objects = stack(size);
            let rounds = 200_000 / size;
            let measure = |observe: fn(&mut SeatKnowledge4, &[PublicObject])| {
                let mut knowledge = SeatKnowledge4::empty(PlayerId::new(0), 2);
                let start = Instant::now();
                for _ in 0..rounds {
                    knowledge.seen_stack_ids.clear();
                    knowledge.seat_history.fill(SeatHistoryStats4::default());
                    observe(&mut knowledge, black_box(&objects));
                    observe(&mut knowledge, black_box(&objects));
                    black_box(&knowledge);
                }
                (start.elapsed() / rounds, knowledge)
            };
            let (before, old) = measure(SeatKnowledge4::observe_small_stack);
            let (after, new) = measure(SeatKnowledge4::observe_stack);
            assert_eq!(old, new);
            eprintln!("stack_ids size={size} two passes linear={before:?} indexed={after:?}");
        }
    }
}
