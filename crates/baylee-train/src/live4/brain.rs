//! The view-only boundary shared by ONNX and deterministic adapter tests.
use crate::features4::{SourceKind4, StepProvenance4};
use crate::netplay4::{CriticSemantics4, NetPlayer4};
use baylee_core::ids::PlayerId;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_seat::DeckList;
use baylee_view::PlayerView;

/// One action and its actual origin, including explicit runtime fallbacks.
pub struct LiveAnswer4 {
    /// Legal engine action chosen from this seat's view and pending question.
    pub action: PlayerAction,
    /// Actual runtime origin and conditional probability, never inferred from a label.
    pub provenance: StepProvenance4,
    /// Live-only draw rule audit, absent for ordinary learned policy answers.
    pub draw: Option<super::DrawDecision4>,
}

/// A synchronous seat brain. It never receives opponent decks or game state.
pub trait Brain4 {
    /// Check this brain's inputs and value semantics against the live adapter.
    ///
    /// # Errors
    /// Rejects unsupported observation context or critic semantics.
    fn validate_live_contract(&self) -> anyhow::Result<()> {
        Ok(())
    }
    /// Whether the brain natively consumes live `casting`/`targeting` context.
    #[must_use]
    fn retains_live_context(&self) -> bool {
        false
    }
    /// Initialize once from this seat's deck and public team assignments.
    ///
    /// # Errors
    /// Returns an error when the seat/roster cannot initialize the runtime.
    fn initialize(
        &mut self,
        seat: PlayerId,
        deck: &DeckList,
        teams: &[Option<u8>],
    ) -> anyhow::Result<()>;
    /// Keep what [`Self::menu`] reads, for a journal of the game.
    fn keep_menu(&mut self) {}
    /// The options of the last answer as the policy ranked them, if kept.
    #[must_use]
    fn menu(&self) -> Option<serde_json::Value> {
        None
    }
    /// Answers each rule group changed since this was last asked.
    fn take_rules_fired(&mut self) -> Vec<(&'static str, u64)> {
        Vec::new()
    }
    /// Why the runtime fell back on its own answer in the last decision,
    /// where it did; `None` where the policy (and its tactical layer)
    /// answered.
    #[must_use]
    fn fallback_reason(&self) -> Option<&'static str> {
        None
    }
    /// Consume a genuinely changed authorized observation before any action.
    ///
    /// # Errors
    /// Returns an error if inference fails; the caller must stop this trajectory.
    fn observe(&mut self, view: &PlayerView) -> anyhow::Result<()>;
    /// Answer this seat's offered question; no wake/standing filter intervenes.
    ///
    /// # Errors
    /// Returns an error when the offered question cannot be answered safely.
    fn answer(
        &mut self,
        view: &PlayerView,
        pending: &Pending,
        teams: &[Option<u8>],
    ) -> anyhow::Result<LiveAnswer4>;

    /// Answer without live heuristics. Brains must opt in explicitly.
    ///
    /// # Errors
    /// Fails if a pure policy answer is unavailable.
    fn answer_strict_raw(
        &mut self,
        _view: &PlayerView,
        _pending: &Pending,
        _teams: &[Option<u8>],
    ) -> anyhow::Result<LiveAnswer4> {
        anyhow::bail!("brain does not support strict raw answers")
    }
}

pub(super) fn validate_wire_encoder(encoder: u32) -> anyhow::Result<()> {
    anyhow::ensure!(
        matches!(encoder, 5..=7 | 10),
        "Encoder {encoder} live seats require a supported observation contract; Encoders 8 and 9 need payment-context wire support; use offline eval4"
    );
    Ok(())
}

