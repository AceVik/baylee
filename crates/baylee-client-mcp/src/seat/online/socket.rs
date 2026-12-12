//! Adapt only projected game frames to the local game-seat tools.
use super::{OnlinePhase, Table};
use crate::seat::Command;
use baylee_client_core::reconnect::Window;
use baylee_engine::choice::Pending;
use baylee_local_link::{
    HostMessage,
    envelopes::{SeatViews, host_message},
    external::{ExternalEvent, ExternalSeat, ExternalStatus},
};
use baylee_protocol::v1::{self, Envelope, envelope::Msg};
use baylee_seat::{
    link::{Socket, Table as Transport},
    ranked::mcp::{Counts, Failure},
};
use futures_util::{SinkExt as _, StreamExt as _};
use prost::Message as _;
use std::time::Duration;
use tokio_tungstenite::tungstenite::Message;

pub(super) async fn play(
    link: &mut impl Transport,
    table: &Table,
    binding: ExternalSeat,
) -> OnlinePhase {
    play_counted(link, table, binding, &mut PlayCounts::default()).await
}

#[derive(Default)]
pub(in crate::seat) struct PlayCounts {
    pub(in crate::seat) counts: Counts,
    pub(in crate::seat) failure: Option<Failure>,
    /// The mind the runner declared for the seat, if any.
    pub(in crate::seat) declared: Option<v1::SeatMind>,
    newest_decision: Option<u64>,
}

pub(in crate::seat) async fn play_counted(
    link: &mut impl Transport,
    table: &Table,
    binding: ExternalSeat,
    counts: &mut PlayCounts,
) -> OnlinePhase {
    let mut pending = None;
    loop {
        let Ok(Some(mut socket)) = link.connect().await else {
            return OnlinePhase::Failed;
        };
        let result = attached(&mut socket, link, table, binding, &mut pending, counts).await;
        table.withdraw_offer(binding.seat.get(), None);
        match result {
            Ok(phase) => return phase,
            Err(()) if link.room_closed().await => return OnlinePhase::Failed,
            Err(()) => tokio::time::sleep(Duration::from_millis(250)).await,
        }
    }
}

/// The mind the seat declares: the runner's declared one when the protocol
/// accepts it, else an MCP companion's.
fn seat_mind(declared: Option<&v1::SeatMind>) -> v1::SeatMind {
    declared
        .filter(|mind| baylee_protocol::mind::fault(mind).is_none())
        .cloned()
        .unwrap_or_else(|| v1::SeatMind {
            kind: v1::seat_mind::Kind::Mcp.into(),
            ..Default::default()
        })
}

async fn attached(
    socket: &mut Socket,
    link: &mut impl Transport,
    table: &Table,
    binding: ExternalSeat,
    pending: &mut Option<v1::GuardedAction>,
    counts: &mut PlayCounts,
) -> Result<OnlinePhase, ()> {
    send(socket, Msg::SeatMind(seat_mind(counts.declared.as_ref()))).await?;
    send(socket, Msg::SeatReady(v1::SeatReady {})).await?;
    let mut reader = SeatViews::default();
    let mut view = None;
    let mut opened = false;
    let mut commands = tokio::time::interval(Duration::from_millis(30));
    commands.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut ping = tokio::time::interval(Duration::from_secs(20));
    loop {
        tokio::select! {
            frame = socket.next() => {
                let frame = frame.ok_or(())?.map_err(|_| ())?;
                let Some(envelope) = decode(frame)? else { continue };
                match envelope.msg.as_ref() {
                    Some(Msg::Curtain(_)) if !opened => {
                        opened = true;
                        if let Some(action) = pending {
                            send(socket, Msg::GuardedAction(action.clone())).await?;
                        }
                    }
                    Some(Msg::ActionReceipt(receipt)) => {
                        handle_receipt(table, binding, pending, receipt, &mut counts.counts);
                        continue;
                    }
                    Some(Msg::HelloAck(hello)) if !hello.compatible => {
                        counts.failure = Some(Failure::Compatibility);
                        return Ok(OnlinePhase::Failed);
                    }
                    Some(Msg::GameClosed(_)) => {
                        counts.failure = Some(Failure::Closed);
                        return Ok(OnlinePhase::Failed);
                    }
                    _ => {}
                }
                if let Some(phase) = project(envelope, &mut reader, &mut view, link, table, binding, counts)? {
                    if let Some(inflight) = pending.as_ref() {
                        handle_receipt(table, binding, pending, &v1::ActionReceipt {
                            request_id: inflight.request_id,
                            status: v1::ActionStatus::OutcomeUnknown as i32,
                        }, &mut counts.counts);
                    }
                    return Ok(phase);
                }
                if reader.take_lost() {
                    table.withdraw_offer(binding.seat.get(), None);
                    send(socket, Msg::Resume(v1::ResumeGame::default())).await?;
                }
            }
            _ = commands.tick(), if opened && pending.is_none() => {
                if let Some(command) = table.take_command() {
                    let Some(action) = action_for(binding, command) else { continue };
                    *pending = Some(action.clone());
                    send(socket, Msg::GuardedAction(action)).await?;
                }
            }
            _ = ping.tick() => {
                socket.send(Message::Ping("".into())).await.map_err(|_| ())?;
            }
        }
    }
}

fn decode(frame: Message) -> Result<Option<Envelope>, ()> {
    match frame {
        Message::Binary(bytes) => Envelope::decode(bytes).map(Some).map_err(|_| ()),
        Message::Close(_) => Err(()),
        _ => Ok(None),
    }
}

