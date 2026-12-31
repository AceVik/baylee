use super::super::tests::host;
use super::*;

fn poll(generation: u64) -> Job {
    Job::Poll {
        own: "0007".into(),
        device: "synthetic".into(),
        after: 0,
        generation,
        metadata: true,
    }
}
fn answer(generation: u64) -> Reply {
    let mut snapshot = wire::Snapshot::default();
    snapshot.blocked.push(wire::Person {
        tag: "0009".into(),
        handle: "Stale#0009".into(),
        guest: false,
    });
    Reply::Poll {
        generation,
        metadata: Metadata::Read(Box::new(snapshot)),
        keys: Some(vec![]),
        messages: vec![],
        after: 99,
        more: false,
    }
}
/// The same read, its contacts refused while its inbox was served.
fn unreadable(generation: u64) -> Reply {
    let mut reply = answer(generation);
    if let Reply::Poll { metadata, .. } = &mut reply {
        *metadata = Metadata::Unreadable;
    }
    reply
}

#[test]
fn a_profile_correction_needs_a_new_valid_tag_and_the_same_account_worker() {
    assert!(worker::changed_tag("0007", "Player#1337"));
    for profile in ["Other#0007", "Player", "Player#0000", "Player#ffffffff"] {
        assert!(!worker::changed_tag("0007", profile));
    }
    for same_account in [true, false] {
        let mut host = host();
        let bridge = host.central.as_mut().unwrap();
        let epoch = bridge.handle.library_epoch();
        let connect = bridge.jobs.pop_front().unwrap();
        complete(
            &mut host,
            connect,
            Ok(Reply::ProfileChanged("Player#1337".into())),
            100,
        );
        let current = if same_account {
            epoch
        } else {
            epoch.wrapping_add(1)
        };
        assert_eq!(
            super::super::refreshed_profile(&mut host, || Some(current)).as_deref(),
            same_account.then_some("Player#1337"),
        );
        assert!(super::super::refreshed_profile(&mut host, || Some(epoch)).is_none());
    }
}

#[test]
fn a_refused_chat_registration_still_loads_incoming_requests_without_opening_chat() {
    let mut host = host();
    let connect = host.central.as_mut().unwrap().jobs.pop_front().unwrap();
    complete(&mut host, connect, Err(Error::Conflict), 100);
    tick(&mut host, 2100);
    let bridge = host.central.as_mut().unwrap();
    let job = bridge.jobs.pop_front().expect("an account read");
    let Job::Contacts { generation } = job else {
        panic!("no inbox request before the device is registered");
    };
    let mut snapshot = wire::Snapshot::default();
    for tag in ["0008", "0009"] {
        snapshot.incoming.push(wire::Person {
            tag: tag.into(),
            handle: format!("Player#{tag}"),
            guest: false,
        });
    }
    complete(
        &mut host,
        job,
        Ok(Reply::Contacts {
            generation,
            snapshot,
        }),
        2200,
    );
    assert!(host.central_contacts_loaded());
    assert_eq!(host.machine().unwrap().friends().incoming.len(), 2);
    tick(&mut host, 2300);
    let bridge = host.central.as_ref().unwrap();
    assert!(
        bridge.jobs.is_empty(),
        "bounded by the normal metadata timer"
    );
    assert!(!bridge.ready && !bridge.welcomed && !bridge.game_registered());
    assert!(bridge.game_registration.is_none());
    assert_eq!(bridge.cursor, 0);

    host.act(baylee_client_core::social::Intent::Accept { tag: "0008".into() });
    assert!(matches!(
        host.central.as_ref().unwrap().jobs.front(),
        Some(Job::Http { tag: HttpTag::Friendship(tag), .. }) if tag == "0008"
    ));
}

#[test]
fn a_late_contacts_only_read_cannot_reopen_a_paused_session() {
    let mut host = host();
    let bridge = host.central.as_mut().unwrap();
    let generation = bridge.generation;
    bridge.jobs.clear();
    assert!(bridge.queue(Job::Contacts { generation }));
    bridge.pause();
    assert!(bridge.jobs.is_empty());
    bridge.resume();
    complete(
        &mut host,
        Job::Contacts { generation },
        Ok(Reply::Contacts {
            generation,
            snapshot: wire::Snapshot::default(),
        }),
        100,
    );
    assert!(!host.central_contacts_loaded());
}

