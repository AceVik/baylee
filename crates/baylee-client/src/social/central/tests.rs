use super::*;
use baylee_client_core::social::{ChatPrefs, Me, Social, presence};
use baylee_seal::testkit::Seeded;

mod retries;

pub(in crate::social) fn host() -> SocialHost {
    let session = Session {
        gateway: "https://gateway.invalid".into(),
        token: "synthetic".into(),
        handle: "Alice#0007".into(),
        tag: "0007".into(),
        guest: false,
    };
    let (mut machine, _) = Social::start(
        Me {
            tag: session.tag.clone(),
            handle: session.handle.clone(),
            guest: false,
            gateway: session.gateway.clone(),
        },
        None,
        None,
        ChatPrefs::default(),
        100,
        &mut Seeded::new(39),
    );
    machine.use_account_transport();
    let bridge = Bridge::new(
        Handle::unavailable_for_test(),
        session.clone(),
        machine.device_id().into(),
    );
    SocialHost {
        machine: Some(machine),
        session: Some(session),
        central: Some(bridge),
        ..SocialHost::default()
    }
}

#[test]
fn a_full_account_queue_keeps_a_personal_message_pending() {
    use baylee_client_core::social::{ComposerKey, ComposerOutcome, Intent, LineState};
    let mut host = host();
    let conv: wire::Conv = "dm:0007:0009".parse().unwrap();
    let machine = host.machine.as_mut().unwrap();
    let mut rng = Seeded::new(40);
    machine.act(Intent::OpenConv(conv.clone()), 100, &mut rng);
    machine.composer_mut().typed("Please keep this queued");
    assert_eq!(
        machine.key(ComposerKey::Enter, 100, &mut rng).0,
        ComposerOutcome::Submit
    );
    let line = machine.conversation(&conv).unwrap().lines.last().unwrap();
    assert_eq!(line.state, LineState::Pending);
    let line_id = line.key.id.clone();
    let bridge = host.central.as_mut().unwrap();
    while bridge.jobs.len() < 16 {
        assert!(bridge.queue(Job::Connect {
            own: "0007".into(),
            device: "synthetic".into()
        }));
    }
    assert!(up(
        &mut host,
        &Up::Send {
            req: 1,
            conv: conv.to_string(),
            sealed: wire::Sealed {
                hdr: "pending ciphertext".into(),
                n: String::new(),
                ct: String::new(),
                epk: String::new(),
                sig: String::new(),
                wraps: vec![],
            },
        }
    ));
    let line = host
        .machine
        .as_ref()
        .unwrap()
        .conversation(&conv)
        .unwrap()
        .line(&line_id)
        .unwrap();
    assert_eq!(
        line.state,
        LineState::Pending,
        "a full local queue is temporary backpressure"
    );
    assert_eq!(line.failure, None);
    assert_eq!(host.central.as_ref().unwrap().jobs.len(), 16);
}

#[test]
fn backpressure_drops_queued_reads_and_invalidates_all_late_inbox_answers() {
    let mut host = host();
    let bridge = host.central.as_mut().unwrap();
    bridge.jobs.clear();
    bridge.cursor = 99;
    let generation = bridge.generation;
    assert!(bridge.queue(Job::Poll {
        own: bridge.session.tag.clone(),
        device: bridge.device.clone(),
        after: 99,
        generation,
        metadata: true
    }));
    bridge.pause();
    assert!(bridge.jobs.is_empty());
    assert_eq!(bridge.cursor, 0);
    assert_ne!(bridge.generation, generation);
    assert!(!bridge.wanted);
    let paused = bridge.generation;
    bridge.resume();
    assert_ne!(bridge.generation, paused);
    assert!(bridge.wanted);
}

#[test]
fn gateway_snapshots_cannot_create_personal_contacts_or_groups() {
    let mut host = host();
    let bridge = host.central.as_mut().unwrap();
    bridge.personal.blocked.push(wire::Person {
        tag: "0009".into(),
        handle: "Bob#0009".into(),
        guest: false,
    });
    bridge.game.incoming.push(wire::Person {
        tag: "0011".into(),
        handle: "Injected#0011".into(),
        guest: false,
    });
    let snapshot = bridge.snapshot();
    assert!(snapshot.incoming.is_empty());
    assert_eq!(snapshot.blocked.len(), 1);
    assert_eq!(snapshot.blocked[0].tag, "0009");
}

