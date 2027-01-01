//! The social graph as the gateway last said it: snapshot, events, expiring invites and the drawer's order (§10.1, §11.3).

use baylee_protocol::social::{
    Friend, FriendEvent, GroupEvent, GroupInfo, GroupInvite, InviteKind, Member, Person, Place,
    Presence, Shown, Snapshot, SocialSettings, TableBrief, TableInvite, WhispersFrom,
};

use crate::social::Invited;
use crate::social::contacts::Contacts;

fn person(tag: &str, handle: &str) -> Person {
    Person {
        tag: tag.to_string(),
        handle: handle.to_string(),
        guest: false,
    }
}

fn presence(status: Shown, place: Option<Place>) -> Presence {
    Presence { status, place }
}

fn friend(tag: &str, handle: &str, status: Shown, place: Option<Place>) -> Friend {
    Friend {
        person: person(tag, handle),
        since: 100,
        presence: presence(status, place),
    }
}

fn group(id: &str, name: &str) -> GroupInfo {
    GroupInfo {
        id: id.to_string(),
        name: name.to_string(),
        members: vec![Member {
            person: person("0001", "Me#0001"),
            owner: true,
        }],
        invited: Vec::new(),
    }
}

fn group_invite(id: &str) -> GroupInvite {
    GroupInvite {
        group: id.to_string(),
        name: format!("Group {id}"),
        inviter: person("0002", "Ann#0002"),
        at: 5,
    }
}

fn table_invite(id: &str, expires_in: u32) -> TableInvite {
    TableInvite {
        id: id.to_string(),
        from: person("0002", "Ann#0002"),
        game: format!("game-{id}"),
        kind: InviteKind::Join,
        table: TableBrief {
            name: "Table".into(),
            seats: 4,
            taken: 1,
            state: "waiting".into(),
            locked: false,
        },
        expires_in,
    }
}

fn playing() -> Place {
    Place::Playing {
        game: None,
        name: "T".into(),
        seats: 4,
        running_secs: 60,
    }
}

fn room() -> Place {
    Place::Room {
        game: None,
        name: "R".into(),
        seats: 4,
        taken: 1,
        locked: false,
    }
}

fn with_friends(friends: Vec<Friend>) -> Contacts {
    Contacts {
        friends,
        ..Contacts::default()
    }
}

fn handles(list: &[&Friend]) -> Vec<String> {
    list.iter().map(|f| f.person.handle.clone()).collect()
}

#[test]
fn a_snapshot_makes_the_whole_graph_and_starts_the_invite_countdowns() {
    let settings = SocialSettings {
        whispers_from: WhispersFrom::Friends,
        requests_open: false,
        share_table: false,
        friend_watch: false,
    };
    let snapshot = Snapshot {
        friends: vec![friend("0010", "Fay#0010", Shown::Online, None)],
        incoming: vec![person("0020", "Gus#0020")],
        outgoing: vec![person("0030", "Hal#0030")],
        blocked: vec![person("0040", "Ivy#0040")],
        groups: vec![group("g1", "One"), group("g2", "Two")],
        group_invites: vec![group_invite("g3")],
        tables: Vec::new(),
        invites: vec![table_invite("i1", 600)],
        draft_invites: Vec::new(),
        watch_offers: true,
        settings,
    };
    let contacts = Contacts::from_snapshot(&snapshot, 1_000_000);
    assert_eq!(contacts.friends, snapshot.friends);
    assert_eq!(contacts.incoming, snapshot.incoming);
    assert_eq!(contacts.outgoing, snapshot.outgoing);
    assert_eq!(contacts.blocked, snapshot.blocked);
    assert_eq!(contacts.groups, snapshot.groups);
    assert_eq!(contacts.group_invites, snapshot.group_invites);
    assert_eq!(contacts.settings, settings);
    assert_eq!(contacts.invites.len(), 1);
    let (held, sent) = (&contacts.invites[0], &snapshot.invites[0]);
    assert_eq!((&held.id, &held.from), (&sent.id, &sent.from));
    assert_eq!(held.to, Invited::Join(sent.game.clone()));
    assert_eq!(contacts.invites[0].expires_at, 1_000_000 + 600_000);
    assert!(contacts.is_friend("0010"));
    assert!(!contacts.is_friend("0020"));
    assert!(contacts.is_blocked("0040"));
    assert!(!contacts.is_blocked("0010"));
    assert_eq!(contacts.group("g2").map(|g| g.name.as_str()), Some("Two"));
    assert!(contacts.group("nope").is_none());
    assert_eq!(
        contacts.friend("0010").map(|f| f.person.handle.as_str()),
        Some("Fay#0010")
    );
}