#[test]
fn adventure_waits_for_actual_central_blocks_even_after_a_welcome() {
    let mut host = host();
    host.central.as_mut().unwrap().welcomed = true;
    assert!(!host.central_contacts_loaded());
    complete(&mut host, poll(0), Ok(unreadable(0)), 1);
    assert!(!host.central_contacts_loaded());
    complete(&mut host, poll(0), Ok(answer(0)), 2);
    assert!(host.central_contacts_loaded());
    assert!(host.machine().unwrap().contacts().is_blocked("0009"));
    host.central.as_mut().unwrap().pause();
    assert!(!host.central_contacts_loaded());
}

#[test]
fn only_a_refused_contacts_read_is_taken_for_one_this_build_cannot_read() {
    let read =
        |result| worker::judged(result).map(|metadata| matches!(metadata, Metadata::Unreadable));
    assert_eq!(read(Err(Error::Rejected)), Ok(true));
    assert_eq!(read(Ok(wire::Snapshot::default())), Ok(false));
    for error in [
        Error::Unavailable,
        Error::Busy,
        Error::Conflict,
        Error::TermsRequired,
        Error::UpdateRequired,
    ] {
        assert_eq!(read(Err(error)), Err(error), "{error:?} keeps its own way");
    }
}

/// Seen on 26.11.2026: a build pinned to an older Central could not read the
/// group list once its account had a group (Central had added `admin` to a
/// member), and every read after that ended the chat for good, a new sign-in
/// included.
#[test]
fn contacts_this_build_cannot_read_leave_the_session_and_the_ones_read_last() {
    let mut host = host();
    complete(&mut host, poll(0), Ok(answer(0)), 100);
    complete(&mut host, poll(0), Ok(unreadable(0)), 200);
    assert!(host.machine.is_some(), "the chat goes on");
    assert!(!host.vault.attempted, "no sign-in is taken for refused");
    let bridge = host.central.as_mut().expect("the session stands");
    assert_eq!(
        bridge.personal.blocked.len(),
        1,
        "the contacts read last stay"
    );
    assert_eq!(bridge.cursor, 99, "the inbox read beside it counts");
    assert_eq!(
        bridge.metadata_at,
        200 + LIVE_POLL_MS,
        "asked again a minute on"
    );
    bridge.jobs.clear();
    bridge.ready = true;
    bridge.welcomed = true;
    tick(&mut host, 2200);
    assert!(
        matches!(
            host.central.as_ref().unwrap().jobs.front(),
            Some(Job::Poll {
                metadata: false,
                ..
            })
        ),
        "the inbox is still read, without the contacts"
    );
}
#[test]
fn a_late_inbox_cannot_overwrite_a_restarted_or_locked_sessions_cursor_and_contacts() {
    let mut host = host();
    let bridge = host.central.as_mut().unwrap();
    bridge.generation = 2;
    bridge.cursor = 7;
    complete(&mut host, poll(1), Ok(answer(1)), 100);
    let bridge = host.central.as_mut().unwrap();
    assert_eq!(bridge.cursor, 7);
    assert!(bridge.personal.blocked.is_empty());
    bridge.pause();
    let generation = bridge.generation;
    complete(&mut host, poll(generation), Ok(answer(generation)), 100);
    let bridge = host.central.as_ref().unwrap();
    assert_eq!(bridge.cursor, 0);
    assert!(bridge.personal.blocked.is_empty());
}
#[test]
fn a_disconnected_worker_releases_its_flight_and_retries_with_backoff() {
    let mut host = host();
    let bridge = host.central.as_mut().unwrap();
    let job = bridge.jobs.pop_front().unwrap();
    let (send, receive) = mpsc::sync_channel(1);
    drop(send);
    bridge.flight = Some(Flight {
        job,
        receive: Mutex::new(receive),
    });
    tick(&mut host, 100);
    let bridge = host.central.as_ref().unwrap();
    assert!(bridge.flight.is_none());
    assert_eq!(bridge.jobs.len(), 1);
    assert_eq!(bridge.next, 2100);
    assert_eq!(bridge.backoff, 4000);
}
#[test]
fn a_rejected_inbox_drops_keys_and_prevents_an_automatic_legacy_reconnect() {
    let mut host = host();
    complete(&mut host, poll(0), Err(Error::Rejected), 100);
    assert!(host.central.is_none());
    assert!(host.machine.is_none());
    assert!(host.vault.attempted);
    assert!(host.session.is_some());
    tick(&mut host, 200);
    assert!(host.machine.is_none());
}

