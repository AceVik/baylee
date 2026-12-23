//! Several equal questions drafted as one.
//!
//! A card that watches Allies enter asks its one target once per Ally: four
//! questions with the same source, the same sentence and the same options.
//! The player answers them as one draft here, one pick for each trigger that
//! waits, and [`Interaction::confirm`] still builds the answer to the question
//! that stands: the first pick. The rest ([`Interaction::rest_of_series`]) is
//! for the questions that follow, each of them checked again when it comes
//! (`recall::run`).

use super::{Interaction, Mode, Pending, Pick, SelectionOutcome};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_engine::choice::TargetPrompt;

/// What the draft holds beyond this one question.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Series {
    /// How many equal questions wait, the one that stands included.
    pub waiting: usize,
    /// Whether a target may be picked again: hits on one player add up,
    /// where one artifact is destroyed only once.
    pub repeat: bool,
}

/// What the client itself did with a question, kept while the same question
/// is asked again.
#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Marks {
    pub(super) series: Option<Series>,
    prepared: bool,
    pub(super) suggested: bool,
}

/// Whether both ask for the same targets for the same reason. A run's next
/// question is the same by this measure too, so a caller also asks whether
/// the first was answered.
pub(super) fn same_targets_question(a: &Pending, b: &Pending) -> bool {
    match (a, b) {
        (
            Pending::ChooseTargets {
                player: asked,
                options: cards,
                player_options: seats,
                min: least,
                max: most,
                reason: why,
            },
            Pending::ChooseTargets {
                player,
                options,
                player_options,
                min,
                max,
                reason,
            },
        ) => {
            (asked, cards, seats) == (player, options, player_options)
                && (least, most, why) == (min, max, reason)
        }
        (
            Pending::YesNo {
                player: asked,
                prompt: why,
                source: from,
            },
            Pending::YesNo {
                player,
                prompt,
                source,
            },
        ) => (asked, why, from) == (player, prompt, source),
        _ => false,
    }
}

impl Interaction {
    /// Whether this asks for one target at most, chosen for a spell or an
    /// ability and not changed on one: what a series is made of.
    #[must_use]
    pub fn asks_one_target(&self) -> bool {
        self.is_mine()
            && matches!(
                self.pending,
                Pending::ChooseTargets {
                    max: 1,
                    reason: TargetPrompt::Targets,
                    ..
                }
            )
    }

    /// Opens the draft for `series.waiting` equal questions. Refused for any
    /// question that takes more than one target of its own.
    pub fn open_series(&mut self, series: Series) -> bool {
        if series.waiting < 2 || !self.asks_one_target() || self.marks.series.is_some() {
            return false;
        }
        let Mode::Objects { max, .. } = &mut self.mode else {
            return false;
        };
        *max = series.waiting;
        self.marks.series = Some(series);
        true
    }

    /// The series this draft answers, if it is one.
    #[must_use]
    pub const fn series(&self) -> Option<Series> {
        self.marks.series
    }

    /// The picks for the questions after this one, in the order they were
    /// made.
    #[must_use]
    pub fn rest_of_series(&self) -> &[Pick] {
        match self.marks.series {
            Some(_) => self.picks.get(1..).unwrap_or_default(),
            None => &[],
        }
    }

    /// How often `pick` stands in the draft.
    #[must_use]
    pub fn times_picked(&self, pick: Pick) -> usize {
        self.picks.iter().filter(|p| **p == pick).count()
    }

    /// The one target every pick names, where they all name the same.
    #[must_use]
    pub fn only_pick(&self) -> Option<Pick> {
        let first = *self.picks.first()?;
        self.picks.iter().all(|p| *p == first).then_some(first)
    }

    /// Picks `pick` for every question of the series that has none yet.
    /// One gesture, so one undo takes the whole of it back.
    pub fn fill_series(&mut self, pick: Pick) -> bool {
        let Some(series) = self.marks.series else {
            return false;
        };
        if !self.offers_pick(pick) || (self.picks.len() >= series.waiting && !self.marks.suggested)
        {
            return false;
        }
        self.edit(|i| {
            i.marks_touched();
            i.picks.resize(series.waiting, pick);
        });
        true
    }

    /// Lays a suggested answer out: picked, and not sent by the pick alone
    /// ([`Self::is_suggested`]). In a series it stands for every question.
    /// Not an edit of the player's: there is nothing to undo.
    pub fn suggest(&mut self, pick: Pick) -> bool {
        if !self.asks_one_target() || !self.picks.is_empty() || !self.offers_pick(pick) {
            return false;
        }
        let times = self.marks.series.map_or(1, |s| s.waiting);
        self.picks = vec![pick; times];
        self.marks.suggested = true;
        true
    }