#[test]
fn one_session_cannot_accumulate_unbounded_account_jobs() {
    let mut host = host();
    let bridge = host.central.as_mut().unwrap();
    bridge.jobs.clear();
    for _ in 0..16 {
        assert!(bridge.queue(Job::Connect {
            own: "0007".into(),
            device: bridge.device.clone()
        }));
    }
    assert!(!bridge.queue(Job::Connect {
        own: "0007".into(),
        device: bridge.device.clone()
    }));
    assert_eq!(bridge.jobs.len(), 16);
}

#[test]
fn central_friend_presence_updates_from_central_ws_without_any_gateway() {
    let mut host = host();
    let bridge = host.central.as_mut().unwrap();
    bridge.personal.friends.push(wire::Friend {
        person: wire::Person {
            tag: "002a".into(),
            handle: "Argon#002a".into(),
            guest: false,
        },
        since: 1,
        presence: wire::Presence::offline(),
    });
    assert_eq!(
        bridge.snapshot().friends[0].presence.status,
        wire::Shown::Offline
    );
    let seen = |shown| crate::lobby::central::Seen {
        friends: [("002a".to_owned(), shown)].into(),
        me: None,
        told: true,
        ..Default::default()
    };
    bridge
        .handle
        .set_seen_for_test(seen(presence::Shown::ONLINE));
    assert_eq!(
        bridge.snapshot().friends[0].presence,
        wire::Presence {
            status: wire::Shown::Online,
            place: Some(wire::Place::Lobby),
        }
    );
    // Away at a table: Central names no table, so the place has no name.
    bridge.handle.set_seen_for_test(seen(presence::Shown {
        away: true,
        activity: Some(presence::Activity::Table),
    }));
    let shown = bridge.snapshot().friends[0].presence.clone();
    assert_eq!(shown.status, wire::Shown::Away);
    assert!(matches!(shown.place, Some(wire::Place::Room { ref name, .. }) if name.is_empty()));
}

/// A friend who chose offline at Baylee Central is in no `presence` frame.
/// A game gateway that still shows the same friend, with the table it sits
/// at, is not believed: Central alone says who is shown.
#[test]
fn a_friend_central_does_not_show_is_offline_whatever_a_game_gateway_says() {
    let mut host = host();
    let bridge = host.central.as_mut().unwrap();
    let person = wire::Person {
        tag: "002a".into(),
        handle: "Argon#002a".into(),
        guest: false,
    };
    bridge.personal.friends.push(wire::Friend {
        person: person.clone(),
        since: 1,
        presence: wire::Presence::offline(),
    });
    let at_table = wire::Presence {
        status: wire::Shown::Online,
        place: Some(wire::Place::Playing {
            game: Some("g1".into()),
            name: "Friday".into(),
            seats: 2,
            running_secs: 30,
        }),
    };
    bridge.game.friends.push(wire::Friend {
        person,
        since: 1,
        presence: at_table.clone(),
    });
    // Before Central's socket has said anything, the gateway's word stands.
    assert_eq!(bridge.snapshot().friends[0].presence, at_table);
    bridge
        .handle
        .set_seen_for_test(crate::lobby::central::Seen {
            told: true,
            ..Default::default()
        });
    assert_eq!(
        bridge.snapshot().friends[0].presence,
        wire::Presence::offline()
    );
    // Shown by Central and playing: the gateway's table and its name come back.
    bridge
        .handle
        .set_seen_for_test(crate::lobby::central::Seen {
            friends: [(
                "002a".to_owned(),
                presence::Shown {
                    away: false,
                    activity: Some(presence::Activity::Playing),
                },
            )]
            .into(),
            me: None,
            told: true,
            ..Default::default()
        });
    assert_eq!(bridge.snapshot().friends[0].presence, at_table);
}