fn project(
    envelope: Envelope,
    reader: &mut SeatViews,
    latest: &mut Option<Box<baylee_view::PlayerView>>,
    link: &mut impl Transport,
    table: &Table,
    ExternalSeat { seat, generation }: ExternalSeat,
    counts: &mut PlayCounts,
) -> Result<Option<OnlinePhase>, ()> {
    let choice = match envelope.msg.as_ref() {
        Some(Msg::ChoiceRequest(choice)) => Some((choice.seq, choice.decision_id)),
        _ => None,
    };
    match host_message(envelope, reader) {
        Some(HostMessage::Static(statics)) => {
            link.hold_for(Window::of(Some(&statics)));
            table.events([ExternalEvent::Static {
                seat,
                generation,
                statics,
            }]);
        }
        Some(HostMessage::View(view, _)) if view.seat == seat => {
            counts.counts.turns = view.turn;
            if view.awaiting != Some(seat) && !view.deciding.contains(seat) {
                table.withdraw_offer(seat.get(), None);
            }
            *latest = Some(view);
        }
        Some(HostMessage::View(_, _)) => return Err(()),
        Some(HostMessage::Choice(pending)) => {
            if let Pending::GameOver(result) = *pending {
                table.events([ExternalEvent::Terminal {
                    seat,
                    generation,
                    result,
                }]);
                return Ok(Some(OnlinePhase::Ended));
            }
            // A view sequence alone cannot anchor an answer. End safely on
            // an older game engine that has no guarded decisions.
            let Some((seq, Some(decision))) = choice else {
                counts.failure = Some(Failure::Decision);
                return Ok(Some(OnlinePhase::Failed));
            };
            if let Some(view) = latest.as_ref().filter(|view| view.seq == seq) {
                if counts
                    .newest_decision
                    .is_none_or(|previous| decision > previous)
                {
                    counts.newest_decision = Some(decision);
                    counts.counts.decisions = counts.counts.decisions.saturating_add(1);
                }
                table.events([ExternalEvent::State {
                    seat,
                    generation,
                    view: view.clone(),
                    decision: Some((decision, pending)),
                }]);
            }
        }
        _ => {}
    }
    Ok(None)
}

fn action_for(binding: ExternalSeat, command: Command) -> Option<v1::GuardedAction> {
    let Command::Submit {
        seat,
        generation,
        decision,
        request,
        action,
    } = command
    else {
        return None;
    };
    (seat == binding.seat && generation == binding.generation).then(|| v1::GuardedAction {
        decision_id: decision,
        request_id: request,
        action: baylee_core::wire::encode(&action),
    })
}

fn handle_receipt(
    table: &Table,
    binding: ExternalSeat,
    pending: &mut Option<v1::GuardedAction>,
    receipt: &v1::ActionReceipt,
    counts: &mut Counts,
) {
    let Some(action) = pending.take_if(|action| action.request_id == receipt.request_id) else {
        return;
    };
    let status = match receipt.status() {
        v1::ActionStatus::Accepted => ExternalStatus::Accepted,
        v1::ActionStatus::Illegal => ExternalStatus::Illegal,
        v1::ActionStatus::Stale => ExternalStatus::Stale,
        v1::ActionStatus::Conflict => ExternalStatus::Conflict,
        v1::ActionStatus::OutcomeUnknown | v1::ActionStatus::Unspecified => {
            ExternalStatus::OutcomeUnknown
        }
    };
    match status {
        ExternalStatus::Accepted => counts.accepted = counts.accepted.saturating_add(1),
        ExternalStatus::Illegal | ExternalStatus::Stale | ExternalStatus::Conflict => {
            counts.refused = counts.refused.saturating_add(1);
        }
        ExternalStatus::Expired | ExternalStatus::OutcomeUnknown => {}
    }
    if matches!(
        status,
        ExternalStatus::Accepted | ExternalStatus::Stale | ExternalStatus::OutcomeUnknown
    ) {
        table.withdraw_offer(binding.seat.get(), Some(action.decision_id));
    }
    table.events([ExternalEvent::Receipt {
        seat: binding.seat,
        generation: binding.generation,
        request: receipt.request_id,
        status,
    }]);
}

async fn send(socket: &mut Socket, msg: Msg) -> Result<(), ()> {
    socket
        .send(Message::Binary(
            Envelope { msg: Some(msg) }.encode_to_vec().into(),
        ))
        .await
        .map_err(|_| ())
}

#[cfg(test)]
mod declaration_tests {
    use super::*;

    fn mind(kind: v1::seat_mind::Kind, model: &str) -> v1::SeatMind {
        v1::SeatMind {
            kind: kind.into(),
            provider: "codex".to_owned(),
            model: model.to_owned(),
            ..Default::default()
        }
    }

    #[test]
    fn the_seat_declares_the_runners_mind_only_when_the_protocol_accepts_it() {
        let plain = seat_mind(None);
        assert_eq!(plain.kind, i32::from(v1::seat_mind::Kind::Mcp));
        let declared = mind(v1::seat_mind::Kind::LlmCli, "gpt-6.1-terra");
        assert_eq!(seat_mind(Some(&declared)), declared);
        let refused = mind(v1::seat_mind::Kind::LlmCli, "https://x.invalid/m");
        assert_eq!(seat_mind(Some(&refused)), plain);
    }
}
