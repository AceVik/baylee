//! Read-only snapshots for independently bound shadow labels.
use super::{
    NetPlayer4, Pending, PlayerView, encode_candidates4, encode_candidates7_grouped, encode_state4,
    encode_state7,
};
use crate::features4::{EncodedCandidates4, EncodedState4};

impl NetPlayer4 {
    pub(super) fn compact_stack(&self, view: &PlayerView) -> bool {
        self.encoder_version == 11
            && view.stack.len() >= 96
            && matches!(&self.backend, super::Backend::Shared(net) if net.fixed_rows())
    }

    pub(super) fn checked_encoding(
        &self,
        view: &PlayerView,
        pending: &Pending,
        teams: &[Option<u8>],
    ) -> anyhow::Result<(EncodedState4, EncodedCandidates4)> {
        let grouped = if self.compact_stack(view) {
            Some(crate::features11::encode_stack11(
                view,
                Some(pending),
                self.knowledge.get(&view.seat.get()),
                teams,
            )?)
        } else {
            None
        };
        Ok(self.encode_menu(view, pending, teams, grouped))
    }

    /// Encodes the current decision using this player's actual seat knowledge.
    ///
    /// Call after `act_detailed` and before applying its action to the engine.
    /// This neither observes a view nor changes recurrent memory or policy RNG.
    #[must_use]
    pub fn policy_encoding(
        &self,
        view: &PlayerView,
        pending: &Pending,
        teams: &[Option<u8>],
    ) -> (EncodedState4, EncodedCandidates4) {
        // Read-only diagnostic snapshots also exist for failed decisions.
        // Actual inference always goes through checked_encoding.
        self.checked_encoding(view, pending, teams)
            .unwrap_or_else(|_| self.encode_menu(view, pending, teams, None))
    }

    fn encode_menu(
        &self,
        view: &PlayerView,
        pending: &Pending,
        teams: &[Option<u8>],
        stack_state: Option<EncodedState4>,
    ) -> (EncodedState4, EncodedCandidates4) {
        let knowledge = self.knowledge.get(&view.seat.get());
        let (state, mut candidates) = if self.is_encoder7() {
            let state = if let Some(state) = stack_state {
                state
            } else if self.encoder_version == 11 {
                crate::features11::encode_state11(view, Some(pending), knowledge, teams)
            } else if self.uses_announcement_context() {
                crate::features9::encode_state9(view, Some(pending), knowledge, teams)
            } else if self.uses_payment_context() {
                crate::features8::encode_state8(view, Some(pending), knowledge, teams)
            } else {
                encode_state7(view, Some(pending), knowledge, teams)
            };
            let mut candidates = if self.encoder_version == 11 {
                crate::features11::encode_candidates11(&state, view, pending)
            } else if self.encoder_version == 10 {
                crate::features10::encode_candidates10(&state, view, pending)
            } else {
                encode_candidates7_grouped(&state, view, pending)
            };
            if matches!(self.encoder_version, 10 | 11)
                && self.choice_guard.strict_raw
                && let Some(orderings) = super::trigger_order::candidates(
                    &state,
                    pending,
                    &view.trigger_order,
                    super::abi::cand_width(self.encoder_version),
                )
            {
                candidates.candidates = orderings;
            }
            (state, candidates)
        } else {
            let state = encode_state4(view, Some(pending), knowledge, teams);
            let candidates = encode_candidates4(&state, view, pending);
            (state, candidates)
        };
        // A shadow label must use the same indices as the live policy.
        if matches!(pending, Pending::Priority { legal, .. } if !legal.granted_actions.is_empty()) {
            crate::planar::mask(&mut candidates);
        }
        (state, candidates)
    }
}
