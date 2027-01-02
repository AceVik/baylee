//! Renderer-independent target choices and bounded batch confirmation.
use crate::Interaction;
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_engine::choice::{Pending, PlayerAction, TargetPrompt};
use baylee_view::PlayerView;

mod asking;
pub mod preview;

pub use asking::{Whose, decided_as_it_resolves, whose};

/// The two distinct namespaces legal targeting may name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// A card or stack object.
    Object(ObjectId),
    /// A seat (including self and teammates when legal).
    Player(PlayerId),
}

impl From<crate::interaction::Pick> for Target {
    fn from(pick: crate::interaction::Pick) -> Self {
        match pick {
            crate::interaction::Pick::Object(id) => Self::Object(id),
            crate::interaction::Pick::Seat(player) => Self::Player(player),
        }
    }
}

impl From<Target> for crate::interaction::Pick {
    fn from(target: Target) -> Self {
        match target {
            Target::Object(id) => Self::Object(id),
            Target::Player(player) => Self::Seat(player),
        }
    }
}

/// All legal options, without a client-side opponent filter.
#[must_use]
pub fn options(pending: &Pending) -> Vec<Target> {
    match pending {
        Pending::ChooseTargets {
            options,
            player_options,
            ..
        } => player_options
            .iter()
            .copied()
            .map(Target::Player)
            .chain(options.iter().copied().map(Target::Object))
            .collect(),
        _ => Vec::new(),
    }
}

/// The player a target question is about where its card asks once for each
/// player or opponent ("for each opponent, up to one target creature that
/// player controls", CR 601.2c). The same question comes again for the next
/// one, and only the options tell them apart: they are this player's things.
/// `None` for every other question.
#[must_use]
pub fn asked_for(view: &PlayerView, pending: &Pending) -> Option<PlayerId> {
    let Pending::ChooseTargets {
        options,
        player_options,
        max: 1,
        reason: TargetPrompt::Targets,
        ..
    } = pending
    else {
        return None;
    };
    if !player_options.is_empty() || !asking::asks_player_by_player(view.targeting.as_ref()?) {
        return None;
    }
    let whose = |id: ObjectId| {
        let buried = view
            .graveyards
            .iter()
            .position(|cards| cards.iter().any(|card| card.id == id));
        match buried {
            Some(seat) => u8::try_from(seat).ok().map(PlayerId::new),
            None => view.object(id).map(|object| object.controller),
        }
    };
    let (first, rest) = options.split_first()?;
    let player = whose(*first)?;
    rest.iter()
        .all(|&id| whose(id) == Some(player))
        .then_some(player)
}

/// Two-stage confirmation: a selection must already be valid. A batch is
/// explicitly confirmed each time and never persisted as a preference.
///
/// It is one target for all of them, so a run whose triggers were aimed one
/// by one is a batch only where the player named the same target for each.
#[must_use]
pub fn batch_answer(interaction: &Interaction, view: &PlayerView) -> Option<PlayerAction> {
    let count = view.targeting.as_ref()?.batch_count;
    if count < 2 {
        return None;
    }
    if interaction.series().is_some() {
        let picks = interaction.picks();
        let batch = picks.get(..usize::try_from(count).ok()?)?;
        if batch.iter().any(|pick| *pick != batch[0]) {
            return None;
        }
    }
    let (objects, players) = match interaction.confirm()? {
        PlayerAction::ChooseTargets { objects, players } => (objects, players),
        PlayerAction::ChooseObjects { objects }
            if matches!(interaction.pending(), Pending::ChooseTargets { .. }) =>
        {
            (objects, Vec::new())
        }
        _ => return None,
    };
    Some(PlayerAction::ChooseTargetBatch {
        objects,
        players,
        count,
    })
}

/// Bounded visible list; all targets remain reachable through pages.
pub const PAGE_SIZE: usize = 8;
/// Navigation indices never collide with an engine's target index.
pub const PREVIOUS: usize = usize::MAX;
/// Next page control.
pub const NEXT: usize = usize::MAX - 1;

/// Filter controls occupy a separate namespace from legal option indices.
#[must_use]
pub fn filter_index(player: Option<PlayerId>) -> usize {
    player.map_or(usize::MAX - 2, |p| usize::MAX - 3 - usize::from(p.get()))
}

/// Decode an all-seats or single-seat filter control.
#[must_use]
pub fn filter_at(index: usize) -> Option<Option<PlayerId>> {
    if index == filter_index(None) {
        Some(None)
    } else {
        (usize::MAX - 3)
            .checked_sub(index)
            .and_then(|p| u8::try_from(p).ok())
            .map(|p| Some(PlayerId::new(p)))
    }
}

