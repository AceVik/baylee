use super::*;
use crate::{
    host::DuelHost as _,
    net::{NetworkHost, SeatTicket},
};
use baylee_core::ids::PlayerId;
use baylee_protocol::v1::{self, Envelope, envelope::Msg};
use std::{net::TcpListener, sync::mpsc, thread};

fn status(generation: u64) -> SeatStatus {
    SeatStatus {
        consent: ConsentState::Ready,
        fence: Fence {
            match_id: [7; 16],
            generation,
        },
        host_id: [u8::try_from(generation).unwrap(); 16],
        origin: format!("https://host-{generation}.invalid"),
        game: Some([9; 16]),
        phase: Phase::Playing,
        head: Head {
            position: 0,
            chain: [1; 32],
        },
        clock: Some(baylee_account::ranked::replica::clock::ClockView {
            decision_secs: [Some(90), None],
            reconnect_secs: [None, None],
            running: true,
        }),
    }
}

fn answer() -> Envelope {
    Envelope {
        msg: Some(Msg::SeatSetting(v1::SeatSettingMsg { setting: vec![3] })),
    }
}

fn projection(generation: u64, head: Head) -> Envelope {
    Envelope {
        msg: Some(Msg::RankedSeatProjection(v1::RankedSeatProjection {
            generation,
            position: head.position,
            chain: head.chain.to_vec(),
            envelope: answer().encode_to_vec(),
        })),
    }
}

#[test]
fn suspending_a_protected_seat_keeps_the_same_outstanding_command() {
    let table = Table::default();
    let current = status(1);
    table.observe(current.clone());
    let mut binding = table.attach(&current).unwrap();
    binding.has_view = true;
    table.lock().shown = Some(current.head);
    let mut host = NetworkHost::new(
        SeatTicket {
            gateway: current.origin.clone(),
            game_id: "ranked-test".into(),
            seat: PlayerId::new(1),
            seat_token: String::new(),
            watch: false,
        },
        None,
    );
    host.protected = Some(binding);
    host.connection.open = true;
    host.send_input(answer());
    let Some(SeatRequest::Submit { command_id, .. }) = table.submission(Instant::now()) else {
        panic!("missing pending command")
    };
    host.suspend();
    assert!(table.needs_ticket());
    assert!(matches!(host.link(), crate::host::LinkState::RankedHold(_)));
    host.send_input(answer());
    assert!(host.outbox.is_empty() && host.pending.is_none());
    let Some(SeatRequest::Submit {
        command_id: retry, ..
    }) = table.submission(Instant::now())
    else {
        panic!("the account worker lost the pending command")
    };
    assert_eq!(retry, command_id);
}

#[test]
fn an_ambiguous_command_keeps_its_uuid_bytes_and_expected_position_across_handover() {
    let table = Table::default();
    let first = status(1);
    table.observe(first.clone());
    let mut old = table.attach(&first).unwrap();
    old.has_view = true;
    table.lock().shown = Some(first.head);
    old.enqueue(&answer());
    let now = Instant::now();
    let Some(SeatRequest::Submit {
        command_id,
        expected,
        body,
        ..
    }) = table.submission(now)
    else {
        panic!("missing submission")
    };
    table.answered(command_id, Err(Error::Unavailable), now);
    let mut next = status(2);
    next.head = Head {
        position: 1,
        chain: [2; 32],
    };
    table.observe(next.clone());
    let mut new = table.attach(&next).unwrap();
    assert!(old.decode(projection(1, first.head)).is_none());
    assert!(
        new.decode(answer()).is_none(),
        "no unwrapped mirrored gameplay"
    );
    assert!(new.decode(projection(1, next.head)).is_none());
    assert!(
        new.decode(projection(
            2,
            Head {
                position: 1,
                chain: [99; 32]
            }
        ))
        .is_none()
    );
    drop(old);
    assert!(
        new.current(),
        "old socket destructor cannot detach its replacement"
    );
    let Some(SeatRequest::Submit {
        fence,
        command_id: retry,
        expected: parent,
        body: bytes,
    }) = table.submission(now + Duration::from_secs(3))
    else {
        panic!("missing retry")
    };
    assert_eq!(
        (fence, retry, parent, bytes),
        (next.fence, command_id, expected, body)
    );
    table.answered(command_id, Ok(1), now);
    assert!(
        new.decode(projection(2, first.head)).is_none(),
        "fresh seat cannot reopen behind its receipt"
    );
    assert!(new.decode(projection(2, next.head)).is_some());
    new.has_view = true;
    table.lock().shown = Some(next.head);
    assert_eq!(new.hold(), None);
}

