//! A receipt belongs to one seat on one live table. Socket reconnects share
//! that table, while a recovered record carries no evidence of a request ID.
use crate::{
    EngineRunner, Envelope, LoopDetection, PlayerAction, PlayerId, SessionRegistry, seat_frame, v1,
};
use sha2::{Digest, Sha256};

pub(crate) struct LastAction {
    request_id: u64,
    decision_id: u64,
    digest: [u8; 32],
    status: v1::ActionStatus,
}

fn receipt(seat: PlayerId, request_id: u64, status: v1::ActionStatus) -> Envelope {
    seat_frame(
        seat.get(),
        &Envelope {
            msg: Some(v1::envelope::Msg::ActionReceipt(v1::ActionReceipt {
                request_id,
                status: status.into(),
            })),
        },
    )
}

impl<D: LoopDetection, R: SessionRegistry, T: crate::recording::Transport> EngineRunner<D, R, T> {
    pub(super) fn guarded_action(
        &mut self,
        player: PlayerId,
        request: &v1::GuardedAction,
    ) -> Vec<Envelope> {
        if !self.attached.contains(&player.get()) {
            return Vec::new();
        }
        let id = request.request_id;
        let Some(last) = self.guarded_receipts.get_mut(usize::from(player.get())) else {
            // Protected tables and recovered records never advertise this operation.
            return vec![receipt(player, id, v1::ActionStatus::OutcomeUnknown)];
        };
        let Some(session) = self.session.as_mut() else {
            return Vec::new();
        };
        if last.as_ref().is_some_and(|last| id < last.request_id) {
            return vec![receipt(player, id, v1::ActionStatus::OutcomeUnknown)];
        }
        let action = baylee_core::wire::decode::<PlayerAction>(&request.action).ok();
        // A retry is compared by the normalized action. Distinct malformed
        // inputs also remain distinct when returning a cached refusal.
        let normalized = action.as_ref().map(baylee_core::wire::encode);
        let digest: [u8; 32] =
            Sha256::digest(normalized.as_ref().unwrap_or(&request.action)).into();
        if let Some(last) = last
            && last.request_id == id
        {
            let status = if last.decision_id == request.decision_id && last.digest == digest {
                last.status
            } else {
                v1::ActionStatus::Conflict
            };
            return vec![receipt(player, id, status)];
        }
        // No await or release of the runner between comparing the seat's
        // question and asking the rules to apply the answer.
        let mut routed = Vec::new();
        let status = if self.ended
            || self.curtain.is_some()
            || session.asked_at(player) != Some(request.decision_id)
        {
            v1::ActionStatus::Stale
        } else if let Some(action) = action.filter(|action| !action.is_automation_setting())
            && let Ok(frames) = session.act_slice(player, action, self.pump_budget)
        {
            routed = frames;
            v1::ActionStatus::Accepted
        } else {
            v1::ActionStatus::Illegal
        };
        *last = Some(LastAction {
            request_id: id,
            decision_id: request.decision_id,
            digest,
            status,
        });
        let mut out = vec![receipt(player, id, status)];
        if status == v1::ActionStatus::Accepted {
            out.extend(self.route(&routed));
            out.extend(self.ending());
        }
        out
    }
}
