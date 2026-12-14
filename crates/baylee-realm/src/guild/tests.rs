use super::*;
use crate::{chat, groups::Groups, progression, realm::Identity};
use baylee_world_protocol::{Appearance, ChatChannel, GuildMember, Point, Zone};

fn player(name: &str) -> Player {
    let c = progression::create(Appearance::default(), 0, Point::default()).unwrap();
    Player {
        identity: Identity {
            owner: String::new(),
            name: name.into(),
        },
        c,
        busy: false,
        dirty: false,
        checkpoint: Instant::now(),
    }
}

#[test]
fn guild_invitations_are_session_bound_one_use_and_time_limited() {
    let [a, b, c] = std::array::from_fn(|_| Uuid::now_v7());
    let mut players = BTreeMap::from([(a, player("Sol")), (b, player("Rin")), (c, player("Ama"))]);
    let mut groups = Guilds::default();
    let mut guild = Guild {
        id: Uuid::now_v7(),
        name: "Iron Rose".into(),
        members: vec![GuildMember {
            id: players[&a].c.id,
            name: "Sol".into(),
            online: false,
        }],
    };
    groups.install(guild.clone());
    let now = Instant::now();
    let guest = players[&b].c.id;
    assert_eq!(
        groups.invite(&players, c, guest, now),
        GuildResult::Unavailable
    );
    assert_eq!(groups.invite(&players, a, guest, now), GuildResult::Sent);
    let id = groups.offers[&b].public.id;
    assert!(groups.redeem(c, id).is_none());
    assert!(groups.redeem(b, Uuid::now_v7()).is_none());
    assert!(groups.redeem(b, id).is_some());
    assert!(groups.redeem(b, id).is_none());
    assert_eq!(groups.invite(&players, a, guest, now), GuildResult::Sent);
    assert!(groups.redeem(b, id).is_none());
    groups.expire(&players, now + Duration::from_secs(60));
    assert!(groups.offers.is_empty());
    guild.members.push(GuildMember {
        id: guest,
        name: "Rin".into(),
        online: false,
    });
    groups.install(guild);
    players.get_mut(&b).unwrap().c.zone = Zone::Forest;
    let mut out = Vec::new();
    groups.publish(&players, now, &mut out);
    assert_eq!(out.len(), 2);
    for packet in out {
        let RealmOut::Player {
            session,
            event: Event::Guild(view),
        } = packet
        else {
            panic!("expected a private roster")
        };
        assert_ne!(session, c);
        assert!(view.valid());
        assert_eq!(view.me, players[&session].c.id);
        assert!(
            view.guild
                .unwrap()
                .members
                .iter()
                .all(|member| member.online)
        );
    }
    let RealmOut::Chat { recipients, .. } = chat::audience(
        &players,
        &Groups::default(),
        &groups,
        a,
        Uuid::now_v7(),
        ChatChannel::Guild,
    ) else {
        panic!("expected chat audience")
    };
    assert_eq!(recipients.len(), 2);
    assert!(recipients.contains(&a) && recipients.contains(&b));
    players.remove(&b);
    groups.disconnect(b, guest, &players);
    let mut out = Vec::new();
    groups.publish(&players, now, &mut out);
    assert_eq!(out.len(), 1);
    let RealmOut::Player {
        event: Event::Guild(view),
        ..
    } = &out[0]
    else {
        panic!("expected remaining keeper")
    };
    assert!(!view.guild.as_ref().unwrap().members[1].online);
}
