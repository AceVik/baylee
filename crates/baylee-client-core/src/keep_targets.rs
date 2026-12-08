//! "Keep all remaining" on a copy's new-targets questions (report 10).
//!
//! A copy of a spell with ten targets asks, target by target, whether to
//! change each (CR 707.10c), and moving one onto an object another target
//! already holds makes that one a question that must be answered with a new
//! target. Correct, and ten questions long. This is the shortcut a player
//! approves on one of them: keep this target and every later one of the same
//! run, answering each with the empty answer the engine's own prompt offers
//! (`min` 0 keeps the target). A question that may not be kept (`min` above
//! 0) is never answered here: it waits for the player, and the run goes on
//! keeping after it. Nothing here decides a rule; it answers only what the
//! `Pending` says may be answered so.
//!
//! "Keep for all copies" (owner's QA 06.12.2026, #25) is the same run one
//! size up: a storm trigger makes its copies one at a time and each asks
//! about its own targets, so Brain Freeze after seven spells asked "keep
//! current target" seven times, one target each, and no copy's run was ever
//! longer than one. A batch run keeps every target of every copy the same
//! resolution makes, and nothing else: the copies stand one on another over
//! the trigger making them, with the question's source the spell they copy
//! (`PlayerView::targeting`), and a question is the batch's only while the
//! stack is that same stack with copies added on top ([`Batch::place`]). The
//! first question it is not, a priority round included, ends it, and so does
//! the player choosing a target themselves: a question of the batch that
//! must change is left to them and ends the batch once they have answered
//! it, and the driver drops it as soon as they pick a target anywhere
//! ([`KeepTargets::is_batch`]). The engine still asks copy by copy, so a
//! game's record is the same answers it would have had from the player.

use baylee_core::ids::ObjectId;
use baylee_engine::choice::{Pending, PlayerAction, TargetPrompt};
use baylee_view::{PlayerView, StackItem};

/// One approved run of new-target questions: the rest of one copy's
/// targets, or every copy of one batch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeepTargets {
    turn: u32,
    of: u32,
    next: u32,
    sent_at: Option<u64>,
    /// Every copy of one batch rather than one copy's targets (#25).
    batch: Option<Batch>,
}

/// Where an approved batch of copies stands on the stack.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Batch {
    /// The question's source ([`PlayerView::targeting`]): the spell its own
    /// trigger is copying (storm's, replicate's).
    source: ObjectId,
    /// The stack under the copies when the run was approved, bottom first.
    below: Vec<ObjectId>,
    /// The copies asked about since, oldest first: the top of the stack at
    /// each of their questions.
    copies: Vec<ObjectId>,
    /// The question (by `view.seq`) the batch left to the player because it
    /// must change. Whatever the player chose there, the batch is theirs
    /// from then on: any later question is not the batch's.
    held_at: Option<u64>,
}

/// Where a question stands against an approved batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    /// About the copy the last question was about: a later target of it.
    Same,
    /// About a new copy, put on the stack directly over the last.
    Next,
}

impl Batch {
    /// Whether the question `view` asks belongs to this batch, and where.
    /// Its source must be the batch's, and the stack the one the batch was
    /// approved over with copies added on top: one copy resolved, another
    /// object put on the stack, or another trigger making copies over a
    /// stack that has moved, and the question is not the batch's.
    fn place(&self, view: &PlayerView) -> Option<Place> {
        if view.targeting.as_ref().map(|t| t.source.id) != Some(self.source)
            || self.held_at.is_some_and(|held| held != view.seq)
        {
            return None;
        }
        let stack: Vec<ObjectId> = view.stack.iter().map(|o| o.id).collect();
        let above = stack.strip_prefix(self.below.as_slice())?;
        if above == self.copies.as_slice() {
            Some(Place::Same)
        } else if above.len() == self.copies.len() + 1 && above.starts_with(&self.copies) {
            Some(Place::Next)
        } else {
            None
        }
    }
}

