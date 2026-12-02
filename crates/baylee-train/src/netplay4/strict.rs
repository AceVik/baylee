//! The legal raw policy shared by a live seat and the native evaluator.
use super::{Answer4, NetPlayer4, PolicyMode4};
use crate::features4::{EncodedCandidates4, EncodedState4, HeadKind4, SourceKind4, TeacherTarget4};
use anyhow::{Context as _, ensure};
use baylee_core::ids::PlayerId;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_view::{OrderedTrigger, PlayerView};

impl NetPlayer4 {
    /// Answers an offered question using the exact, greedy neural decoder.
    /// The caller must stop the seat when it cannot supply a legal answer.
    ///
    /// # Errors
    /// Fails for a fallback, an unrepresented action, or an invalid answer.
    pub fn act_strict_raw(
        &mut self,
        view: &PlayerView,
        pending: &Pending,
        teams: &[Option<u8>],
    ) -> anyhow::Result<Answer4> {
        self.act_strict_raw_with(view, pending, teams, |net, state, candidates, target| {
            net.select_strict_member(state, candidates, view, pending, target)
        })
    }

    pub(crate) fn act_strict_raw_with(
        &mut self,
        view: &PlayerView,
        pending: &Pending,
        teams: &[Option<u8>],
        choose_member: impl FnOnce(
            &mut Self,
            EncodedState4,
            &EncodedCandidates4,
            &TeacherTarget4,
        ) -> anyhow::Result<PlayerAction>,
    ) -> anyhow::Result<Answer4> {
        ensure!(
            self.policy_mode() == PolicyMode4::Raw,
            "strict raw requires the raw policy"
        );
        self.set_strict_raw();
        let mut decision = self.decide(view, pending, teams, false);
        let answer = &mut decision.answer;
        ensure!(
            self.last_fallback().is_none(),
            "strict raw policy fell back"
        );
        if answer.provenance.source == SourceKind4::Net {
            let (state, candidates) = self.policy_encoding(view, pending, teams);
            let selected_group = candidates.head == HeadKind4::SingleChoice
                && candidates
                    .candidates
                    .get(usize::from(answer.target.single_idx))
                    .is_some_and(|candidate| candidate.group_object_ids.len() > 1);
            if selected_group {
                ensure!(
                    answer.provenance.temperature <= 1e-4,
                    "member head requires greedy selection"
                );
                answer.action = choose_member(self, state, &candidates, &answer.target)?;
                // The likelihood is for the group, not the concrete action.
                answer.provenance.has_logprob = false;
                answer.provenance.behavior_logprob = 0.0;
            } else {
                validate_raw_representation(&candidates, pending, &answer.target)?;
            }
        }
        validate_strict_answer(
            pending,
            &answer.action,
            answer.provenance.source,
            &view.trigger_order,
            view.casting.map(|_| view.seat),
        )?;
        self.conclude(view, &decision, &decision.answer.action);
        Ok(decision.answer)
    }
}

pub(crate) fn answer_is_offered(
    pending: &Pending,
    action: &PlayerAction,
    cancel_cast_for: Option<PlayerId>,
) -> bool {
    if matches!(action, PlayerAction::CancelCast) {
        // The engine handles cancellation before the question's own answers.
        // The seat view only advertises a cast this seat may cancel now.
        return cancel_cast_for.is_some_and(|seat| pending.asked() == Some(seat));
    }
    pending.answer_fault(action).is_none()
}

pub(crate) fn validate_strict_answer(
    pending: &Pending,
    action: &PlayerAction,
    source: SourceKind4,
    triggers: &[OrderedTrigger],
    cancel_cast_for: Option<PlayerId>,
) -> anyhow::Result<()> {
    ensure!(
        answer_is_offered(pending, action, cancel_cast_for),
        "strict raw answer was not offered"
    );
    if source == SourceKind4::Net {
        return Ok(());
    }
    let unique = match (pending, action) {
        (Pending::Priority { legal, .. }, PlayerAction::PassPriority) => {
            legal.nothing_but_passing()
        }
        (
            Pending::Mulligan {
                can_take: false, ..
            },
            PlayerAction::MulliganKeep,
        ) => true,
        (Pending::ChooseColor { options, .. }, PlayerAction::ChooseColor(color)) => {
            options.len() == 1 && options[0] == *color
        }
        (Pending::ChooseNumber { min, max, .. }, PlayerAction::ChooseNumber(value)) => {
            min == max && min == value
        }
        (
            Pending::ChooseCards {
                options, min, max, ..
            },
            PlayerAction::ChooseObjects { objects },
        ) => {
            (*min == 0 && *max == 0 && objects.is_empty())
                || (*min == 1 && *max == 1 && options.len() == 1 && objects == options)
        }
        (
            Pending::ChooseTargets {
                options,
                player_options,
                min,
                max,
                ..
            },
            PlayerAction::ChooseTargets { .. } | PlayerAction::ChooseObjects { .. },
        ) => {
            let offered = options.len() + player_options.len();
            *max == 0 || (offered == 0 && *min == 0) || (offered == 1 && *min == 1)
        }
        (
            Pending::ChooseAttackers { attackers, .. },
            PlayerAction::DeclareAttackers { attackers: chosen },
        ) => attackers.is_empty() && chosen.is_empty(),
        (
            Pending::ChooseBlockers { blockers, .. },
            PlayerAction::DeclareBlockers { blockers: chosen },
        ) => blockers.is_empty() && chosen.is_empty(),
        (Pending::Arrange { .. }, PlayerAction::Arrange { .. }) => {
            super::trigger_order::forced(pending, triggers).as_ref() == Some(action)
        }
        _ => false,
    };
    ensure!(
        source == SourceKind4::Forced && unique,
        "strict raw rejects a non-policy or unproven forced answer"
    );
    Ok(())
}