#[test]
fn a_request_in_waits_once_even_if_it_arrives_twice() {
    let mut c = Contacts::default();
    let ann = person("0002", "Ann#0002");
    c.friend_event(FriendEvent::RequestIn, &ann, None, 1);
    c.friend_event(FriendEvent::RequestIn, &ann, None, 2);
    assert_eq!(c.incoming, vec![ann]);
    assert!(c.outgoing.is_empty());
}

#[test]
fn a_request_out_is_listed_as_sent_once() {
    let mut c = Contacts::default();
    let ann = person("0002", "Ann#0002");
    c.friend_event(FriendEvent::RequestOut, &ann, None, 1);
    c.friend_event(FriendEvent::RequestOut, &ann, None, 2);
    assert_eq!(c.outgoing, vec![ann]);
    assert!(c.incoming.is_empty());
}

#[test]
fn accepting_a_request_makes_a_friend_and_clears_both_request_lists() {
    let mut c = Contacts::default();
    let ann = person("0002", "Ann#0002");
    c.friend_event(FriendEvent::RequestIn, &ann, None, 1);
    c.friend_event(FriendEvent::RequestOut, &ann, None, 1);
    let here = presence(Shown::Online, Some(Place::Lobby));
    c.friend_event(FriendEvent::Accepted, &ann, Some(here.clone()), 77);
    assert!(c.incoming.is_empty() && c.outgoing.is_empty());
    assert_eq!(c.friends.len(), 1);
    assert_eq!(c.friends[0].person, ann);
    assert_eq!(c.friends[0].since, 77);
    assert_eq!(c.friends[0].presence, here);
}

#[test]
fn a_friend_accepted_without_presence_is_offline() {
    let mut c = Contacts::default();
    let ann = person("0002", "Ann#0002");
    c.friend_event(FriendEvent::Accepted, &ann, None, 5);
    assert_eq!(c.friends[0].presence, Presence::offline());
}

#[test]
fn accepting_twice_keeps_one_friend_with_the_newer_row() {
    let mut c = Contacts::default();
    let ann = person("0002", "Ann#0002");
    c.friend_event(FriendEvent::Accepted, &ann, None, 5);
    c.friend_event(
        FriendEvent::Accepted,
        &ann,
        Some(presence(Shown::Away, None)),
        9,
    );
    assert_eq!(c.friends.len(), 1);
    assert_eq!(c.friends[0].since, 9);
    assert_eq!(c.friends[0].presence.status, Shown::Away);
}

#[test]
fn removing_a_friend_only_removes_that_friend() {
    let mut c = Contacts::default();
    let ann = person("0002", "Ann#0002");
    let bob = person("0003", "Bob#0003");
    c.friend_event(FriendEvent::Accepted, &ann, None, 1);
    c.friend_event(FriendEvent::Accepted, &bob, None, 1);
    c.friend_event(FriendEvent::Removed, &ann, None, 2);
    assert!(!c.is_friend("0002"));
    assert!(c.is_friend("0003"));
}

#[test]
fn a_request_gone_clears_it_from_both_lists() {
    let mut c = Contacts::default();
    let ann = person("0002", "Ann#0002");
    let bob = person("0003", "Bob#0003");
    c.friend_event(FriendEvent::RequestIn, &ann, None, 1);
    c.friend_event(FriendEvent::RequestOut, &bob, None, 1);
    c.friend_event(FriendEvent::RequestGone, &ann, None, 2);
    c.friend_event(FriendEvent::RequestGone, &bob, None, 2);
    assert!(c.incoming.is_empty());
    assert!(c.outgoing.is_empty());
}

#[test]
fn blocking_removes_the_friend_and_the_requests_and_lists_the_block_once() {
    let mut c = Contacts::default();
    let ann = person("0002", "Ann#0002");
    c.friend_event(FriendEvent::Accepted, &ann, None, 1);
    c.friend_event(FriendEvent::RequestIn, &ann, None, 1);
    c.friend_event(FriendEvent::RequestOut, &ann, None, 1);
    c.friend_event(FriendEvent::Blocked, &ann, None, 2);
    c.friend_event(FriendEvent::Blocked, &ann, None, 3);
    assert!(c.friends.is_empty());
    assert!(c.incoming.is_empty() && c.outgoing.is_empty());
    assert_eq!(c.blocked, vec![ann]);
    assert!(c.is_blocked("0002"));
}