#[test]
fn disconnect_conflict_and_new_host_consent_never_resubmit_a_rebased_choice() {
    let table = Table::default();
    let mut first = status(1);
    table.observe(first.clone());
    let mut socket = table.attach(&first).unwrap();
    socket.has_view = true;
    table.lock().shown = Some(first.head);
    socket.enqueue(&answer());
    let now = Instant::now();
    let Some(SeatRequest::Submit { command_id, .. }) = table.submission(now) else {
        panic!("missing submission")
    };
    table.answered(command_id, Err(Error::Conflict), now);
    assert!(table.submission(now).is_none());
    assert!(!table.has_submission(now));
    table.observe(first.clone());
    assert!(table.submission(now).is_none());
    assert!(table.needs_ticket());
    assert!(!socket.current());
    first.consent = ConsentState::Needed;
    table.observe(first.clone());
    assert!(!table.needs_ticket());
    assert!(table.submission(now).is_none());
}

/// The host changed while the choice was on its way. It is still the answer to
/// the question at that head, so it is sent again as it was, once play goes on.
#[test]
fn a_choice_refused_for_its_generation_is_sent_again_in_the_next_one() {
    for moved in [false, true] {
        let table = Table::default();
        let first = status(1);
        table.observe(first.clone());
        let mut socket = table.attach(&first).unwrap();
        socket.has_view = true;
        table.lock().shown = Some(first.head);
        socket.enqueue(&answer());
        let now = Instant::now();
        let Some(SeatRequest::Submit {
            command_id,
            expected,
            body,
            ..
        }) = table.submission(now)
        else {
            panic!("missing submission")
        };
        table.answered(command_id, Err(Error::Conflict), now);

        let mut next = status(2);
        next.phase = Phase::Paused;
        if moved {
            next.head.position += 1;
        }
        table.observe(next.clone());
        assert!(table.submission(now).is_none(), "the match is paused");
        next.phase = Phase::Playing;
        table.observe(next.clone());
        let again = table.submission(now);
        if moved {
            assert!(again.is_none(), "another question by now");
        } else {
            let Some(SeatRequest::Submit {
                fence,
                expected: parent,
                command_id: same,
                body: bytes,
            }) = again
            else {
                panic!("missing the same choice")
            };
            assert_eq!(
                (fence, parent, same, bytes),
                (next.fence, expected, command_id, body)
            );
        }
        assert!(table.needs_ticket(), "the new host is dialled either way");
    }
}

/// Central had taken the first attempt, and only its answer was lost. Its
/// certificate comes between the refusal and the next attempt. That attempt is
/// the same command for the same head, so Central answers with the receipt of
/// the first, and nothing is left to send.
#[test]
fn a_choice_certified_between_its_refusal_and_the_next_attempt_counts_once() {
    let table = Table::default();
    let first = status(1);
    table.observe(first.clone());
    let mut socket = table.attach(&first).unwrap();
    socket.has_view = true;
    table.lock().shown = Some(first.head);
    socket.enqueue(&answer());
    let start = Instant::now();
    let sent = |now| match table.submission(now) {
        Some(SeatRequest::Submit {
            fence,
            expected,
            command_id,
            body,
        }) => Some((fence, (expected, command_id, body))),
        None => None,
        Some(_) => panic!("not a submission"),
    };
    let (_, choice) = sent(start).unwrap();
    table.answered(choice.1, Err(Error::Unavailable), start);
    let later = start + Duration::from_secs(2);
    assert_eq!(sent(later), Some((first.fence, choice.clone())));
    table.answered(choice.1, Err(Error::Conflict), later);

    let mut next = status(2);
    table.observe(next.clone());
    next.head.position += 1;
    table.observe(next.clone());
    assert_eq!(sent(later), Some((next.fence, choice.clone())));
    table.answered(choice.1, Ok(next.head.position), later);
    assert_eq!(table.lock().acknowledged, next.head.position);
    table.observe(next);
    assert_eq!(sent(later + Duration::from_secs(60)), None);
}

