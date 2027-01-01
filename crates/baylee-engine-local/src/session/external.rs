//! The worker-side authority and independent readers for external seats.
use super::{LocalGame, wall_ms};
use baylee_core::wire;
use baylee_engine::{
    choice::{Pending, PlayerAction},
    engine::LoopDetection,
};
use baylee_local_link::{
    envelopes::log_tail,
    external::{ExternalEvent, ExternalSeat, ExternalStatus},
};
use baylee_protocol::v1::{Envelope, envelope::Msg};
use baylee_view::{StaticReader, ViewReader};
use sha2::{Digest as _, Sha256};
use std::collections::VecDeque;

const RECEIPTS: usize = 32;

struct Receipt {
    request: u64,
    decision: u64,
    action: [u8; 32],
    status: ExternalStatus,
}

pub(super) struct Chair {
    binding: ExternalSeat,
    statics: StaticReader,
    view: ViewReader,
    question: Option<(u64, Box<Pending>)>,
    changed: bool,
    statics_changed: bool,
    /// Lines of this seat's log that are not published yet.
    told: Vec<baylee_view::LogTail>,
    lost: bool,
    receipts: VecDeque<Receipt>,
}

impl Chair {
    fn new(binding: ExternalSeat) -> Self {
        Self {
            binding,
            statics: StaticReader::default(),
            view: ViewReader::default(),
            question: None,
            changed: false,
            statics_changed: false,
            told: Vec::new(),
            lost: false,
            receipts: VecDeque::new(),
        }
    }

    pub(super) fn absorb(&mut self, envelope: Envelope) {
        match envelope.msg {
            Some(Msg::GameStatic(msg)) => match self.statics.read(&msg.statics, &msg.more) {
                Ok(Some(statics)) if statics.your_seat == self.binding.seat => {
                    self.statics_changed = true;
                }
                _ => self.lost = true,
            },
            Some(Msg::StateDelta(delta)) if !delta.view_frame.is_empty() => {
                self.told.extend(log_tail(&delta.log));
                match self.view.read(&delta.view_frame) {
                    Ok(Some(view)) if view.seat == self.binding.seat && view.seq == delta.seq => {
                        self.changed = true;
                    }
                    _ => self.lost = true,
                }
            }
            Some(Msg::ChoiceRequest(choice)) => match wire::decode::<Pending>(&choice.pending) {
                Ok(pending) => {
                    self.question = Some((choice.seq, Box::new(pending)));
                    self.changed = true;
                }
                Err(_) => self.lost = true,
            },
            _ => {}
        }
    }

    fn previous(&self, request: u64, decision: u64, action: [u8; 32]) -> Option<ExternalStatus> {
        if request == 0 {
            return Some(ExternalStatus::Illegal);
        }
        if let Some(old) = self.receipts.iter().find(|r| r.request == request) {
            return Some(if old.decision == decision && old.action == action {
                old.status
            } else {
                ExternalStatus::Conflict
            });
        }
        self.receipts
            .back()
            .filter(|last| request <= last.request)
            .map(|_| ExternalStatus::OutcomeUnknown)
    }

    fn record(&mut self, receipt: Receipt) {
        if self.receipts.len() == RECEIPTS {
            self.receipts.pop_front();
        }
        self.receipts.push_back(receipt);
    }

    fn publish(&mut self, anchor: Option<u64>, out: &mut Vec<ExternalEvent>) -> Result<(), String> {
        let ExternalSeat { seat, generation } = self.binding;
        if self.statics_changed {
            let statics = self
                .statics
                .statics()
                .ok_or("missing external seat roster")?;
            out.push(ExternalEvent::Static {
                seat,
                generation,
                statics: Box::new(statics.clone()),
            });
            self.statics_changed = false;
        }
        out.extend(self.told.drain(..).map(|tail| ExternalEvent::Log {
            seat,
            generation,
            tail,
        }));
        if !self.changed {
            return Ok(());
        }
        let view = self.view.view().ok_or("missing external seat view")?;
        let question = self
            .question
            .as_ref()
            .filter(|(seq, _)| *seq == view.seq)
            .map(|(_, p)| p);
        if let Some(Pending::GameOver(result)) = question.map(AsRef::as_ref) {
            out.push(ExternalEvent::Terminal {
                seat,
                generation,
                result: *result,
            });
        } else {
            let decision = match anchor {
                Some(id) => Some((
                    id,
                    question
                        .ok_or("external seat missing its current decision")?
                        .clone(),
                )),
                None => None,
            };
            out.push(ExternalEvent::State {
                seat,
                generation,
                view: Box::new(view.clone()),
                decision,
            });
        }
        self.changed = false;
        Ok(())
    }
}