#[test]
fn unblocking_removes_only_the_block() {
    let mut c = Contacts::default();
    let ann = person("0002", "Ann#0002");
    let bob = person("0003", "Bob#0003");
    c.friend_event(FriendEvent::Blocked, &ann, None, 1);
    c.friend_event(FriendEvent::Blocked, &bob, None, 1);
    c.friend_event(FriendEvent::Unblocked, &ann, None, 2);
    assert!(!c.is_blocked("0002"));
    assert!(c.is_blocked("0003"));
    assert!(c.friends.is_empty(), "unblocking does not befriend");
}

#[test]
fn set_presence_changes_the_named_friend_only() {
    let mut c = with_friends(vec![
        friend("0010", "Fay#0010", Shown::Offline, None),
        friend("0011", "Gus#0011", Shown::Offline, None),
    ]);
    c.set_presence("0010", presence(Shown::Dnd, Some(Place::Lobby)));
    c.set_presence("9999", presence(Shown::Online, None));
    assert_eq!(c.friend("0010").unwrap().presence.status, Shown::Dnd);
    assert_eq!(c.friend("0011").unwrap().presence.status, Shown::Offline);
    assert_eq!(c.friends.len(), 2);
}

#[test]
fn joining_a_group_adds_it_and_answers_its_invite() {
    let mut c = Contacts {
        group_invites: vec![group_invite("g1"), group_invite("g2")],
        ..Contacts::default()
    };
    c.group_event(GroupEvent::Joined, &group("g1", "One"), None, 0);
    assert_eq!(c.groups.len(), 1);
    assert_eq!(c.groups[0].id, "g1");
    assert_eq!(
        c.group_invites
            .iter()
            .map(|i| i.group.as_str())
            .collect::<Vec<_>>(),
        ["g2"]
    );
}

#[test]
fn an_updated_group_replaces_its_row_in_place() {
    let mut c = Contacts::default();
    c.group_event(GroupEvent::Joined, &group("g1", "One"), None, 0);
    c.group_event(GroupEvent::Joined, &group("g2", "Two"), None, 0);
    c.group_event(GroupEvent::Updated, &group("g1", "Uno"), None, 0);
    let names: Vec<&str> = c.groups.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(names, ["Uno", "Two"], "order is the drawer's, kept");
}

#[test]
fn an_update_for_an_unknown_group_adds_it() {
    let mut c = Contacts::default();
    c.group_event(GroupEvent::Updated, &group("g1", "One"), None, 0);
    assert_eq!(c.groups.len(), 1);
}

#[test]
fn leaving_or_deleting_a_group_removes_it_and_its_invite() {
    for event in [GroupEvent::Left, GroupEvent::Deleted] {
        let mut c = Contacts::default();
        c.group_event(GroupEvent::Joined, &group("g1", "One"), None, 0);
        c.group_event(GroupEvent::Joined, &group("g2", "Two"), None, 0);
        c.group_invites = vec![group_invite("g1"), group_invite("g3")];
        c.group_event(event, &group("g1", "One"), None, 0);
        assert_eq!(c.groups.len(), 1, "{event:?}");
        assert_eq!(c.groups[0].id, "g2", "{event:?}");
        assert_eq!(c.group_invites.len(), 1, "{event:?}");
        assert_eq!(c.group_invites[0].group, "g3", "{event:?}");
    }
}

#[test]
fn an_invite_gone_removes_the_invite_and_keeps_the_group() {
    let mut c = Contacts::default();
    c.group_event(GroupEvent::Joined, &group("g1", "One"), None, 0);
    c.group_invites = vec![group_invite("g1"), group_invite("g2")];
    c.group_event(GroupEvent::InviteGone, &group("g1", "One"), None, 0);
    assert_eq!(c.groups.len(), 1);
    assert_eq!(c.group_invites.len(), 1);
    assert_eq!(c.group_invites[0].group, "g2");
}

#[test]
fn an_invited_event_changes_nothing_until_the_next_snapshot() {
    let mut c = Contacts {
        group_invites: vec![group_invite("g2")],
        ..Contacts::default()
    };
    c.group_event(GroupEvent::Invited, &group("g1", "One"), None, 0);
    assert!(c.groups.is_empty());
    assert_eq!(c.group_invites.len(), 1);
}