#[test]
fn the_ranked_relay_uses_only_a_fixed_trusted_socket_path() {
    assert_eq!(
        socket_url("https://central.invalid:444").unwrap(),
        "wss://central.invalid:444/v1/ranked/socket"
    );
    for invalid in [
        "http://example.org",
        "https://user@central.invalid",
        "https://central.invalid?ticket=x",
        "https://central.invalid/path",
        "ws://127.0.0.1",
    ] {
        assert!(socket_url(invalid).is_err(), "{invalid}");
    }
}

#[test]
fn losing_the_link_blocks_input_but_does_not_grant_a_clock_pause() {
    let active = PlayerId::new(0);
    let mut status = status(1);
    let tables = [Table::default(), Table::default()];
    let mut seats = tables.each_ref().map(|table| {
        table.observe(status.clone());
        let mut socket = table.attach(&status).unwrap();
        assert_eq!(socket.hold(), Some(Phrase::RankedHostHold));
        socket.has_view = true;
        table.lock().shown = Some(status.head);
        let mut duel = crate::Duel::default();
        duel.sync_ranked_clocks(active, &socket.clocks(false).unwrap());
        (socket, duel)
    });

    tables[0].unavailable();
    assert_eq!(seats[0].0.hold(), Some(Phrase::RankedHostHold));
    assert_eq!(seats[1].0.hold(), None);
    seats[0].0.enqueue(&answer());
    assert!(tables[0].submission(Instant::now()).is_none());
    for (socket, duel) in &mut seats {
        duel.link_note = socket.hold().map(crate::LinkNote::just);
        assert!(!duel.clock_paused());
        duel.tell_the_time(Duration::from_secs(4));
        assert_eq!(duel.clock.shown(), Some(86));
        assert_eq!(duel.seat_clocks.shown(active), Some(86));
    }

    status.phase = Phase::Paused;
    status.clock.as_mut().unwrap().running = false;
    for (table, (socket, duel)) in tables.iter().zip(&mut seats) {
        table.observe(status.clone());
        assert_eq!(socket.hold(), Some(Phrase::RankedVerifierHold));
        duel.link_note = socket.hold().map(crate::LinkNote::just);
        assert!(duel.clock_paused());
        table.unavailable();
        assert_eq!(socket.hold(), Some(Phrase::RankedHostHold));
    }
    status.phase = Phase::Disputed;
    for (table, (socket, _)) in tables.iter().zip(&seats) {
        table.observe(status.clone());
        assert_eq!(socket.hold(), Some(Phrase::RankedReviewHold));
    }
}

