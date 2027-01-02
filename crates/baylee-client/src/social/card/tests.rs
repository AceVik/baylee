use super::*;

#[test]
fn one_link_for_a_message_or_contact_keeps_the_guest_private() {
    let mut world = World::new();
    let entity = world.spawn_empty().id();
    for guest in [true, false] {
        link(&mut world.commands(), entity, "Vale#1002", guest);
        world.flush();
        let card = world.get::<Preview>(entity).unwrap();
        assert_eq!(card.key.is_none(), guest);
        assert!(card.social);
    }
}

#[test]
fn the_current_presence_and_actions_come_from_the_contact() {
    use baylee_client_core::social::{ChatPrefs, Me, Social};
    use baylee_protocol::social::{Down, Friend, Person, Place, Presence, Snapshot};

    use crate::social::OsEntropy;

    let bob = |status| {
        Down::Snapshot(Snapshot {
            friends: vec![Friend {
                person: Person {
                    handle: "Bob#0012".into(),
                    tag: "0012".into(),
                    guest: false,
                },
                since: 0,
                presence: Presence {
                    status,
                    place: Some(Place::Lobby),
                },
            }],
            ..Snapshot::default()
        })
    };
    let me = Me {
        tag: "af03".into(),
        handle: "Alice#af03".into(),
        guest: false,
        gateway: "http://127.0.0.1:1".into(),
    };
    let (mut social, _) =
        Social::start(me, None, None, ChatPrefs::default(), 1_000, &mut OsEntropy);
    let _ = social.on_frame(bob(Shown::Online), 1_000, &mut OsEntropy);
    let mut host = SocialHost {
        machine: Some(social),
        ..default()
    };
    let preview = |host: &SocialHost| {
        let mut card = Preview::person("Bob#0012".into(), false);
        fill(&mut card, None, Some(host), None, None, false, Lang::De);
        card
    };
    let online = preview(&host);
    assert!(
        online
            .actions
            .iter()
            .any(|a| matches!(&a.2,DrawerPress::Whisper(tag) if tag=="0012"))
    );
    assert!(
        !online
            .actions
            .iter()
            .any(|a| matches!(a.2, DrawerPress::AddRecent(_)))
    );
    host.machine
        .as_mut()
        .unwrap()
        .on_frame(bob(Shown::Offline), 2000, &mut OsEntropy);
    assert_ne!(online.presence, preview(&host).presence);
}
