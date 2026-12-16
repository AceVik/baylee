//! Resolve audience membership in the same ordered loop as travel, logout,
//! party changes and encounter reservations. No message bodies cross this link.
use crate::{groups::Groups, realm::Player};
use baylee_world_protocol::{ChatChannel, RealmOut};
use std::collections::BTreeMap;
use uuid::Uuid;

pub(super) fn audience(
    players: &BTreeMap<Uuid, Player>,
    groups: &Groups,
    guilds: &crate::guild::Guilds,
    session: Uuid,
    request: Uuid,
    channel: ChatChannel,
) -> RealmOut {
    let sender = players.get(&session).filter(|p| !p.busy);
    let mut recipients = Vec::new();
    if let Some(from) = sender {
        if let ChatChannel::Whisper(target) = channel {
            if target != from.c.id
                && let Some((&other, _)) = players.iter().find(|(_, p)| p.c.id == target && !p.busy)
            {
                recipients.extend([session, other]);
            }
        } else {
            let party = groups.roster(session);
            let guild = guilds.of(from.c.id);
            recipients.extend(players.iter().filter_map(|(&id, player)| {
                let member = match channel {
                    ChatChannel::Zone => player.c.zone == from.c.zone,
                    ChatChannel::Party => party.contains(&id),
                    ChatChannel::Guild => guild.is_some_and(|group| group.contains(player.c.id)),
                    ChatChannel::Whisper(_) => false,
                };
                (member && !player.busy).then_some(id)
            }));
        }
    }
    RealmOut::Chat {
        session,
        request,
        author: sender.map_or_else(Uuid::nil, |p| p.c.id),
        recipients,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{progression, realm::Identity};
    use baylee_world_protocol::{Appearance, Point, Zone};
    use tokio::time::Instant;

    fn player(zone: Zone, busy: bool) -> Player {
        let mut c = progression::create(Appearance::default(), 0, Point::default()).unwrap();
        c.zone = zone;
        Player {
            identity: Identity {
                owner: String::new(),
                name: "Rin".into(),
            },
            c,
            busy,
            dirty: false,
            checkpoint: Instant::now(),
        }
    }

    #[test]
    fn zone_excludes_remote_and_busy_players_party_follows_members_across_zones() {
        let [sender, near, far, busy, departed] = std::array::from_fn(|_| Uuid::now_v7());
        let players = BTreeMap::from([
            (sender, player(Zone::Town, false)),
            (near, player(Zone::Town, false)),
            (far, player(Zone::Forest, false)),
            (busy, player(Zone::Town, true)),
        ]);
        let mut groups = Groups::default();
        let now = Instant::now();
        groups.invite(sender, far, now).unwrap();
        let check = |groups: &Groups, from, channel, expected: &[Uuid]| {
            let request = Uuid::now_v7();
            let RealmOut::Chat {
                session,
                request: echoed,
                author,
                recipients,
            } = audience(
                &players,
                groups,
                &crate::guild::Guilds::default(),
                from,
                request,
                channel,
            )
            else {
                panic!("expected audience")
            };
            assert_eq!(session, from);
            assert_eq!(request, echoed);
            if !expected.is_empty() {
                assert_eq!(author, players[&from].c.id);
            }
            assert_eq!(recipients.len(), expected.len());
            assert!(expected.iter().all(|id| recipients.contains(id)));
        };
        check(&groups, sender, ChatChannel::Zone, &[sender, near]);
        check(
            &groups,
            sender,
            ChatChannel::Whisper(players[&far].c.id),
            &[sender, far],
        );
        check(
            &groups,
            sender,
            ChatChannel::Whisper(players[&sender].c.id),
            &[],
        );
        check(
            &groups,
            sender,
            ChatChannel::Whisper(players[&busy].c.id),
            &[],
        );
        check(&groups, sender, ChatChannel::Whisper(Uuid::now_v7()), &[]);
        check(&groups, busy, ChatChannel::Zone, &[]);
        check(&groups, departed, ChatChannel::Zone, &[]);
        check(&groups, sender, ChatChannel::Party, &[]);
        let invitation = groups.invitation(far).unwrap().id;
        groups.answer(far, sender, invitation, true, now).unwrap();
        check(&groups, far, ChatChannel::Party, &[sender, far]);
        groups.leave(sender);
        check(&groups, far, ChatChannel::Party, &[]);
    }
}
