//! The legal raw policy shared by a live seat and the native evaluator.
use super::{Answer4, NetPlayer4, PolicyMode4};
use crate::features4::{EncodedCandidates4, EncodedState4, HeadKind4, SourceKind4, TeacherTarget4};
use anyhow::{Context as _, ensure};
use baylee_core::ids::ObjectId;
use baylee_engine::choice::{AnswerFault, Pending, PlayerAction};
use baylee_view::{OrderedTrigger, PlayerView};

/// Why the engine refuses `action` from the asked seat now, or `None` when
/// it takes it. `casting` is that seat's [`PlayerView::casting`].
///
/// This is the question's own check ([`Pending::answer_fault`]) with one
/// exception. [`PlayerAction::CancelCast`] answers none of a cast's
/// questions, so the question alone refuses it as
/// [`AnswerFault::WrongKind`]. `Engine::apply` takes it *before* that check,
/// in every question of a cast the seat began from priority
/// (`Engine::cancellable_cast`), and the host fills `casting` from exactly
/// that call. So a take-back is legal precisely when `casting` names a
/// cast, and it is refused as the question refuses it otherwise.
pub(crate) fn answer_fault_in_view(
    pending: &Pending,
    casting: Option<ObjectId>,
    action: &PlayerAction,
) -> Option<AnswerFault> {
    if matches!(action, PlayerAction::CancelCast) && casting.is_some() {
        return None;
    }
    pending.answer_fault(action)
}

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
        if let Some(fallback) = self.last_fallback() {
            // The kind (and the runtime's detail) is the cause; the message
            // stays the one runs are counted by.
            let kind = format!("{:?} at {:?}", fallback.reason, fallback.pending_kind);
            let cause = match &fallback.detail {
                Some(detail) => anyhow::anyhow!("{kind}: {detail}"),
                None => anyhow::anyhow!(kind),
            };
            return Err(cause.context("strict raw policy fell back"));
        }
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
        if !crate::planar::verified(
            view,
            pending,
            teams,
            &answer.action,
            answer.provenance.source,
        ) {
            validate_strict_answer(
                pending,
                &answer.action,
                answer.provenance.source,
                view.casting,
                &view.trigger_order,
            )?;
        }
        self.conclude(view, &decision, &decision.answer.action);
        Ok(decision.answer)
    }
}