#[test]
fn table_invites_lapse_at_their_time() {
    let snapshot = Snapshot {
        invites: vec![table_invite("short", 10), table_invite("long", 600)],
        ..Snapshot::default()
    };
    let mut c = Contacts::from_snapshot(&snapshot, 0);
    assert!(c.expire_invites(9_999).is_empty(), "nothing lapsed yet");
    assert_eq!(c.invites.len(), 2);
    assert!(
        !c.expire_invites(10_000).is_empty(),
        "exactly at its time it is gone"
    );
    assert_eq!(c.invites.len(), 1);
    assert_eq!(c.invites[0].id, "long");
    assert!(c.expire_invites(10_001).is_empty());
    assert!(!c.expire_invites(600_000).is_empty());
    assert!(c.invites.is_empty());
}

#[test]
fn something_waits_for_an_answer_while_a_request_or_an_invite_is_open() {
    let mut c = Contacts::default();
    assert!(!c.waiting());

    c.incoming.push(person("0002", "Ann#0002"));
    assert!(c.waiting(), "a request to me");
    c.incoming.clear();

    c.group_invites.push(group_invite("g1"));
    assert!(c.waiting(), "a group invite");
    c.group_invites.clear();

    c.friend_event(
        FriendEvent::RequestOut,
        &person("0003", "Bob#0003"),
        None,
        1,
    );
    c.friend_event(FriendEvent::Blocked, &person("0004", "Cy#0004"), None, 1);
    c.friends
        .push(friend("0005", "Di#0005", Shown::Online, None));
    assert!(
        !c.waiting(),
        "my own request, a block and a friend wait for nobody"
    );

    let snapshot = Snapshot {
        invites: vec![table_invite("i1", 60)],
        ..Snapshot::default()
    };
    let mut c = Contacts::from_snapshot(&snapshot, 0);
    assert!(c.waiting(), "a table invite");
    c.expire_invites(60_000);
    assert!(!c.waiting(), "and not once it lapsed");
}

#[test]
fn online_count_counts_every_status_but_offline() {
    let c = with_friends(vec![
        friend("0010", "A#0010", Shown::Online, None),
        friend("0011", "B#0011", Shown::Away, None),
        friend("0012", "C#0012", Shown::Dnd, None),
        friend("0013", "D#0013", Shown::Offline, None),
        friend("0014", "E#0014", Shown::Offline, None),
    ]);
    assert_eq!(c.online_count(), 3);
    assert_eq!(Contacts::default().online_count(), 0);
}

#[test]
fn the_online_section_is_ordered_by_status_then_place_then_name() {
    let c = with_friends(vec![
        friend("0010", "Zed#0010", Shown::Online, Some(Place::Lobby)),
        friend("0011", "Amy#0011", Shown::Dnd, Some(playing())),
        friend("0012", "Bea#0012", Shown::Away, Some(playing())),
        friend("0013", "Cal#0013", Shown::Online, Some(room())),
        friend("0014", "Dan#0014", Shown::Online, Some(playing())),
        friend("0015", "Eve#0015", Shown::Online, Some(Place::Building)),
        friend("0016", "Fox#0016", Shown::Online, None),
        friend("0017", "Gil#0017", Shown::Online, Some(playing())),
        friend("0018", "Hub#0018", Shown::Away, Some(Place::Lobby)),
        friend("0019", "Ian#0019", Shown::Offline, None),
    ]);
    let view = c.view();
    assert_eq!(
        handles(&view.online),
        [
            // online: playing (by name), room, lobby, elsewhere (by name)
            "Dan#0014", "Gil#0017", "Cal#0013", "Zed#0010", "Eve#0015", "Fox#0016",
            // away: playing, lobby
            "Bea#0012", "Hub#0018", // dnd
            "Amy#0011",
        ]
    );
    assert_eq!(handles(&view.offline), ["Ian#0019"]);
}

#[test]
fn places_outside_the_three_known_ones_rank_together_by_name() {
    let c = with_friends(vec![
        friend("0010", "Cy#0010", Shown::Online, Some(Place::House)),
        friend(
            "0011",
            "Al#0011",
            Shown::Online,
            Some(Place::Watching {
                game: None,
                name: "T".into(),
            }),
        ),
        friend("0012", "Bo#0012", Shown::Online, None),
    ]);
    assert_eq!(handles(&c.view().online), ["Al#0011", "Bo#0012", "Cy#0010"]);
}