#[test]
fn friend_watch_checks_the_origin_and_does_not_need_a_listing() {
    use crate::social::friend_table::{Action, Visit};
    use baylee_client_core::lobby::{GameListing, LobbyEvent};
    let mut state = crate::LobbyState::new();
    let away = "https://other.example";
    crate::lobby::central::restored_for_test(&mut state, vec![away.into()]);
    state.gateway = "https://gateway.invalid".into();
    state.lobby.apply(LobbyEvent::LoggedIn {
        token: "synthetic".into(),
        username: None,
    });
    state.lobby.apply(LobbyEvent::Games(GameListing::default()));
    let mut host = host();
    let bridge = host.central.as_mut().unwrap();
    bridge.handle = state.central_handle().unwrap();
    bridge.personal.friends.push(wire::Friend {
        person: wire::Person {
            tag: "002a".into(),
            handle: "Argon#002a".into(),
            guest: false,
        },
        since: 1,
        presence: wire::Presence::offline(),
    });
    for (origin, expected) in [
        ("https://unknown.example", None),
        (away, Some(Action::WatchElsewhere)),
        ("https://gateway.invalid", Some(Action::Watch)),
    ] {
        let bridge = host.central.as_mut().unwrap();
        let shown = presence::Shown {
            away: false,
            activity: Some(presence::Activity::Playing),
        };
        let table = presence::Table {
            origin: origin.into(),
            game: "g1".into(),
            name: "Friday".into(),
            seats: 2,
            taken: 2,
        };
        bridge
            .handle
            .set_seen_for_test(crate::lobby::central::Seen {
                told: true,
                friends: [("002a".into(), shown)].into(),
                tables: [("002a".into(), table)].into(),
                ..Default::default()
            });
        let snapshot = bridge.snapshot();
        apply(&mut host, Down::Snapshot(snapshot));
        let machine = host.machine().unwrap();
        let visit = Visit::offered(machine, "002a", Some(&state), false);
        assert_eq!(visit.map(|v| v.action()), expected, "{origin}");
        assert!(Visit::offered(machine, "002a", Some(&state), true).is_none());
    }
    assert!(state.lobby.watch_table("g1"));
    assert!(Visit::offered(host.machine().unwrap(), "002a", Some(&state), false).is_none());
}

/// A friend's table shared through Central: named, with its seats, and the
/// game to join only where it stands at this client's own gateway; a friend
/// who shares none, or is no longer shown, has no table.
#[test]
fn a_table_shared_through_central_is_joinable_only_at_this_client_s_gateway() {
    let mut host = host();
    let bridge = host.central.as_mut().unwrap();
    bridge.personal.friends.push(wire::Friend {
        person: wire::Person {
            tag: "002a".into(),
            handle: "Argon#002a".into(),
            guest: false,
        },
        since: 1,
        presence: wire::Presence::offline(),
    });
    let table = |origin: &str| presence::Table {
        origin: origin.into(),
        game: "01937d4e-7b1c-7000-8000-000000000001".into(),
        name: "Friday".into(),
        seats: 4,
        taken: 3,
    };
    let at = |activity, shared: Option<presence::Table>| crate::lobby::central::Seen {
        friends: [(
            "002a".to_owned(),
            presence::Shown {
                away: false,
                activity: Some(activity),
            },
        )]
        .into(),
        told: true,
        tables: shared.map_or_default(|table| [("002a".to_owned(), table)].into()),
        ..Default::default()
    };
    // here: this client's session is at https://gateway.invalid
    bridge.handle.set_seen_for_test(at(
        presence::Activity::Table,
        Some(table("https://gateway.invalid")),
    ));
    assert_eq!(
        bridge.snapshot().friends[0].presence.place,
        Some(wire::Place::Room {
            game: Some("01937d4e-7b1c-7000-8000-000000000001".into()),
            name: "Friday".into(),
            seats: 4,
            taken: 3,
            locked: false,
        })
    );
    // At another gateway the local id stays empty. Visit checks the origin separately.
    for activity in [presence::Activity::Table, presence::Activity::Playing] {
        bridge
            .handle
            .set_seen_for_test(at(activity, Some(table("https://other.example"))));
        let place = bridge.snapshot().friends[0].presence.place.clone().unwrap();
        assert_eq!(
            baylee_client_core::social::place_name(&place),
            Some("Friday")
        );
        assert!(matches!(
            place,
            wire::Place::Room { game: None, .. } | wire::Place::Playing { game: None, .. }
        ));
    }
    // no table shared: a table with no name, as before
    bridge
        .handle
        .set_seen_for_test(at(presence::Activity::Table, None));
    let place = bridge.snapshot().friends[0].presence.place.clone().unwrap();
    assert_eq!(baylee_client_core::social::place_name(&place), None);
}