/// Holds a strict seat's answer to what the engine takes from it
/// ([`answer_fault_in_view`]) and, for an answer the policy did not choose,
/// to a proof that it was the only one.
///
/// # Errors
/// "strict raw answer was not offered", caused by the action and the fault,
/// or "strict raw rejects a non-policy or unproven forced answer".
pub(crate) fn validate_strict_answer(
    pending: &Pending,
    action: &PlayerAction,
    source: SourceKind4,
    casting: Option<ObjectId>,
    triggers: &[OrderedTrigger],
) -> anyhow::Result<()> {
    if let Some(fault) = answer_fault_in_view(pending, casting, action) {
        // The message stays the one runs are counted by; what was refused
        // and why is its cause (`{:#}` prints both).
        return Err(anyhow::anyhow!("{action:?}: {}", fault.reason())
            .context("strict raw answer was not offered"));
    }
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
    use baylee_core::ids::{PlayerId, PrintRef};
    use baylee_core::preset::{AIProfile, DeckEntry, FormatId};
    use baylee_engine::choice::ChoicePrompt;
    use baylee_gamehost::Session;

    fn entry(name: &str) -> DeckEntry {
        DeckEntry {
            card: baylee_cards::all()
                .find(|card| card.name() == name)
                .unwrap()
                .index,
            print: PrintRef::new(0),
            rule_print: None,
            choices: baylee_core::card_metadata::DeckChoices::default(),
        }
    }

    /// Seat 0 at its first main phase with Vitalizing Cascade ({X}{G}{W})
    /// in hand and Forest, Forest, Plains untapped.
    fn cascade_in_hand() -> (Session, ObjectId) {
        let payer = PlayerId::new(0);
        let deck = crate::housedeck::HouseDeck::named("victory").unwrap();
        let mut preset =
            crate::selfplay::table_for(12, &[&deck, &deck], &[AIProfile::STEADY; 2], &[]);
        preset.format = FormatId::Freeform;
        preset.modifiers.clear();
        for (index, seat) in preset.seats.iter_mut().enumerate() {
            seat.deck = vec![entry("Forest"); 32];
            seat.commanders.clear();
            seat.sideboard.clear();
            seat.starting_hand = Some(if index == 0 {
                vec![entry("Vitalizing Cascade")]
            } else {
                vec![]
            });
            seat.starting_battlefield = ["Forest", "Forest", "Plains"].map(entry).to_vec();
            seat.starting_life = Some(20);
        }
        let mut session = Session::new(&preset).unwrap();
        for seat in [PlayerId::new(0), PlayerId::new(1)] {
            assert!(session.take_over(seat));
        }
        for _ in 0..64 {
            if session.observe_view(payer).phase == baylee_view::Phase::FirstMain
                && session.pending().asked() == Some(payer)
            {
                let spell = session
                    .observe_view(payer)
                    .hand
                    .iter()
                    .find(|card| card.name == "Vitalizing Cascade")
                    .unwrap()
                    .id;
                return (session, spell);
            }
            let seat = session.pending().asked().unwrap();
            let action = match session.pending() {
                Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
                Pending::Priority { .. } => PlayerAction::PassPriority,
                other => panic!("unexpected opening {other:?}"),
            };
            session.act(seat, action).unwrap();
        }
        panic!("first main priority not reached");
    }

    /// Gate S deals 464/465 (#542): the seat began a cast from priority,
    /// tapped two lands for it in its payment window, and the policy then
    /// took the cast back. The encoder offers that take-back, the engine
    /// takes it (`Engine::cancellable_cast`), and the question's own check
    /// refuses it as the wrong kind, so the strict seat stopped the deal as
    /// "not offered". The same moment, built in a real game.
    #[test]
    fn a_take_back_in_a_payment_window_is_offered_exactly_while_the_view_names_the_cast() {
        let payer = PlayerId::new(0);
        let (mut session, spell) = cascade_in_hand();
        session
            .act(payer, PlayerAction::CastSpell { card: spell })
            .unwrap();
        while matches!(session.pending(), Pending::ChooseCastMode { .. }) {
            session.act(payer, PlayerAction::ChooseMode(0)).unwrap();
        }
        session.act(payer, PlayerAction::ChooseNumber(1)).unwrap();
        let Pending::Priority { legal, .. } = session.pending() else {
            panic!("payment window priority")
        };
        for source in legal.mana_abilities.clone().into_iter().take(2) {
            session
                .act(payer, PlayerAction::ActivateManaAbility { source })
                .unwrap();
        }
        let cancel = PlayerAction::CancelCast;
        let (pending, view) = session.view_for_with_context(payer).unwrap();
        assert!(matches!(pending, Pending::Priority { .. }));
        assert_eq!(view.casting, Some(spell));
        assert!(view.owed.is_some(), "the cast still owes mana");

        let state = crate::features7::encode_state7(&view, Some(&pending), None, &[]);
        let offered = crate::features10::encode_candidates10(&state, &view, &pending);
        assert!(
            offered
                .candidates
                .iter()
                .any(|candidate| candidate.action.as_ref() == Some(&cancel)),
            "the E10 menu offers the take-back"
        );
        assert_eq!(pending.answer_fault(&cancel), Some(AnswerFault::WrongKind));
        assert_eq!(answer_fault_in_view(&pending, view.casting, &cancel), None);
        let checked = |source, casting| {
            validate_strict_answer(&pending, &cancel, source, casting, &view.trigger_order)
        };
        assert!(checked(SourceKind4::Net, view.casting).is_ok());
        // Still never an answer the strict seat proves forced or takes over.
        assert!(checked(SourceKind4::Forced, view.casting).is_err());
        assert!(checked(SourceKind4::House, view.casting).is_err());
        // A view that names no cast admits none, under the message runs
        // count by, with what was refused as its cause.
        let refused = checked(SourceKind4::Net, None).unwrap_err();
        assert_eq!(refused.to_string(), "strict raw answer was not offered");
        assert_eq!(
            format!("{refused:#}"),
            "strict raw answer was not offered: CancelCast: action does not match the pending request"
        );

        // The engine takes it: the cast and its taps are reversed, and the
        // seat keeps priority with no cast left to take back.
        session.act(payer, cancel.clone()).unwrap();
        let (pending, view) = session.view_for_with_context(payer).unwrap();
        assert!(matches!(pending, Pending::Priority { .. }));
        assert_eq!(view.casting, None);
        assert!(view.owed.is_none());
        assert!(view.hand.iter().any(|card| card.id == spell));
        assert!(answer_fault_in_view(&pending, view.casting, &cancel).is_some());
        assert!(session.act(payer, cancel).is_err());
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
                validate_strict_answer(&question, &action, SourceKind4::Forced, None, &[]).is_ok(),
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
