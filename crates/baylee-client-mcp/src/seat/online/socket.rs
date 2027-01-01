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

#[derive(Default)]
pub(in crate::seat) struct PlayCounts {
    pub(in crate::seat) counts: Counts,
    pub(in crate::seat) failure: Option<Failure>,
    /// The mind the runner declared for the seat, if any.
    pub(in crate::seat) declared: Option<v1::SeatMind>,
    newest_decision: Option<u64>,
    /// How long one question may stay open before the seat is given up.
    pub(in crate::seat) answer: Option<Duration>,
    /// When the open question was asked first, on whichever connection.
    asked: Option<tokio::time::Instant>,
}

impl PlayCounts {
    /// When the open question has been open for too long.
    fn overdue(&self) -> Option<tokio::time::Instant> {
        Some(self.asked? + self.answer?)
    }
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
                        if handle_receipt(table, binding, pending, receipt, &mut counts.counts) {
                            counts.asked = None;
                        }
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
            () = tokio::time::sleep_until(counts.overdue().unwrap_or_else(tokio::time::Instant::now)),
                if pending.is_none() && counts.overdue().is_some() =>
            {
                counts.failure = Some(Failure::Silent);
                return Ok(OnlinePhase::Failed);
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
        Some(HostMessage::View(view, told)) if view.seat == seat => {
            if let Some(tail) = told {
                table.events([ExternalEvent::Log {
                    seat,
                    generation,
                    tail,
                }]);
            }
            counts.counts.turns = view.turn;
            if view.awaiting != Some(seat) && !view.deciding.contains(seat) {
                table.withdraw_offer(seat.get(), None);
                counts.asked = None;
            }
            *latest = Some(view);
        }
        Some(HostMessage::View(_, _)) => return Err(()),
        Some(HostMessage::Choice(pending, _)) => {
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
                    counts.asked = Some(tokio::time::Instant::now());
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

/// Passes a receipt on, and says whether it closes the question.
fn handle_receipt(
    table: &Table,
    binding: ExternalSeat,
    pending: &mut Option<v1::GuardedAction>,
    receipt: &v1::ActionReceipt,
    counts: &mut Counts,
) -> bool {
    let Some(action) = pending.take_if(|action| action.request_id == receipt.request_id) else {
        return false;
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
    status == ExternalStatus::Accepted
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

#[cfg(all(test, feature = "hosted-http"))]
mod patience_tests {
    use super::*;
    use baylee_client_core::test_support::ViewBuilder;
    use baylee_core::{ids::PlayerId, mana::ManaColor};
    use tokio::net::{TcpListener, TcpStream};
    use tokio_tungstenite::WebSocketStream;

    /// The way to a table that lets this seat dial once.
    struct Once(Option<String>);

    impl Transport for Once {
        fn hold_for(&mut self, _: Window) {}

        async fn connect(&mut self) -> anyhow::Result<Option<Socket>> {
            let Some(address) = self.0.take() else {
                return Ok(None);
            };
            Ok(Some(tokio_tungstenite::connect_async(address).await?.0))
        }

        fn room_closed(&mut self) -> impl Future<Output = bool> + Send {
            std::future::ready(false)
        }

        fn selected_deck(
            &self,
        ) -> impl Future<Output = anyhow::Result<Option<baylee_seat::mind::DeckList>>> + Send
        {
            std::future::ready(Ok(None))
        }

        fn reporter(&self) -> Option<baylee_seat::link::Reporter<'_>> {
            None
        }

        fn seat_secret(&self) -> &'static str {
            ""
        }

        fn dials(&self) -> u32 {
            1
        }
    }

    async fn say(table: &mut WebSocketStream<TcpStream>, msg: Msg) {
        let frame = Envelope { msg: Some(msg) }.encode_to_vec();
        table.send(Message::Binary(frame.into())).await.unwrap();
    }

    /// Asks seat 1 the question `decision`.
    async fn ask(table: &mut WebSocketStream<TcpStream>, decision: u64) {
        let seat = PlayerId::new(1);
        let mut view = ViewBuilder::new(2).build();
        (view.seq, view.seat, view.awaiting) = (decision, seat, Some(seat));
        say(
            table,
            Msg::StateDelta(v1::StateDelta {
                game_id: "test-game".into(),
                seq: view.seq,
                view_frame: baylee_view::ViewFrame::snapshot_of(&view),
                log: Vec::new(),
            }),
        )
        .await;
        let pending = Pending::ChooseColor {
            player: seat,
            options: vec![ManaColor::Red, ManaColor::Green],
        };
        say(
            table,
            Msg::ChoiceRequest(v1::ChoiceRequest {
                decision_id: Some(decision),
                game_id: "test-game".into(),
                seq: view.seq,
                pending: baylee_core::wire::encode(&pending),
                context: Vec::new(),
            }),
        )
        .await;
    }

    /// Plays a seat that answers nothing at a table that asks `questions`
    /// times, 400 ms apart; whether it gave up within `wait`, after how long,
    /// and why.
    async fn silent(
        questions: u64,
        answer: Option<Duration>,
        wait: Duration,
    ) -> (bool, Duration, Option<Failure>, u32) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = format!("ws://{}", listener.local_addr().unwrap());
        let host = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut table = tokio_tungstenite::accept_async(stream).await.unwrap();
            for decision in 1..=questions {
                ask(&mut table, decision).await;
                tokio::time::sleep(Duration::from_millis(400)).await;
            }
            while let Some(Ok(_)) = table.next().await {}
        });
        let (table, binding) = Table::hosted(1, None);
        let mut counts = PlayCounts {
            answer,
            ..PlayCounts::default()
        };
        let began = tokio::time::Instant::now();
        let mut link = Once(Some(address));
        let played = tokio::time::timeout(
            wait,
            play_counted(&mut link, &table, binding.external(), &mut counts),
        )
        .await;
        host.abort();
        (
            played.is_ok(),
            began.elapsed(),
            counts.failure,
            counts.counts.decisions,
        )
    }

    /// A model that leaves a question open gives its seat up in time for the
    /// next one; each question has its own time, and one that nobody follows
    /// is left to the table's clock.
    #[tokio::test]
    async fn a_question_left_open_ends_the_seat_only_where_another_follows() {
        let patience = Some(Duration::from_secs(1));
        let short = Duration::from_secs(4);
        let (left, unfollowed, unasked) = tokio::join!(
            silent(3, patience, Duration::from_secs(60)),
            silent(1, None, short),
            silent(0, patience, short),
        );
        let (gave_up, after, why, asked) = left;
        assert!(gave_up && matches!(why, Some(Failure::Silent)), "{after:?}");
        assert_eq!(asked, 3);
        assert!(after >= Duration::from_millis(1_800), "{after:?}");

        let (gave_up, _, why, asked) = unfollowed;
        assert!(!gave_up && why.is_none() && asked == 1);
        let (gave_up, _, why, _) = unasked;
        assert!(!gave_up && why.is_none(), "nothing was asked");
    }
}