#[test]
fn a_game_gateway_opens_only_so_many_table_conversations_and_no_other_kind() {
    let mut host = host();
    let person = |tag: &str| wire::Person {
        tag: tag.into(),
        handle: format!("P#{tag}"),
        guest: false,
    };
    // `n` members: this account (0007) and `n - 1` others.
    let members = |n: usize| {
        let mut all = vec![person("0009"); n];
        if let Some(first) = all.first_mut() {
            *first = person("0007");
        }
        all
    };
    let frame = |conv: &str, n: usize| {
        transport::LinkNews::Frame(
            serde_json::to_string(&Down::Members {
                conv: conv.into(),
                members: members(n),
            })
            .unwrap(),
        )
    };
    let conversations = |host: &SocialHost| host.machine.as_ref().unwrap().conversations().len();
    let before = conversations(&host);
    for conv in ["global", "dm:0007:0009", "grp:0193", "not a conversation"] {
        assert!(gateway_news(&mut host, &frame(conv, 1)));
    }
    assert!(gateway_news(&mut host, &frame("tbl:empty", 0)));
    assert!(host.central.as_ref().unwrap().game.tables.is_empty());
    assert_eq!(
        conversations(&host),
        before,
        "no other kind reaches the chat"
    );
    for n in 0..100 {
        gateway_news(&mut host, &frame(&format!("tbl:game-{n}"), 1));
        gateway_news(&mut host, &frame(&format!("team:game-{n}:1"), 1));
    }
    let tables = &host.central.as_ref().unwrap().game.tables;
    assert_eq!(tables.len(), gateway::MAX_TABLE_CONVS);
    let opened = conversations(&host);
    assert!(opened > before, "the tables it may name reach the chat");
    assert!(opened <= before + gateway::MAX_TABLE_CONVS);
    // A known one still updates; one ended or left makes room for the next.
    gateway_news(&mut host, &frame("tbl:game-0", 2));
    assert_eq!(
        host.central.as_ref().unwrap().game.tables[0].members.len(),
        2
    );
    gateway_news(&mut host, &frame("tbl:game-0", 0));
    let left = Down::Members {
        conv: "team:game-0:1".into(),
        members: vec![person("0009")],
    };
    gateway_news(
        &mut host,
        &transport::LinkNews::Frame(serde_json::to_string(&left).unwrap()),
    );
    assert_eq!(
        host.central.as_ref().unwrap().game.tables.len(),
        gateway::MAX_TABLE_CONVS - 2
    );
    gateway_news(&mut host, &frame("tbl:game-new", 1));
    let tables = &host.central.as_ref().unwrap().game.tables;
    assert!(tables.iter().any(|t| t.conv == "tbl:game-new"));
    // A table without this account among its members is not opened at all.
    let elsewhere = Down::Members {
        conv: "tbl:elsewhere".into(),
        members: vec![person("0009")],
    };
    gateway_news(
        &mut host,
        &transport::LinkNews::Frame(serde_json::to_string(&elsewhere).unwrap()),
    );
    let tables = &host.central.as_ref().unwrap().game.tables;
    assert!(!tables.iter().any(|t| t.conv == "tbl:elsewhere"));
}

#[test]
fn an_old_device_gone_at_the_gateway_lets_a_full_account_register_at_once() {
    let mut host = host();
    // Five devices from before Baylee Central: no room for this identity.
    assert!(gateway_http(
        &mut host,
        &HttpTag::RegisterDevice,
        409,
        b"{}"
    ));
    let waiting = |host: &SocialHost| match host.central.as_ref().unwrap().game_state {
        gateway::Registration::Waiting(at) => Some(at),
        _ => None,
    };
    assert!(
        waiting(&host).is_some_and(|at| at > 0),
        "it waits to try again"
    );
    // One of them gone: the next tick tries again rather than in half a minute,
    // and the machine still hears the answer.
    assert!(!gateway_http(
        &mut host,
        &HttpTag::PruneDevice("old".into()),
        204,
        &[]
    ));
    assert_eq!(waiting(&host), Some(0));
    // A registration that went through is left as it is.
    host.central.as_mut().unwrap().game_state = gateway::Registration::Ready;
    gateway_http(&mut host, &HttpTag::PruneDevice("old".into()), 204, &[]);
    assert!(host.central.as_ref().unwrap().game_registered());
}