#[test]
fn names_sort_without_regard_to_case_and_ties_go_by_tag() {
    let c = with_friends(vec![
        friend("0012", "bob#0012", Shown::Online, Some(Place::Lobby)),
        friend("0011", "Alice#0011", Shown::Online, Some(Place::Lobby)),
        friend("0014", "Bob#0014", Shown::Online, Some(Place::Lobby)),
        friend("0013", "alex#0013", Shown::Offline, None),
        friend("0010", "Zoe#0010", Shown::Offline, None),
        friend("0015", "Beth#0015", Shown::Offline, None),
    ]);
    let view = c.view();
    assert_eq!(
        handles(&view.online),
        ["Alice#0011", "bob#0012", "Bob#0014"]
    );
    assert_eq!(
        handles(&view.offline),
        ["alex#0013", "Beth#0015", "Zoe#0010"]
    );
}

#[test]
fn the_view_hands_through_the_other_sections() {
    let snapshot = Snapshot {
        incoming: vec![person("0020", "Gus#0020")],
        outgoing: vec![person("0030", "Hal#0030")],
        blocked: vec![person("0040", "Ivy#0040")],
        groups: vec![group("g1", "One"), group("g2", "Two")],
        group_invites: vec![group_invite("g3")],
        invites: vec![table_invite("i1", 600)],
        ..Snapshot::default()
    };
    let c = Contacts::from_snapshot(&snapshot, 0);
    let view = c.view();
    assert_eq!(view.incoming, snapshot.incoming);
    assert_eq!(view.outgoing, snapshot.outgoing);
    assert_eq!(view.blocked, snapshot.blocked);
    assert_eq!(view.groups, snapshot.groups);
    assert_eq!(view.group_invites, snapshot.group_invites);
    assert_eq!(view.invites.len(), 1);
    assert!(view.online.is_empty() && view.offline.is_empty());
}

mod central {
    //! A friend as Baylee Central shows it, beside what a game gateway knows.
    use super::{Place, Presence, Shown, playing, presence, room};
    use crate::social::place_name;
    use crate::social::shown_by_central as shown_with;
    use central_api::presence::{Activity, Shown as Central, Table};

    fn central(away: bool, activity: Option<Activity>) -> Central {
        Central { away, activity }
    }

    /// What Central shows of a friend that shares no table, beside what the
    /// gateway says.
    fn shown_by_central(central: Central, gateway: Option<&Presence>) -> Presence {
        shown_with(central, None, Some(HERE), gateway)
    }

    const HERE: &str = "https://gateway.example";

    /// A table a friend shares at `origin`.
    fn shared(origin: &str) -> Table {
        Table {
            origin: origin.into(),
            game: "01937d4e-7b1c-7000-8000-000000000001".into(),
            name: "Friday \"draft\"".into(),
            seats: 4,
            taken: 3,
        }
    }

    #[test]
    fn central_alone_says_whether_a_friend_is_away() {
        // The gateway's own status of the friend is never taken, do not
        // disturb included.
        let gateway = presence(Shown::Dnd, Some(Place::Lobby));
        assert_eq!(
            shown_by_central(central(false, None), Some(&gateway)).status,
            Shown::Online
        );
        assert_eq!(
            shown_by_central(central(true, None), Some(&gateway)).status,
            Shown::Away
        );
        assert_eq!(
            shown_by_central(central(true, None), None),
            presence(Shown::Away, Some(Place::Lobby))
        );
    }

    #[test]
    fn a_table_shared_here_is_named_and_can_be_joined_or_watched() {
        let table = shared(HERE);
        assert_eq!(
            shown_with(
                central(false, Some(Activity::Table)),
                Some(&table),
                Some(HERE),
                None
            ),
            presence(
                Shown::Online,
                Some(Place::Room {
                    game: Some(table.game.clone()),
                    name: table.name.clone(),
                    seats: 4,
                    taken: 3,
                    locked: false,
                })
            )
        );
        assert_eq!(
            shown_with(
                central(true, Some(Activity::Playing)),
                Some(&table),
                Some(HERE),
                None
            ),
            presence(
                Shown::Away,
                Some(Place::Playing {
                    game: Some(table.game.clone()),
                    name: table.name.clone(),
                    seats: 4,
                    running_secs: 0,
                })
            )
        );
    }