/// Visible choices retain their original indices; filtering never changes
/// the engine selection or hides the selection summary.
#[must_use]
pub fn filtered(
    pending: &Pending,
    view: &PlayerView,
    player: Option<PlayerId>,
) -> Vec<(usize, Target)> {
    options(pending)
        .into_iter()
        .enumerate()
        .filter(|(_, t)| {
            player.is_none_or(|p| match t {
                Target::Player(target) => *target == p,
                Target::Object(id) => view.object(*id).is_some_and(|o| o.controller == p),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{ViewBuilder, token};
    use baylee_engine::choice::TargetPrompt;

    fn pending() -> Pending {
        Pending::ChooseTargets {
            player: PlayerId::new(0),
            options: vec![ObjectId::new(10, 0)],
            player_options: (0..6).map(PlayerId::new).collect(),
            min: 1,
            max: 1,
            reason: TargetPrompt::Targets,
        }
    }

    #[test]
    fn all_seats_including_self_and_objects_stay_distinct() {
        let choices = options(&pending());
        assert_eq!(choices.len(), 7);
        assert_eq!(choices[0], Target::Player(PlayerId::new(0)));
        assert_eq!(choices[5], Target::Player(PlayerId::new(5)));
        assert_eq!(choices[6], Target::Object(ObjectId::new(10, 0)));
    }

    #[test]
    fn seat_filter_preserves_original_indices_and_control_namespace() {
        let view = ViewBuilder::new(6)
            .with_battlefield(3, vec![token(10, 3, "Bear", 2, 2)])
            .build();
        assert_eq!(
            filtered(&pending(), &view, Some(PlayerId::new(3))),
            vec![
                (3, Target::Player(PlayerId::new(3))),
                (6, Target::Object(ObjectId::new(10, 0))),
            ]
        );
        assert_eq!(filtered(&pending(), &view, None).len(), 7);
        for player in (0..=u8::MAX).map(PlayerId::new) {
            assert_eq!(filter_at(filter_index(Some(player))), Some(Some(player)));
        }
        assert_eq!(filter_at(filter_index(None)), Some(None));
        for index in [0, 6, PAGE_SIZE, PREVIOUS, NEXT] {
            assert_eq!(filter_at(index), None);
        }
    }

    /// Mass Mutiny's question about seat 2 carries seat 2's creatures only,
    /// and says so; the same options under a spell that asks once say no
    /// player, and so does a question over several players' creatures.
    #[test]
    fn a_question_that_comes_once_for_each_opponent_names_this_one() {
        use crate::{Turn, i18n::Lang};
        use baylee_core::generated::index;
        let me = PlayerId::new(0);
        let asked = |card, options: &[u32], in_grave: bool| {
            let mut view = ViewBuilder::new(3)
                .with_battlefield(1, vec![token(10, 1, "Bear", 2, 2)])
                .build();
            let theirs = vec![token(11, 2, "Bear", 2, 2), token(12, 2, "Cat", 2, 2)];
            if in_grave {
                view.graveyards[2].extend(theirs);
            } else {
                view.battlefield.extend(theirs);
            }
            let mut source = token(20, 0, "source", 0, 0);
            source.rules = Some(baylee_view::RulesFace { card, face: 0 });
            view.targeting = Some(baylee_view::TargetingContext {
                source,
                text: None,
                whole_spell: true,
                second: false,
                batch_count: 1,
                side: None,
            });
            let pending = Pending::ChooseTargets {
                player: me,
                options: options.iter().map(|&n| ObjectId::new(n, 0)).collect(),
                player_options: vec![],
                min: 0,
                max: 1,
                reason: TargetPrompt::Targets,
            };
            let whose = asked_for(&view, &pending);
            let line = Interaction::new(pending, me).prompt_in(&view).headline(
                Lang::En,
                Turn::Mine,
                None,
                false,
            );
            (whose, line)
        };
        let (nobody, plain) = asked(index::GIANT_GROWTH, &[11, 12], false);
        assert_eq!(nobody, None);
        let mut lines = std::collections::BTreeSet::new();
        for (player, options) in [(1, &[10][..]), (2, &[11, 12][..])] {
            let (whose, line) = asked(index::MASS_MUTINY, options, false);
            assert_eq!(whose, Some(PlayerId::new(player)));
            assert!(
                line.starts_with(&format!("{plain} (only ")) && line.ends_with("'s)"),
                "{line}"
            );
            lines.insert(line);
        }
        assert_eq!(lines.len(), 2, "each opponent is named: {lines:?}");
        assert_eq!(asked(index::MASS_MUTINY, &[10, 11], false).0, None);
        // Whose graveyard it is tells the player there.
        assert_eq!(
            asked(index::MASS_MUTINY, &[11, 12], true).0,
            Some(PlayerId::new(2))
        );
    }

    /// Venser, Visionary Traveler's -2 asks once for each opponent and the
    /// +1 above it once in all, about what its controller controls. The line
    /// the question came from tells the two apart, and where no line is
    /// known it says no player.
    #[test]
    fn a_question_of_another_ability_of_the_card_names_nobody() {
        use baylee_cards::lines;
        use baylee_core::generated::index;
        let card = index::VENSER_VISIONARY_TRAVELER;
        let asked = |ability: Option<u32>, controller: u8| {
            let mut view = ViewBuilder::new(3)
                .with_battlefield(controller, vec![token(10, controller, "Bear", 2, 2)])
                .build();
            let mut source = token(20, 0, "source", 0, 0);
            source.rules = Some(baylee_view::RulesFace { card, face: 0 });
            let line = ability.map(|index| {
                lines::ability_line(card, 0, index).expect("the ability's line is known")
            });
            view.targeting = Some(baylee_view::TargetingContext {
                source,
                text: line.map(|line| baylee_view::StackText {
                    face: 0,
                    line: line.line,
                    of: line.of,
                }),
                whole_spell: false,
                second: false,
                batch_count: 1,
                side: None,
            });
            let pending = Pending::ChooseTargets {
                player: PlayerId::new(0),
                options: vec![ObjectId::new(10, 0)],
                player_options: vec![],
                min: 0,
                max: 1,
                reason: TargetPrompt::Targets,
            };
            asked_for(&view, &pending)
        };
        assert_eq!(asked(Some(1), 0), None, "+1");
        assert_eq!(asked(Some(2), 1), Some(PlayerId::new(1)), "-2");
        assert_eq!(asked(None, 1), None, "which of the two is not known");
    }

    #[test]
    fn batch_needs_valid_selection_and_explicit_current_series() {
        let mut view = ViewBuilder::new(6).build();
        view.targeting = Some(baylee_view::TargetingContext {
            source: token(20, 0, "source", 2, 2),
            text: None,
            whole_spell: false,
            second: false,
            batch_count: 50,
            side: None,
        });
        let mut i = Interaction::new(pending(), PlayerId::new(0));
        assert!(batch_answer(&i, &view).is_none());
        i.toggle_player(PlayerId::new(5));
        assert!(
            matches!(batch_answer(&i, &view), Some(PlayerAction::ChooseTargetBatch { players, count: 50, .. }) if players == vec![PlayerId::new(5)])
        );
        assert!(
            matches!(i.confirm(), Some(PlayerAction::ChooseTargets { .. })),
            "ordinary confirm stays a single answer"
        );
        view.targeting.as_mut().unwrap().batch_count = 1;
        assert!(batch_answer(&i, &view).is_none());
        view.targeting = None;
        assert!(batch_answer(&i, &view).is_none());
    }

    /// Triggers aimed one by one are not one target for all.
    #[test]
    fn a_run_with_different_targets_is_no_batch() {
        let (one, two) = (PlayerId::new(1), PlayerId::new(2));
        let mut view = crate::test_support::ViewBuilder::new(3).build();
        view.targeting = Some(baylee_view::TargetingContext {
            source: crate::test_support::token(2, 0, "source", 2, 2),
            whole_spell: false,
            text: None,
            second: false,
            batch_count: 2,
            side: None,
        });
        let batch = |seats: &[PlayerId]| {
            let mut i = Interaction::new(
                Pending::ChooseTargets {
                    player: PlayerId::new(0),
                    options: vec![],
                    player_options: vec![one, two],
                    min: 0,
                    max: 1,
                    reason: baylee_engine::choice::TargetPrompt::Targets,
                },
                PlayerId::new(0),
            );
            assert!(i.open_series(crate::interaction::Series {
                waiting: 3,
                repeat: true
            }));
            for seat in seats {
                i.toggle_player(*seat);
            }
            batch_answer(&i, &view).is_some()
        };
        assert!(!batch(&[one]) && !batch(&[one, two]) && !batch(&[two, one, one]));
        assert!(batch(&[one, one]) && batch(&[one, one, two]));
    }
}
