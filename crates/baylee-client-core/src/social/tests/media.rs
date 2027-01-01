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