#[test]
fn protected_clocks_pause_without_a_standin_and_only_certified_presence_renews() {
    let table = Table::default();
    let mut status = status(1);
    table.observe(status.clone());
    let mut socket = table.attach(&status).unwrap();
    let now = Instant::now();
    socket.connection(true);
    assert!(table.take_presence(now).is_none());
    socket.has_view = true;
    socket.connection(true);
    assert_eq!(table.take_presence(now), Some((status.fence, true)));
    assert!(table.take_presence(now + Duration::from_secs(3)).is_none());
    assert_eq!(
        table.take_presence(now + Duration::from_secs(4)),
        Some((status.fence, true))
    );
    status.phase = Phase::Paused;
    let clock = status.clock.as_mut().unwrap();
    clock.running = false;
    clock.reconnect_secs = [None, Some(0)];
    table.observe(status);
    assert_eq!(socket.hold(), Some(Phrase::RankedVerifierHold));
    let me = PlayerId::new(0);
    let mut duel = crate::Duel::default();
    duel.sync_ranked_clocks(me, &socket.clocks(false).unwrap());
    assert!(duel.clock_paused());
    assert_eq!(duel.clock.shown(), Some(90));
    assert_eq!(duel.seat_clocks.shown(me), Some(90));
    assert_eq!(
        duel.lost_seats.ranked_banner(me),
        Some(baylee_client_core::lostbanner::Banner::RankedExpired)
    );
    socket.lost();
    assert_eq!(
        table
            .take_presence(now + Duration::from_secs(5))
            .map(|(_, connected)| connected),
        Some(false)
    );
}

#[test]
fn central_receives_the_single_use_ticket_in_the_first_binary_frame_in_both_modes() {
    use tungstenite::handshake::server::{Request, Response};
    for phase in [Phase::Single, Phase::Playing] {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let (send, receive) = mpsc::sync_channel(1);
        let server = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut socket =
                tungstenite::accept_hdr(stream, |request: &Request, response: Response| {
                    assert_eq!(request.uri().to_string(), "/v1/ranked/socket");
                    assert!(request.headers().get("authorization").is_none());
                    Ok(response)
                })
                .unwrap();
            let tungstenite::Message::Binary(first) = socket.read().unwrap() else {
                panic!("binary ticket expected")
            };
            send.send(first).unwrap();
        });
        let table = Table::default();
        let mut status = status(1);
        status.phase = phase;
        table.observe(status.clone());
        let secret = "ac".repeat(32);
        let mut host = NetworkHost::ranked(
            SeatTicket {
                gateway: origin,
                game_id: "public-test-game".into(),
                seat: PlayerId::new(1),
                seat_token: secret.clone(),
                watch: false,
            },
            table.attach(&status).unwrap(),
        )
        .unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            host.poll();
            if let Ok(first) = receive.try_recv() {
                assert_eq!(first.as_ref(), secret.as_bytes());
                break;
            }
            assert!(Instant::now() < deadline, "relay handshake timed out");
            thread::sleep(Duration::from_millis(4));
        }
        server.join().unwrap();
        assert_eq!(host.seat_token(), None);
    }
}

/// While something is downloaded beside a ranked game, the socket's own ping
/// says how the line is: Central relays it and the gateway answers, where two
/// engines that mirror the game would answer no clock probe.
#[test]
fn a_ranked_tables_line_is_measured_by_the_sockets_own_ping() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        let mut socket = tungstenite::accept(listener.accept().unwrap().0).unwrap();
        // The ticket first, whatever is measured. Then every read answers the
        // ping before it.
        assert!(socket.read().unwrap().is_binary());
        while socket.read().is_ok() {
            let _ = socket.flush();
        }
    });
    let table = Table::default();
    let status = status(1);
    table.observe(status.clone());
    let mut host = NetworkHost::ranked(
        SeatTicket {
            gateway: origin,
            game_id: "public-test-game".into(),
            seat: PlayerId::new(1),
            seat_token: "ac".repeat(32),
            watch: false,
        },
        table.attach(&status).unwrap(),
    )
    .unwrap();
    host.measure(true);
    let deadline = Instant::now() + Duration::from_secs(20);
    while !host.connection.open {
        host.poll();
        assert!(Instant::now() < deadline, "no connection");
        thread::sleep(Duration::from_millis(2));
    }
    host.poll();
    assert_eq!(
        host.late_ms(),
        Some(0),
        "nothing before the seat is attached"
    );
    let now = host.now_ms();
    host.heartbeat.view(now);
    // A second later the next ping leaves, and its answer is read `ms` after.
    let beat = |host: &mut NetworkHost, ms: u64| {
        host.clock_origin -= Duration::from_secs(1);
        host.poll();
        host.clock_origin -= Duration::from_millis(ms);
        while host.pulse.waits() {
            assert!(Instant::now() < deadline, "no answer");
            thread::sleep(Duration::from_millis(2));
            host.poll();
        }
    };
    beat(&mut host, 0);
    assert_eq!(host.late_ms(), None, "one answer is no measure");
    beat(&mut host, 0);
    assert!(host.late_ms().is_some_and(|late| late < 300));
    beat(&mut host, 500);
    beat(&mut host, 500);
    assert!(host.late_ms().is_some_and(|late| late >= 400));
    beat(&mut host, 0);
    assert!(host.late_ms().is_some_and(|late| late < 300), "well again");
    assert!(host.outbox.is_empty(), "the engines are asked nothing");
    host.measure(false);
    host.poll();
    assert_eq!(host.late_ms(), Some(0));
    drop(host);
    server.join().unwrap();
}