#[test]
fn an_uncertain_send_does_not_starve_directory_and_inbox_reads() {
    let mut host = host();
    let bridge = host.central.as_mut().unwrap();
    bridge.jobs.clear();
    bridge.ready = true;
    bridge.welcomed = true;
    let sealed = wire::Sealed {
        hdr: "original header".into(),
        n: String::new(),
        ct: String::new(),
        epk: String::new(),
        sig: String::new(),
        wraps: vec![],
    };
    bridge.retries.lock().unwrap().insert(
        sealed.hdr.clone(),
        serde_json::from_value(serde_json::to_value(&sealed).unwrap()).unwrap(),
    );
    failed(
        &mut host,
        Job::Send {
            req: 1,
            conv: "dm:0007:0009".into(),
            tags: vec!["0007".into(), "0009".into()],
            sealed,
        },
        Error::Unavailable,
        100,
    );
    let bridge = host.central.as_ref().unwrap();
    assert!(bridge.jobs.is_empty());
    assert!(
        bridge
            .retries
            .lock()
            .unwrap()
            .contains_key("original header")
    );
    tick(&mut host, 2100);
    assert!(matches!(
        host.central.as_ref().unwrap().jobs.front(),
        Some(Job::Poll { .. })
    ));
}

#[test]
fn a_terminal_send_failure_releases_only_its_own_retry_slot() {
    // Terms are not final: the same ciphertext goes again once they are read.
    for error in [Error::Rejected, Error::UpdateRequired] {
        let mut host = host();
        let header = wire::Header {
            v: wire::HEADER_VERSION,
            id: "terminal request".into(),
            conv: "dm:0007:0009".into(),
            from: "0007".into(),
            dev: "synthetic".into(),
            ts: 100,
            kind: "text".into(),
        };
        let sealed = wire::Sealed {
            hdr: baylee_seal::b64::url::encode(&serde_json::to_vec(&header).unwrap()),
            n: String::new(),
            ct: String::new(),
            epk: String::new(),
            sig: String::new(),
            wraps: vec![],
        };
        let retries = host.central.as_ref().unwrap().retries.clone();
        for key in ["terminal request", "still uncertain"] {
            retries.lock().unwrap().insert(
                key.into(),
                serde_json::from_value(serde_json::to_value(&sealed).unwrap()).unwrap(),
            );
        }
        failed(
            &mut host,
            Job::Send {
                req: 1,
                conv: "dm:0007:0009".into(),
                tags: vec!["0007".into(), "0009".into()],
                sealed,
            },
            error,
            100,
        );
        let retries = retries.lock().unwrap();
        assert_eq!(
            retries.len(),
            1,
            "terminal failures must not exhaust the 64-slot cache"
        );
        assert!(retries.contains_key("still uncertain"));
    }
}

#[test]
fn live_central_websocket_suppresses_timer_polling_and_wakes_on_push() {
    let mut host = host();
    let bridge = host.central.as_mut().unwrap();
    bridge.jobs.clear();
    bridge.ready = true;
    bridge.welcomed = true;
    bridge.handle.set_ws_live_for_test(true);

    complete(&mut host, poll(0), Ok(answer(0)), 100);
    let bridge = host.central.as_ref().unwrap();
    assert_eq!(bridge.next, u64::MAX);
    assert_eq!(bridge.metadata_at, 100 + LIVE_POLL_MS);

    tick(&mut host, 10_000);
    assert!(
        host.central.as_ref().unwrap().jobs.is_empty(),
        "no timer poll while Central WebSocket is live"
    );

    host.central.as_ref().unwrap().handle.push_social_for_test();
    tick(&mut host, 10_100);
    assert!(
        matches!(
            host.central.as_ref().unwrap().jobs.front(),
            Some(Job::Poll { metadata: true, .. })
        ),
        "social WebSocket push immediately schedules metadata+inbox poll"
    );
}