impl<D: LoopDetection> LocalGame<D> {
    /// Install external chairs before the first pump, validated against the
    /// same preset the worker used to construct the session.
    ///
    /// # Errors
    /// A chair is invalid or the table has already started.
    pub fn install_external(
        &mut self,
        seats: &[ExternalSeat],
        preset: &baylee_core::preset::GamePreset,
    ) -> Result<(), String> {
        if self.statics.is_none() || !self.external.is_empty() {
            return Err("the local seats are already in play".into());
        }
        baylee_local_link::external::validate(preset, self.seat, seats)?;
        for &binding in seats {
            let mut chair = Chair::new(binding);
            chair.absorb(self.session.game_static_envelope(binding.seat));
            self.external.insert(binding.seat, chair);
        }
        Ok(())
    }

    /// Drain validated state for granted seats after a synchronous game slice.
    ///
    /// # Errors
    /// A frame could not be reconstructed even from the worker's own snapshot.
    pub fn take_external(&mut self) -> Result<Vec<ExternalEvent>, String> {
        let mut out = Vec::new();
        for (&seat, chair) in &mut self.external {
            if std::mem::take(&mut chair.lost) {
                chair.absorb(self.session.game_static_envelope(seat));
                for env in self.session.snapshot(seat) {
                    chair.absorb(env);
                }
                if chair.lost {
                    return Err("unreadable external seat snapshot".into());
                }
            }
            chair.publish(self.session.asked_at(seat), &mut out)?;
        }
        Ok(out)
    }

    /// Replace a binding before further commands run. An old generation can
    /// never regain access, even if a replacement races queued commands.
    pub fn replace_external(&mut self, binding: ExternalSeat, next: u64) {
        if let Some(chair) = self.external.get_mut(&binding.seat)
            && chair.binding == binding
            && next > binding.generation
        {
            chair.binding.generation = next;
            chair.receipts.clear();
            chair.statics_changed = true;
            chair.changed = true;
        }
    }

    /// Verify the controller, receipt and per-seat decision at the point where
    /// the engine takes the action. Its refusal leaves the current offer open.
    pub fn submit_external(
        &mut self,
        binding: ExternalSeat,
        decision: u64,
        request: u64,
        action: PlayerAction,
    ) -> ExternalEvent {
        let seat = binding.seat;
        let status = if let Some(chair) = self
            .external
            .get_mut(&seat)
            .filter(|c| c.binding == binding)
        {
            let fingerprint: [u8; 32] = Sha256::digest(wire::encode(&action)).into();
            if let Some(status) = chair.previous(request, decision, fingerprint) {
                status
            } else {
                let mut routed = None;
                let status = if self.session.asked_at(seat) != Some(decision) {
                    ExternalStatus::Stale
                } else if action.is_automation_setting()
                    || matches!(action, PlayerAction::Concede)
                        && chair.question.as_ref().and_then(|(_, p)| p.asked()) != Some(seat)
                {
                    ExternalStatus::Illegal
                } else {
                    self.session.tell_time(wall_ms());
                    routed = self.session.act_slice(seat, action, self.pump_budget).ok();
                    if routed.is_some() {
                        ExternalStatus::Accepted
                    } else {
                        ExternalStatus::Illegal
                    }
                };
                chair.record(Receipt {
                    request,
                    decision,
                    action: fingerprint,
                    status,
                });
                if let Some(routed) = routed {
                    self.absorb(routed);
                    self.take_the_record();
                }
                status
            }
        } else {
            ExternalStatus::Expired
        };
        ExternalEvent::Receipt {
            seat,
            generation: binding.generation,
            request,
            status,
        }
    }
}