/// A host with an open socket that has brought a view, for the seat `table`
/// stands at.
fn seated(table: &Table, current: &SeatStatus) -> NetworkHost {
    table.observe(current.clone());
    let mut binding = table.attach(current).unwrap();
    binding.has_view = true;
    table.lock().shown = Some(current.head);
    let mut host = NetworkHost::new(
        SeatTicket {
            gateway: current.origin.clone(),
            game_id: "ranked-test".into(),
            seat: PlayerId::new(1),
            seat_token: String::new(),
            watch: false,
        },
        None,
    );
    host.protected = Some(binding);
    host.connection.open = true;
    host.clock_open = false;
    host.heartbeat.view(0);
    host.outbox.clear();
    host
}

/// A change of network leaves a socket open that brings nothing any more.
/// At a table of two hosts Central's status, which comes another way, shows
/// that the match went on: the seat is dialled again instead of waiting with
/// its clock running.
#[test]
fn a_socket_that_stops_bringing_certified_moves_is_dialled_again() {
    let table = Table::default();
    let mut current = status(1);
    let mut host = seated(&table, &current);
    let start = Instant::now();
    let overdue = |host: &NetworkHost, at| host.protected.as_ref().unwrap().overdue(at);

    let long = start + 100 * OVERDUE;
    assert!(!overdue(&host, long), "a player may think for long");
    current.head.position = 1;
    table.observe(current.clone());
    assert!(!overdue(&host, start), "the move is on its way");
    assert!(!overdue(&host, start + OVERDUE - Duration::from_millis(1)));
    assert!(overdue(&host, start + OVERDUE));

    // It came, late: nothing is overdue, and the next one has its own time.
    table.lock().shown = Some(current.head);
    assert!(!overdue(&host, start + OVERDUE));
    current.head.position = 2;
    table.observe(current.clone());
    assert!(!overdue(&host, start + OVERDUE));

    table.lock().behind = Some((1, start.checked_sub(OVERDUE).unwrap()));
    host.check_transport();
    assert!(table.needs_ticket(), "the seat asks for a socket again");
}

/// A table of one host: its engine echoes a clock probe through the relay,
/// so the seat asks as any other seat does and gives up as it does.
#[test]
fn a_silent_socket_to_a_single_host_is_probed_and_then_dialled_again() {
    let table = Table::default();
    let mut current = status(1);
    current.phase = Phase::Single;
    let mut host = seated(&table, &current);
    let long_ago = |secs| {
        Instant::now()
            .checked_sub(Duration::from_secs(secs))
            .unwrap()
    };

    host.clock_origin = long_ago(5);
    host.check_transport();
    assert!(host.outbox.is_empty(), "nothing is asked of a fresh line");
    host.clock_origin = long_ago(11);
    host.check_transport();
    assert!(matches!(
        host.outbox.as_slice(),
        [Envelope {
            msg: Some(Msg::ClockProbe(_))
        }]
    ));
    assert!(!table.needs_ticket(), "the answer has its time");
    host.clock_origin = long_ago(22);
    host.check_transport();
    assert!(table.needs_ticket());
}