/// Whether the top of the stack is a copy that a trigger of the question's
/// source is making: under it only more copies of that source's card, and
/// under those an ability of the source itself (storm, replicate, casualty).
/// Not a "choose new targets" spell or ability, which asks about something
/// already on the stack while it is the one resolving, and not a single copy
/// a spell makes of another spell (Twincast), which has no batch to keep.
fn copy_of_its_own_trigger(view: &PlayerView) -> bool {
    let Some(source) = view.targeting.as_ref().map(|t| &t.source) else {
        return false;
    };
    let Some(card) = source.rules.map(|rules| rules.card) else {
        return false;
    };
    let mut copies = 0_usize;
    for object in view.stack.iter().rev() {
        match object.stack_item {
            Some(StackItem::Ability { source: from, .. }) if from == source.id => {
                return copies > 0;
            }
            Some(StackItem::Spell)
                if object.id != source.id && object.rules.is_some_and(|r| r.card == card) =>
            {
                copies += 1;
            }
            _ => return false,
        }
    }
    false
}

/// The run a `Pending` is part of: `(index, of, min)` of a new-target
/// question this seat answers, for itself or for the player it controls
/// (CR 724.5; [`crate::decision::resource_player`]).
fn retarget(view: &PlayerView, pending: &Pending) -> Option<(u32, u32, u32)> {
    match pending {
        Pending::ChooseTargets {
            player,
            min,
            reason: TargetPrompt::Retarget { index, of, .. },
            ..
        } if *player == crate::decision::resource_player(view) => Some((*index, *of, *min)),
        _ => None,
    }
}

impl KeepTargets {
    /// Whether "keep all remaining" may be offered on this question: one of
    /// this seat's new-target questions that may be kept, with more after it.
    #[must_use]
    pub fn offered(view: &PlayerView, pending: &Pending) -> Option<u32> {
        let (index, of, min) = retarget(view, pending)?;
        (min == 0 && index + 1 < of).then(|| of - index)
    }

    /// Approves this question and the rest of its run.
    #[must_use]
    pub fn begin(view: &PlayerView, pending: &Pending) -> Option<Self> {
        Self::offered(view, pending)?;
        let (index, of, _) = retarget(view, pending)?;
        Some(Self {
            turn: view.turn,
            of,
            next: index,
            sent_at: None,
            batch: None,
        })
    }

    /// Whether "keep for all copies" may be offered on this question (#25):
    /// one of this seat's new-target questions that may be kept, about a
    /// copy a trigger of the copied spell is making, so that more of the
    /// same may follow. How many is the engine's to know; the view does not
    /// say, so the button names no number.
    #[must_use]
    pub fn offered_for_copies(view: &PlayerView, pending: &Pending) -> bool {
        retarget(view, pending).is_some_and(|(_, _, min)| min == 0) && copy_of_its_own_trigger(view)
    }

    /// Approves this question and every later one of its batch: the rest of
    /// this copy's targets and every target of the copies after it.
    #[must_use]
    pub fn begin_copies(view: &PlayerView, pending: &Pending) -> Option<Self> {
        if !Self::offered_for_copies(view, pending) {
            return None;
        }
        let (index, of, _) = retarget(view, pending)?;
        let source = view.targeting.as_ref()?.source.id;
        let stack: Vec<ObjectId> = view.stack.iter().map(|o| o.id).collect();
        let (top, below) = stack.split_last()?;
        Some(Self {
            turn: view.turn,
            of,
            next: index,
            sent_at: None,
            batch: Some(Batch {
                source,
                below: below.to_vec(),
                copies: vec![*top],
                held_at: None,
            }),
        })
    }

    /// Whether this run keeps a whole batch of copies, which the player
    /// undoes by choosing a target themselves (the driver asks).
    #[must_use]
    pub const fn is_batch(&self) -> bool {
        self.batch.is_some()
    }

    /// Whether this question still belongs to the approved run: the same
    /// turn and size, at or after the target it was approved on; for a
    /// batch, the same turn, about the copy of the last question at or after
    /// its target or about the next copy over it ([`Batch::place`]). A
    /// question of the run that may not be kept belongs to it too; it is
    /// only not answered here.
    #[must_use]
    pub fn accepts(&self, view: &PlayerView, pending: &Pending) -> bool {
        retarget(view, pending).is_some_and(|(index, of, _)| {
            let later = index >= self.next
                || (self.sent_at == Some(view.seq) && index.saturating_add(1) == self.next);
            view.turn == self.turn
                && match &self.batch {
                    None => of == self.of && later,
                    Some(batch) => match batch.place(view) {
                        Some(Place::Same) => later,
                        Some(Place::Next) => true,
                        None => false,
                    },
                }
        })
    }