    #[test]
    fn a_table_shared_at_another_gateway_is_a_name_and_nothing_to_join() {
        for elsewhere in [
            "https://other.example",
            "https://gateway.example:8443",
            "http://127.0.0.1:28766",
        ] {
            let table = shared(elsewhere);
            for here in [Some(HERE), None] {
                let place = shown_with(
                    central(false, Some(Activity::Table)),
                    Some(&table),
                    here,
                    None,
                )
                .place
                .unwrap();
                assert_eq!(place_name(&place), Some("Friday \"draft\""), "{elsewhere}");
                assert!(
                    matches!(
                        place,
                        Place::Room {
                            game: None,
                            seats: 4,
                            taken: 3,
                            ..
                        }
                    ),
                    "{elsewhere}: {place:?}"
                );
            }
        }
        // a client signed in nowhere joins nothing, not even "here"'s
        let place = shown_with(
            central(false, Some(Activity::Playing)),
            Some(&shared(HERE)),
            None,
            None,
        )
        .place;
        assert!(matches!(place, Some(Place::Playing { game: None, .. })));
    }

    #[test]
    fn a_shared_table_out_of_bounds_or_without_an_activity_is_not_used() {
        let mut bad = shared(HERE);
        bad.name = "\u{202E}evil\nline".into();
        let place = shown_with(
            central(false, Some(Activity::Table)),
            Some(&bad),
            Some(HERE),
            None,
        )
        .place
        .unwrap();
        assert_eq!(place_name(&place), None);
        assert!(matches!(
            place,
            Place::Room {
                game: None,
                seats: 0,
                ..
            }
        ));
        let mut full = shared(HERE);
        full.taken = 5;
        assert!(matches!(
            shown_with(
                central(false, Some(Activity::Table)),
                Some(&full),
                Some(HERE),
                None
            )
            .place,
            Some(Place::Room { game: None, .. })
        ));
        // shown online with no activity: the lobby, whatever table it named
        assert_eq!(
            shown_with(central(false, None), Some(&shared(HERE)), Some(HERE), None).place,
            Some(Place::Lobby)
        );
    }

    #[test]
    fn the_gateway_s_own_place_stands_before_a_shared_table() {
        let at_room = presence(Shown::Online, Some(room()));
        assert_eq!(
            shown_with(
                central(false, Some(Activity::Table)),
                Some(&shared(HERE)),
                Some(HERE),
                Some(&at_room)
            )
            .place,
            Some(room())
        );
        // where the gateway disagrees with Central, the shared table speaks
        assert!(matches!(
            shown_with(
                central(false, Some(Activity::Playing)),
                Some(&shared(HERE)),
                Some(HERE),
                Some(&at_room)
            )
            .place,
            Some(Place::Playing { game: Some(_), ref name, .. }) if name == "Friday \"draft\""
        ));
    }

    #[test]
    fn a_game_or_a_table_central_tells_of_has_no_name() {
        for (activity, section) in [(Activity::Playing, 0), (Activity::Table, 1)] {
            let shown = shown_by_central(central(false, Some(activity)), None);
            let place = shown.place.as_ref().unwrap();
            assert_eq!(place_name(place), None, "{activity:?}");
            assert_eq!(
                match place {
                    Place::Playing { game: None, .. } => 0,
                    Place::Room { game: None, .. } => 1,
                    _ => 2,
                },
                section,
                "{activity:?}: nothing to watch or join by"
            );
        }
        assert_eq!(place_name(&playing()), Some("T"));
        assert_eq!(place_name(&room()), Some("R"));
        assert_eq!(place_name(&Place::Lobby), None);
    }

    #[test]
    fn the_gateway_names_the_table_only_where_it_agrees_with_central() {
        let at_game = presence(Shown::Online, Some(playing()));
        let at_room = presence(Shown::Online, Some(room()));
        // Agreeing: the gateway's table, with its name.
        assert_eq!(
            shown_by_central(central(false, Some(Activity::Playing)), Some(&at_game)).place,
            Some(playing())
        );
        assert_eq!(
            shown_by_central(central(true, Some(Activity::Table)), Some(&at_room)).place,
            Some(room())
        );
        // Central says a game, the gateway still a waiting room: a game, unnamed.
        let shown = shown_by_central(central(false, Some(Activity::Playing)), Some(&at_room));
        assert!(matches!(shown.place, Some(Place::Playing { ref name, .. }) if name.is_empty()));
        // A client that reports nothing (an older one): what the gateway sees.
        assert_eq!(
            shown_by_central(central(false, None), Some(&at_game)).place,
            Some(playing())
        );
        // A gateway that shows the friend offline knows no place.
        let gone = presence(Shown::Offline, Some(playing()));
        assert_eq!(
            shown_by_central(central(false, None), Some(&gone)).place,
            Some(Place::Lobby)
        );
    }
}