pub(crate) fn validate_raw_representation(
    candidates: &EncodedCandidates4,
    pending: &Pending,
    target: &TeacherTarget4,
) -> anyhow::Result<()> {
    match candidates.head {
        HeadKind4::SingleChoice => {
            let candidate = candidates
                .candidates
                .get(usize::from(target.single_idx))
                .context("strict raw selected an absent candidate")?;
            ensure!(
                candidate.group_object_ids.len() <= 1,
                "strict raw cannot choose an individual object from an equivalence group"
            );
        }
        HeadKind4::SubsetPick => {
            if let Pending::ChooseAttackers {
                defenders,
                attackers,
                ..
            } = pending
            {
                ensure!(
                    defenders.len() == 1,
                    "strict raw needs one represented attack defender"
                );
                ensure!(
                    attackers.len() == candidates.candidates.len()
                        && attackers.iter().all(|id| candidates
                            .candidates
                            .iter()
                            .filter(|candidate| candidate.object_id == Some(*id))
                            .count()
                            == 1),
                    "strict raw attack menu omits or aliases an attacker"
                );
            }
            if let Pending::ChooseCards { options, .. } = pending {
                ensure!(
                    options.len() == candidates.candidates.len()
                        && options.iter().all(|id| candidates
                            .candidates
                            .iter()
                            .filter(|candidate| candidate.object_id == Some(*id))
                            .count()
                            == 1),
                    "strict raw card menu omits or aliases an option"
                );
            }
            if let Pending::ChooseTargets {
                options,
                player_options,
                ..
            } = pending
            {
                ensure!(
                    options.len() + player_options.len() == candidates.candidates.len()
                        && options.iter().all(|id| candidates
                            .candidates
                            .iter()
                            .filter(|candidate| candidate.object_id == Some(*id))
                            .count()
                            == 1)
                        && player_options.iter().all(|id| candidates
                            .candidates
                            .iter()
                            .filter(|candidate| candidate.player_id == Some(*id))
                            .count()
                            == 1),
                    "strict raw target menu omits or aliases an option"
                );
            }
            for (index, candidate) in candidates.candidates.iter().enumerate() {
                if target.multi_mask.get(index) == Some(&1) {
                    ensure!(
                        candidate.group_object_ids.len() <= 1,
                        "strict raw cannot choose an individual grouped object"
                    );
                }
            }
        }
        HeadKind4::PairPick | HeadKind4::ScalarValue => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::ids::ObjectId;
    use baylee_engine::choice::{ChoicePrompt, LegalActions};

    #[test]
    fn cast_cancellation_requires_the_asked_seats_offer() {
        let seat = PlayerId::new(0);
        let other = PlayerId::new(1);
        let question = Pending::Priority {
            player: seat,
            legal: Box::new(LegalActions::default()),
        };
        let action = PlayerAction::CancelCast;
        assert!(question.answer_fault(&action).is_some());
        assert!(
            validate_strict_answer(&question, &action, SourceKind4::Net, &[], Some(seat)).is_ok()
        );
        assert!(validate_strict_answer(&question, &action, SourceKind4::Net, &[], None).is_err());
        assert!(
            validate_strict_answer(&question, &action, SourceKind4::Net, &[], Some(other)).is_err()
        );
        assert!(
            validate_strict_answer(&question, &action, SourceKind4::Forced, &[], Some(seat))
                .is_err()
        );
        let land = PlayerAction::PlayLand {
            card: ObjectId::new(1, 0),
        };
        assert!(!answer_is_offered(&question, &land, Some(seat)));
    }

    #[test]
    fn only_a_proven_unique_card_answer_may_be_forced() {
        let a = ObjectId::new(1, 0);
        let b = ObjectId::new(2, 0);
        let offer = |options, min, max| Pending::ChooseCards {
            player: PlayerId::new(0),
            options,
            min,
            max,
            prompt: ChoicePrompt::PutBackOnTop,
            total: None,
        };
        let checked = |question: Pending, objects: Vec<ObjectId>| {
            let action = PlayerAction::ChooseObjects { objects };
            (
                question.answer_fault(&action).is_none(),
                validate_strict_answer(&question, &action, SourceKind4::Forced, &[], None).is_ok(),
            )
        };
        assert_eq!(checked(offer(vec![], 0, 0), vec![]), (true, true));
        assert_eq!(checked(offer(vec![a], 1, 1), vec![a]), (true, true));
        assert_eq!(checked(offer(vec![a], 1, 1), vec![b]), (false, false));
        for answer in [vec![], vec![a]] {
            assert_eq!(checked(offer(vec![a], 0, 1), answer), (true, false));
        }
        for order in [vec![a, b], vec![b, a]] {
            assert_eq!(checked(offer(vec![a, b], 2, 2), order), (true, false));
        }
    }
}