    /// Whether the picks are the client's suggestion, untouched so far.
    #[must_use]
    pub const fn is_suggested(&self) -> bool {
        self.marks.suggested
    }

    /// Whether the client has seen to this question ([`Self::set_prepared`]).
    /// The same question asked again keeps it, the next one does not.
    #[must_use]
    pub const fn is_prepared(&self) -> bool {
        self.marks.prepared
    }

    /// Marks the question as seen to.
    pub const fn set_prepared(&mut self) {
        self.marks.prepared = true;
    }

    /// Whether the question offers this target.
    #[must_use]
    pub fn offers_pick(&self, pick: Pick) -> bool {
        match &self.pending {
            Pending::ChooseTargets {
                options,
                player_options,
                ..
            } => match pick {
                Pick::Object(id) => options.contains(&id),
                Pick::Seat(player) => player_options.contains(&player),
            },
            _ => false,
        }
    }

    /// A pick made by hand starts the player's own answer: what was only
    /// suggested makes room for it.
    pub(super) fn marks_touched(&mut self) {
        if std::mem::take(&mut self.marks.suggested) {
            self.picks.clear();
        }
    }

    /// The picks that answer the question that stands: all of them, or the
    /// first of a series.
    pub(super) fn answered_picks(&self) -> (Vec<ObjectId>, Vec<PlayerId>) {
        let take = match self.marks.series {
            Some(_) => 1,
            None => self.picks.len(),
        };
        let mut objects = Vec::new();
        let mut players = Vec::new();
        for pick in self.picks.iter().take(take) {
            match pick {
                Pick::Object(id) => objects.push(*id),
                Pick::Seat(player) => players.push(*player),
            }
        }
        (objects, players)
    }

    /// Whether a click on a picked target is a pick and not a step back.
    pub(super) fn takes_again(&self) -> bool {
        self.marks.suggested
            || self
                .marks
                .series
                .is_some_and(|s| s.repeat && self.picks.len() < s.waiting)
    }

    /// One more of a target that is picked already, where that means
    /// something and there is a trigger left for it.
    pub(super) fn pick_again(&mut self, pick: Pick) -> Option<SelectionOutcome> {
        let series = self.marks.series.filter(|s| s.repeat)?;
        if self.picks.len() >= series.waiting || !self.picks.contains(&pick) {
            return None;
        }
        self.picks.push(pick);
        Some(SelectionOutcome::Added)
    }