impl Brain4 for NetPlayer4 {
    fn validate_live_contract(&self) -> anyhow::Result<()> {
        let identity = self.model_identity();
        validate_wire_encoder(identity.encoder_version)?;
        validate_live_critic(identity.critic_semantics.as_ref())
    }
    fn retains_live_context(&self) -> bool {
        self.is_encoder7()
    }
    fn keep_menu(&mut self) {
        self.last_menu = Some(serde_json::Value::Null);
    }
    fn menu(&self) -> Option<serde_json::Value> {
        self.last_menu.clone()
    }
    fn take_rules_fired(&mut self) -> Vec<(&'static str, u64)> {
        self.take_tactic_rules_fired()
    }
    fn fallback_reason(&self) -> Option<&'static str> {
        use crate::netplay4::FallbackReason4;
        self.last_fallback().map(|fallback| match fallback.reason {
            FallbackReason4::UnsupportedChoice => "unsupported_choice",
            FallbackReason4::ForcedDecode => "forced_decode",
            FallbackReason4::RepeatedView => "repeated_view",
            FallbackReason4::InferenceOrDecode => "inference_or_decode",
        })
    }
    fn initialize(
        &mut self,
        seat: PlayerId,
        deck: &DeckList,
        teams: &[Option<u8>],
    ) -> anyhow::Result<()> {
        self.validate_live_contract()?;
        self.init_own_deck_list(seat, deck, teams)
    }
    fn observe(&mut self, view: &PlayerView) -> anyhow::Result<()> {
        self.validate_live_contract()?;
        Self::observe(self, view)
    }
    fn answer(
        &mut self,
        view: &PlayerView,
        pending: &Pending,
        teams: &[Option<u8>],
    ) -> anyhow::Result<LiveAnswer4> {
        self.validate_live_contract()?;
        Ok(from_runtime(
            self.act_detailed(view, pending, teams),
            view,
            pending,
            teams,
        ))
    }

    fn answer_strict_raw(
        &mut self,
        view: &PlayerView,
        pending: &Pending,
        teams: &[Option<u8>],
    ) -> anyhow::Result<LiveAnswer4> {
        self.validate_live_contract()?;
        anyhow::ensure!(
            self.policy_mode() == crate::netplay4::PolicyMode4::Raw,
            "strict raw requires the raw policy"
        );
        let answer = self.act_detailed(view, pending, teams);
        anyhow::ensure!(
            self.last_fallback().is_none(),
            "strict raw policy fell back"
        );
        if answer.provenance.source == SourceKind4::Net {
            let (_, candidates) = self.policy_encoding(view, pending, teams);
            anyhow::ensure!(
                candidates.head == crate::features4::HeadKind4::SingleChoice,
                "strict raw currently supports only single-choice neural actions"
            );
            let candidate = candidates
                .candidates
                .get(usize::from(answer.target.single_idx))
                .ok_or_else(|| anyhow::anyhow!("strict raw selected an absent candidate"))?;
            anyhow::ensure!(
                candidate.group_object_ids.len() <= 1,
                "strict raw cannot choose an individual object from an equivalence group"
            );
        }
        Ok(LiveAnswer4 {
            action: answer.action,
            provenance: answer.provenance,
            draw: None,
        })
    }
}

pub(super) fn validate_live_critic(semantics: Option<&CriticSemantics4>) -> anyhow::Result<()> {
    anyhow::ensure!(
        matches!(
            semantics,
            None | Some(CriticSemantics4::MtgSideOutcomeUtilityV1 {})
        ),
        "research utility critic is incompatible with the live MTG draw rule; use offline eval4"
    );
    Ok(())
}

pub(super) fn from_runtime(
    answer: crate::netplay4::Answer4,
    view: &PlayerView,
    pending: &Pending,
    teams: &[Option<u8>],
) -> LiveAnswer4 {
    let draw = super::draw::decide(pending, view, teams, answer.provenance.source, answer.value);
    if let Some(decision) = draw {
        return LiveAnswer4 {
            action: PlayerAction::YesNo(decision.accepted),
            provenance: StepProvenance4 {
                source: SourceKind4::House,
                behavior_logprob: 0.0,
                has_logprob: false,
                ..answer.provenance
            },
            draw: Some(decision),
        };
    }
    LiveAnswer4 {
        action: answer.action,
        provenance: answer.provenance,
        draw: None,
    }
}