#[test]
fn a_live_socket_that_pushes_nothing_still_gets_a_slow_read_with_contacts() {
    let mut host = host();
    let bridge = host.central.as_mut().unwrap();
    bridge.jobs.clear();
    bridge.ready = true;
    bridge.welcomed = true;
    bridge.handle.set_ws_live_for_test(true);
    complete(&mut host, poll(0), Ok(answer(0)), 100);
    tick(&mut host, 100 + LIVE_POLL_MS - 1);
    assert!(host.central.as_ref().unwrap().jobs.is_empty());
    tick(&mut host, 100 + LIVE_POLL_MS);
    assert!(
        matches!(
            host.central.as_ref().unwrap().jobs.front(),
            Some(Job::Poll { metadata: true, .. })
        ),
        "a half-open socket cannot stop chat for good"
    );
}

#[test]
fn a_socket_lost_mid_read_leaves_no_contacts_read_waiting_for_ever() {
    let mut host = host();
    let bridge = host.central.as_mut().unwrap();
    bridge.jobs.clear();
    bridge.ready = true;
    bridge.welcomed = true;
    bridge.handle.set_ws_live_for_test(true);
    complete(&mut host, poll(0), Ok(answer(0)), 100);
    // A push wakes a read without contacts; the socket goes while it runs.
    let bridge = host.central.as_mut().unwrap();
    bridge.next = 0;
    bridge.handle.set_ws_live_for_test(false);
    let mut quiet = answer(0);
    if let Reply::Poll { metadata, .. } = &mut quiet {
        *metadata = Metadata::Skipped;
    }
    complete(&mut host, poll(0), Ok(quiet), 200);
    let bridge = host.central.as_ref().unwrap();
    assert_eq!(bridge.next, 2200);
    assert!(bridge.metadata_at <= 100 + LIVE_POLL_MS);
}

#[test]
fn an_outgoing_line_does_not_wait_for_an_inbox_poll_or_another_frame() {
    for leaving in [false, true] {
        let mut host = host();
        let (handle, sent) = crate::lobby::central::Handle::queued_for_test();
        let bridge = host.central.as_mut().unwrap();
        bridge.handle = handle;
        bridge.jobs.clear();
        bridge.ready = true;
        bridge.welcomed = true;
        let now = crate::social::now_ms();
        bridge.next = now + 2000;
        assert!(bridge.queue(Job::Send {
            req: 1,
            conv: "dm:0007:0009".into(),
            tags: vec!["0007".into(), "0009".into()],
            sealed: wire::Sealed {
                hdr: "synthetic".into(),
                n: String::new(),
                ct: String::new(),
                epk: String::new(),
                sig: String::new(),
                wraps: vec![],
            },
        }));
        if leaving {
            host.put_away();
        } else {
            tick(&mut host, now);
        }
        let bridge = host.central.as_ref().unwrap();
        assert!(matches!(
            bridge.flight.as_ref().map(|flight| &flight.job),
            Some(Job::Send { .. })
        ));
        assert!(sent.try_recv().is_ok());
    }
}

#[test]
fn while_the_socket_is_live_a_queued_job_leaves_at_once_and_a_failure_still_waits() {
    let mut host = host();
    let (handle, sent) = crate::lobby::central::Handle::queued_for_test();
    let bridge = host.central.as_mut().unwrap();
    bridge.handle = handle;
    bridge.jobs.clear();
    bridge.ready = true;
    bridge.welcomed = true;
    bridge.handle.set_ws_live_for_test(true);
    complete(&mut host, poll(0), Ok(answer(0)), 100);
    let connect = || Job::Connect {
        own: "0007".into(),
        device: "synthetic".into(),
    };
    let bridge = host.central.as_mut().unwrap();
    assert!(bridge.queue(connect()));
    tick(&mut host, 200);
    assert!(
        host.central.as_ref().unwrap().flight.is_some(),
        "not held a minute"
    );
    assert!(sent.try_recv().is_ok());
    let bridge = host.central.as_mut().unwrap();
    bridge.flight = None;
    failed(&mut host, connect(), Error::Unavailable, 300);
    tick(&mut host, 400);
    let bridge = host.central.as_ref().unwrap();
    assert!(bridge.flight.is_none(), "the backoff still holds");
    assert_eq!(bridge.jobs.len(), 1);
}