    /// Keeps the draft of a question that was asked again before it was
    /// answered: the host sends the question whole with every view, and a
    /// chat line in the middle of picking four targets took all of them.
    pub(super) fn keep_targets_of(&mut self, old: &Self) {
        if old.sent || old.seat != self.seat || !same_targets_question(&old.pending, &self.pending)
        {
            return;
        }
        self.marks = old.marks;
        if let (
            Mode::Objects { max, focus, .. },
            Mode::Objects {
                max: built,
                focus: aimed,
                ..
            },
        ) = (&mut self.mode, &old.mode)
        {
            *max = *built;
            *focus = *aimed;
            self.picks.clone_from(&old.picks);
            self.history = old.history.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_engine::choice::PlayerAction;

    const ME: PlayerId = PlayerId::new(0);
    const THEM: PlayerId = PlayerId::new(1);

    fn id(n: u32) -> ObjectId {
        ObjectId::new(n, 0)
    }

    fn question() -> Pending {
        Pending::ChooseTargets {
            player: ME,
            options: vec![id(1), id(2), id(3)],
            player_options: vec![ME, THEM],
            min: 0,
            max: 1,
            reason: TargetPrompt::Targets,
        }
    }

    fn series(waiting: usize, repeat: bool) -> Interaction {
        let mut i = Interaction::new(question(), ME);
        assert!(i.open_series(Series { waiting, repeat }));
        i
    }

    #[test]
    fn a_series_takes_one_target_after_another_and_answers_the_first() {
        let mut i = series(3, false);
        assert_eq!(i.toggle(id(2)), SelectionOutcome::Added);
        assert_eq!(i.toggle(id(1)), SelectionOutcome::Added);
        assert_eq!(i.pick_count(), 2);
        assert_eq!(
            i.confirm(),
            Some(PlayerAction::ChooseObjects {
                objects: vec![id(2)]
            }),
            "the question that stands takes one target"
        );
        assert_eq!(i.rest_of_series(), [Pick::Object(id(1))]);
        assert!(i.undo_last_edit());
        assert!(i.rest_of_series().is_empty());
        assert_eq!(i.pick_count(), 1);
    }

    /// Destroying an artifact twice is nothing; four hits on one player add up.
    #[test]
    fn a_second_click_adds_a_hit_only_where_hits_add_up() {
        let mut once = series(3, false);
        once.toggle(id(1));
        assert_eq!(once.toggle(id(1)), SelectionOutcome::Removed);

        let mut again = series(3, true);
        for _ in 0..3 {
            assert_eq!(again.toggle_player(THEM), SelectionOutcome::Added);
        }
        assert_eq!(again.times_picked(Pick::Seat(THEM)), 3);
        assert_eq!(
            again.toggle_player(THEM),
            SelectionOutcome::Removed,
            "with none left waiting, a click takes one back"
        );
        assert_eq!(again.only_pick(), Some(Pick::Seat(THEM)));
    }

    /// The same through a card on the table, which is a stack of one.
    #[test]
    fn a_card_clicked_twice_takes_two_hits_and_a_suggestion_becomes_one() {
        let mut i = series(3, true);
        assert_eq!(i.toggle_group(&[id(1)]), SelectionOutcome::Added);
        assert_eq!(i.toggle_group(&[id(1)]), SelectionOutcome::Added);
        assert_eq!(i.times_picked(Pick::Object(id(1))), 2);

        let mut i = series(3, true);
        assert!(i.suggest(Pick::Object(id(1))));
        assert_eq!(i.toggle_group(&[id(1)]), SelectionOutcome::Added);
        assert!(!i.is_suggested());
        assert_eq!(i.pick_count(), 1, "the player's own pick, and one of it");
    }

    #[test]
    fn filling_the_series_is_one_step_and_one_undo() {
        let mut i = series(4, true);
        i.toggle_player(ME);
        assert!(i.fill_series(Pick::Seat(THEM)));
        assert_eq!(i.pick_count(), 4);
        assert_eq!(i.times_picked(Pick::Seat(THEM)), 3);
        assert_eq!(i.only_pick(), None);
        assert!(!i.fill_series(Pick::Seat(THEM)), "it is full");
        assert!(i.undo_last_edit());
        assert_eq!(i.pick_count(), 1);
        assert!(!i.fill_series(Pick::Object(id(9))), "not offered");
    }

    #[test]
    fn only_a_question_for_one_target_is_drafted_as_a_series() {
        let mut two = Interaction::new(
            match question() {
                Pending::ChooseTargets {
                    player,
                    options,
                    player_options,
                    reason,
                    ..
                } => Pending::ChooseTargets {
                    player,
                    options,
                    player_options,
                    min: 1,
                    max: 2,
                    reason,
                },
                _ => unreachable!(),
            },
            ME,
        );
        assert!(!two.open_series(Series {
            waiting: 3,
            repeat: true
        }));
        let mut theirs = Interaction::new(question(), THEM);
        assert!(!theirs.open_series(Series {
            waiting: 3,
            repeat: true
        }));
        let mut one = Interaction::new(question(), ME);
        assert!(!one.open_series(Series {
            waiting: 1,
            repeat: true
        }));
    }

    #[test]
    fn a_suggestion_is_picked_for_all_and_a_touch_makes_it_the_players() {
        let mut i = series(2, true);
        assert!(i.suggest(Pick::Seat(THEM)));
        assert!(i.is_suggested());
        assert_eq!(i.pick_count(), 2);
        assert!(!i.can_undo(), "the player has done nothing yet");
        i.toggle(id(1));
        assert!(!i.is_suggested());
        assert_eq!(i.picks(), [Pick::Object(id(1))], "their own word only");

        let mut plain = Interaction::new(question(), ME);
        assert!(!plain.suggest(Pick::Object(id(7))), "it is not offered");
        assert!(plain.suggest(Pick::Object(id(3))));
        assert!(plain.can_confirm());
    }

    /// The host re-sends the question with every view. The draft stays; the
    /// next question of the run, equal in every word, starts empty.
    #[test]
    fn a_question_asked_again_keeps_its_draft_and_an_answered_one_does_not() {
        let mut i = series(3, true);
        i.toggle_player(THEM);
        i.toggle_player(THEM);
        i.set_prepared();
        let mut again = Interaction::new_keeping(question(), ME, Some(&i));
        assert_eq!(again.pick_count(), 2);
        assert_eq!(again.series().map(|s| s.waiting), Some(3));
        assert!(again.is_prepared());
        assert!(again.undo_last_edit());

        i.mark_sent();
        let next = Interaction::new_keeping(question(), ME, Some(&i));
        assert_eq!(next.pick_count(), 0);
        assert!(next.series().is_none() && !next.is_prepared());
    }
}
