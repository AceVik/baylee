use super::fakegw::{Client, Gateway};
use crate::social::ConvId;

#[test]
fn chat_media_needs_an_account_and_the_current_friendship() {
    for friends in [false, true] {
        let mut service = Gateway::default();
        service.handles.insert("0001".into(), "First#0001".into());
        service.handles.insert("0002".into(), "Second#0002".into());
        if friends {
            service.befriend("0001", "0002");
        }
        let mut client = Client::new(&mut service, "0001", "First#0001", 1);
        let dm = ConvId::dm("0001", "0002").unwrap();
        assert!(!client.social.media_allowed(&dm));
        client.social.use_account_transport();
        assert_eq!(client.social.media_allowed(&dm), friends);
        for excluded in [
            ConvId::Global,
            ConvId::dm("0002", "0003").unwrap(),
            ConvId::Table { game: "g1".into() },
            ConvId::Group {
                id: "absent".into(),
            },
        ] {
            assert!(!client.social.media_allowed(&excluded));
        }
    }
}

#[test]
fn a_device_keeps_to_what_was_chosen_or_to_its_own_measure() {
    use crate::social::media::{ROOMS, next_room, room};
    assert_eq!((room(None, false), room(None, true)), (2_000, 500));
    assert_eq!(room(Some(250), false), 250);
    // A settings file somebody wrote into.
    assert_eq!(room(Some(0), false), 2_000);
    assert_eq!(room(Some(u32::MAX), true), 500);
    let mut at = ROOMS[0];
    for next in ROOMS.into_iter().skip(1).chain([ROOMS[0]]) {
        at = next_room(at);
        assert_eq!(at, next);
    }
}