    /// The empty answer that keeps this target, once per question, and
    /// nothing for a question the player has to answer.
    pub fn answer(&mut self, view: &PlayerView, pending: &Pending) -> Option<PlayerAction> {
        if self.sent_at == Some(view.seq) || !self.accepts(view, pending) {
            return None;
        }
        let (index, _, min) = retarget(view, pending)?;
        if min > 0 {
            if let Some(batch) = self.batch.as_mut() {
                batch.held_at = Some(view.seq);
            }
            return None;
        }
        if let Some(batch) = self.batch.as_mut()
            && batch.place(view) == Some(Place::Next)
        {
            batch.copies.push(view.stack.last()?.id);
        }
        self.sent_at = Some(view.seq);
        self.next = index.saturating_add(1);
        Some(PlayerAction::ChooseTargets {
            objects: Vec::new(),
            players: Vec::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::ViewBuilder;
    use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId, TargetRef};

    fn current() -> TargetRef {
        TargetRef::Object(DamageSourceRef {
            object: ObjectId::new(9, 0),
            version: 1,
        })
    }

    /// A new-target question for `player`: target `index` of `of`.
    fn question(player: u8, min: u32, index: u32, of: u32) -> Pending {
        Pending::ChooseTargets {
            player: PlayerId::new(player),
            options: vec![ObjectId::new(9, 0)],
            player_options: Vec::new(),
            min,
            max: 1,
            reason: TargetPrompt::Retarget {
                current: current(),
                index,
                of,
            },
        }
    }

    fn keep() -> PlayerAction {
        PlayerAction::ChooseTargets {
            objects: Vec::new(),
            players: Vec::new(),
        }
    }

    /// The shortcut is for a question that may be kept with more to come:
    /// offering it on the last target, on a must-change question, on another
    /// seat's question or on a plain target prompt would promise a run that
    /// does not exist or answer for someone else.
    #[test]
    fn keep_all_is_offered_only_where_the_question_may_be_kept_and_more_follow() {
        let view = ViewBuilder::new(2).build();
        assert_eq!(
            KeepTargets::offered(&view, &question(0, 0, 0, 3)),
            Some(3),
            "the first of three may be kept and two follow: three left"
        );
        assert_eq!(
            KeepTargets::offered(&view, &question(0, 0, 1, 3)),
            Some(2),
            "the middle of three: this one and the last"
        );
        assert_eq!(
            KeepTargets::offered(&view, &question(0, 0, 2, 3)),
            None,
            "the last target has nothing after it to keep"
        );
        assert_eq!(
            KeepTargets::offered(&view, &question(0, 0, 0, 1)),
            None,
            "a copy with one target has no run"
        );
        assert_eq!(
            KeepTargets::offered(&view, &question(0, 1, 0, 3)),
            None,
            "a question that must be changed cannot be kept"
        );
        assert_eq!(
            KeepTargets::offered(&view, &question(1, 0, 0, 3)),
            None,
            "another seat's question is not this seat's to shortcut"
        );
        let plain = Pending::ChooseTargets {
            player: view.seat,
            options: vec![ObjectId::new(9, 0)],
            player_options: Vec::new(),
            min: 0,
            max: 1,
            reason: TargetPrompt::Targets,
        };
        assert_eq!(
            KeepTargets::offered(&view, &plain),
            None,
            "an ordinary target choice is not a copy's retargeting"
        );
        assert!(
            KeepTargets::begin(&view, &question(0, 0, 2, 3)).is_none(),
            "begin approves nothing where nothing is offered"
        );
    }

    /// The run keeps 0 and 1, leaves the must-change question at 2 to the
    /// player without ending, and keeps 3 once the player has answered.
    #[test]
    fn a_run_keeps_what_may_be_kept_and_waits_at_what_must_change() {
        let mut view = ViewBuilder::new(2).build();
        let mut run = KeepTargets::begin(&view, &question(0, 0, 0, 4)).expect("offered at 0 of 4");
        assert_eq!(run.answer(&view, &question(0, 0, 0, 4)), Some(keep()));
        view.seq += 1;
        assert_eq!(run.answer(&view, &question(0, 0, 1, 4)), Some(keep()));
        view.seq += 1;
        let must = question(0, 1, 2, 4);
        assert!(
            run.accepts(&view, &must),
            "a must-change question belongs to the run"
        );
        assert_eq!(
            run.answer(&view, &must),
            None,
            "a question that may not be kept is never answered here"
        );
        assert!(
            run.accepts(&view, &must),
            "and the run stays approved while the player answers it"
        );
        view.seq += 1;
        assert_eq!(
            run.answer(&view, &question(0, 0, 3, 4)),
            Some(keep()),
            "the question after the player's own answer is kept again"
        );
    }

    /// One answer per question (`view.seq`): the driver runs every frame and
    /// the same question comes back until the engine has heard the answer.
    #[test]
    fn a_question_is_answered_once_however_often_it_is_asked() {
        let mut view = ViewBuilder::new(2).build();
        let mut run = KeepTargets::begin(&view, &question(0, 0, 0, 3)).unwrap();
        let q = question(0, 0, 0, 3);
        assert_eq!(run.answer(&view, &q), Some(keep()));
        assert_eq!(run.answer(&view, &q), None, "no duplicate send for one seq");
        assert!(
            run.accepts(&view, &q),
            "the question just answered still belongs to the run"
        );
        view.seq += 1;
        assert_eq!(
            run.answer(&view, &question(0, 0, 1, 3)),
            Some(keep()),
            "the next question has its own seq and is answered"
        );
        assert_eq!(
            run.answer(&view, &question(0, 0, 1, 3)),
            None,
            "and only once"
        );
    }

    /// A run belongs to one copy on one turn; a standing instruction that
    /// outlived it would answer a different spell's questions unasked.
    #[test]
    fn a_new_turn_or_another_copy_does_not_continue_the_run() {
        let mut view = ViewBuilder::new(2).build();
        let run = KeepTargets::begin(&view, &question(0, 0, 1, 3)).unwrap();
        assert!(run.accepts(&view, &question(0, 0, 1, 3)));
        assert!(
            !run.accepts(&view, &question(0, 0, 1, 5)),
            "a copy with another number of targets is another run"
        );
        assert!(
            !run.accepts(&view, &question(0, 0, 0, 3)),
            "an earlier target is not part of the run (it never starts over)"
        );
        assert!(
            !run.accepts(&view, &question(1, 0, 1, 3)),
            "another seat's question is not accepted"
        );
        view.turn += 1;
        assert!(
            !run.accepts(&view, &question(0, 0, 1, 3)),
            "a new turn ends the run"
        );
        let mut run = run;
        assert_eq!(
            run.answer(&view, &question(0, 0, 1, 3)),
            None,
            "and answers nothing"
        );
    }

    /// Mindslaver (CR 724.5): the controlled player's copy asks the
    /// controlled player, and this seat answers for it, so the shortcut is
    /// offered and kept on that player's questions and not on its own.
    #[test]
    fn a_controlled_players_retargeting_is_this_seats_to_keep() {
        let mut view = ViewBuilder::new(2).controlling(1, vec![]).build();
        assert_eq!(KeepTargets::offered(&view, &question(1, 0, 0, 3)), Some(3));
        assert_eq!(
            KeepTargets::offered(&view, &question(0, 0, 0, 3)),
            None,
            "this seat's own question is not the one being asked"
        );
        let mut run = KeepTargets::begin(&view, &question(1, 0, 0, 3)).expect("offered");
        assert_eq!(run.answer(&view, &question(1, 0, 0, 3)), Some(keep()));
        view.decision_player = None;
        view.controlled_hands.clear();
        view.seq += 1;
        assert!(
            !run.accepts(&view, &question(1, 0, 1, 3)),
            "control ended: the player answers its own questions again"
        );
    }

    /// Brain Freeze #10, the card every copy shares the rules of.
    fn freeze_card() -> baylee_view::RulesFace {
        baylee_view::RulesFace {
            card: baylee_core::ids::CardIndex::new(77),
            face: 0,
        }
    }

    /// A spell on the stack with Brain Freeze's rules: the original at slot
    /// 10, a copy anywhere else.
    fn freeze(slot: u32) -> baylee_view::PublicObject {
        let mut spell = crate::test_support::token(slot, 0, "Brain Freeze", 0, 0);
        spell.rules = Some(freeze_card());
        spell.stack_item = Some(StackItem::Spell);
        spell
    }

    /// An ability of `source` on the stack: its storm trigger.
    fn trigger(slot: u32, source: u32) -> baylee_view::PublicObject {
        let mut ability = crate::test_support::token(slot, 0, "Brain Freeze", 0, 0);
        ability.stack_item = Some(StackItem::Ability {
            source: ObjectId::new(source, 0),
            ability: None,
            text: None,
            rules: None,
            token: None,
        });
        ability
    }

    /// Seat 0's view while a copy is asked about: `stack` bottom first, the
    /// question's source `source`, at `seq`.
    fn storming(stack: Vec<baylee_view::PublicObject>, source: u32, seq: u64) -> PlayerView {
        let mut view = ViewBuilder::new(2).build();
        view.targeting = Some(baylee_view::TargetingContext {
            source: freeze(source),
            text: None,
            whole_spell: true,
            second: false,
            batch_count: 0,
            side: None,
        });
        view.stack = stack;
        view.seq = seq;
        view
    }

    /// The first copy of a storm: Brain Freeze #10, its storm trigger #11,
    /// the copy #12 on top.
    fn first_copy(seq: u64) -> PlayerView {
        storming(vec![freeze(10), trigger(11, 10), freeze(12)], 10, seq)
    }

    /// #25: offered on a copy that a trigger of the copied spell is making,
    /// where it may be kept; not where the question must change, not on a
    /// spell changing another's targets as it resolves (the top is the
    /// question's own source), not on a single copy another spell makes
    /// (Twincast's copy lies on Twincast, not on a trigger of the copied
    /// spell), and not on another seat's question.
    #[test]
    fn keep_for_all_copies_is_offered_on_a_copy_its_spells_own_trigger_makes() {
        let view = first_copy(1);
        assert!(KeepTargets::offered_for_copies(
            &view,
            &question(0, 0, 0, 1)
        ));
        assert!(
            !KeepTargets::offered_for_copies(&view, &question(0, 1, 0, 1)),
            "a question that must change cannot be kept"
        );
        assert!(
            !KeepTargets::offered_for_copies(&view, &question(1, 0, 0, 1)),
            "another seat's question"
        );
        let redirect = storming(vec![freeze(20), freeze(10)], 10, 1);
        assert!(
            !KeepTargets::offered_for_copies(&redirect, &question(0, 0, 0, 1)),
            "the top is the question's own source: nothing is being copied"
        );
        let mut twincast = storming(vec![freeze(20), freeze(21), freeze(22)], 21, 1);
        twincast.stack[1].rules = None;
        assert!(
            !KeepTargets::offered_for_copies(&twincast, &question(0, 0, 0, 1)),
            "a copy lying on the spell that copies it is no batch"
        );
        let mut unexplained = first_copy(1);
        unexplained.targeting = None;
        assert!(
            !KeepTargets::offered_for_copies(&unexplained, &question(0, 0, 0, 1)),
            "without the question's source nothing says what is copied"
        );
        assert!(
            KeepTargets::begin_copies(&view, &question(0, 1, 0, 1)).is_none(),
            "begin approves nothing where nothing is offered"
        );
    }

    /// The batch keeps copy after copy, each once, and ends with the storm:
    /// a copy that resolved (the stack moved) or another question is not
    /// the batch's.
    #[test]
    fn a_batch_keeps_every_copy_of_its_storm_and_ends_with_it() {
        let q = question(0, 0, 0, 1);
        let mut run = KeepTargets::begin_copies(&first_copy(1), &q).expect("offered");
        assert!(run.is_batch());
        assert_eq!(run.answer(&first_copy(1), &q), Some(keep()));
        assert_eq!(run.answer(&first_copy(1), &q), None, "once per question");
        assert!(
            run.accepts(&first_copy(1), &q),
            "the question just answered is still the batch's"
        );
        let second = storming(
            vec![freeze(10), trigger(11, 10), freeze(12), freeze(13)],
            10,
            2,
        );
        assert_eq!(run.answer(&second, &q), Some(keep()), "the second copy");
        assert_eq!(run.answer(&second, &q), None, "once per question");
        let third = storming(
            vec![
                freeze(10),
                trigger(11, 10),
                freeze(12),
                freeze(13),
                freeze(14),
            ],
            10,
            3,
        );
        assert_eq!(run.answer(&third, &q), Some(keep()), "the third copy");
        let mut after = third.clone();
        after.seq = 4;
        let priority = Pending::Priority {
            player: PlayerId::new(0),
            legal: Box::default(),
        };
        assert!(
            !run.accepts(&after, &priority),
            "a priority round is the end of the batch"
        );
        let resolved = storming(
            vec![freeze(10), trigger(11, 10), freeze(12), freeze(13)],
            10,
            5,
        );
        assert!(
            !run.accepts(&resolved, &q),
            "a stack a copy has left is not the batch's"
        );
    }

    /// Never another batch's question, nor another source's, nor one the
    /// stack moved under: Brain Freeze's second storm instance resolves over
    /// a stack its first batch has left; a different spell's copy asks with
    /// another source; a new turn ends it.
    #[test]
    fn a_batch_never_answers_another_batchs_question() {
        let q = question(0, 0, 0, 1);
        // Two storm triggers #11 and #15; #15 resolves first.
        let first = storming(
            vec![freeze(10), trigger(11, 10), trigger(15, 10), freeze(16)],
            10,
            1,
        );
        let mut run = KeepTargets::begin_copies(&first, &q).expect("offered");
        assert_eq!(run.answer(&first, &q), Some(keep()));
        let other_batch = storming(vec![freeze(10), trigger(11, 10), freeze(20)], 10, 2);
        assert!(
            KeepTargets::offered_for_copies(&other_batch, &q),
            "it is a batch of its own"
        );
        assert!(
            !run.accepts(&other_batch, &q),
            "the second trigger's copies are not the first's batch"
        );
        let mut other_source = storming(
            vec![
                freeze(10),
                trigger(11, 10),
                trigger(15, 10),
                freeze(16),
                freeze(17),
            ],
            10,
            3,
        );
        other_source.targeting.as_mut().expect("a source").source.id = ObjectId::new(30, 0);
        assert!(!run.accepts(&other_source, &q), "another source's question");
        let mut next_turn = storming(
            vec![
                freeze(10),
                trigger(11, 10),
                trigger(15, 10),
                freeze(16),
                freeze(17),
            ],
            10,
            4,
        );
        next_turn.turn += 1;
        assert!(!run.accepts(&next_turn, &q), "a new turn");
    }

    /// A copy with two targets: every target of every copy is kept, and a
    /// target of the batch that must change waits for the player.
    #[test]
    fn a_batch_keeps_every_target_of_every_copy_and_waits_at_a_must_change_one() {
        let mut run =
            KeepTargets::begin_copies(&first_copy(1), &question(0, 0, 0, 2)).expect("offered");
        assert_eq!(
            run.answer(&first_copy(1), &question(0, 0, 0, 2)),
            Some(keep())
        );
        assert_eq!(
            run.answer(&first_copy(2), &question(0, 0, 1, 2)),
            Some(keep()),
            "the copy's second target"
        );
        let second = |seq| {
            storming(
                vec![freeze(10), trigger(11, 10), freeze(12), freeze(13)],
                10,
                seq,
            )
        };
        assert_eq!(
            run.answer(&second(3), &question(0, 0, 0, 2)),
            Some(keep()),
            "the next copy's first target"
        );
        let must = question(0, 1, 1, 2);
        assert!(
            run.accepts(&second(4), &must),
            "a must-change target is the batch's"
        );
        assert_eq!(
            run.answer(&second(4), &must),
            None,
            "and is the player's to answer"
        );
        assert!(
            run.accepts(&second(4), &must),
            "the batch waits while the player answers it"
        );
        let third = storming(
            vec![
                freeze(10),
                trigger(11, 10),
                freeze(12),
                freeze(13),
                freeze(14),
            ],
            10,
            5,
        );
        assert!(
            !run.accepts(&third, &question(0, 0, 0, 2)),
            "the player chose a new target: the copies after it are theirs"
        );
    }
}
