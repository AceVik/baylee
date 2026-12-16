//! Private one-way bookmarks. Only subscribers get presence changes.
use crate::{player::ResultOf, realm::Realm};
use baylee_world_protocol::{Event, FRIEND_LIMIT, Friend, Notice};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

#[derive(Default)]
pub(super) struct Directories {
    by_session: BTreeMap<Uuid, Vec<Friend>>,
    dirty: BTreeSet<Uuid>,
}

impl Directories {
    fn changed(&mut self, hero: Uuid) {
        for (&session, entries) in &self.by_session {
            if entries.iter().any(|f| f.id == hero) {
                self.dirty.insert(session);
            }
        }
    }

    pub fn enter(&mut self, session: Uuid, hero: Uuid, entries: Vec<Friend>) {
        self.changed(hero);
        if !entries.is_empty() {
            self.dirty.insert(session);
        }
        self.by_session.insert(session, entries);
    }

    pub fn leave(&mut self, session: Uuid, hero: Uuid) {
        self.by_session.remove(&session);
        self.dirty.remove(&session);
        self.changed(hero);
    }
}

impl Realm<'_> {
    pub(super) async fn edit_friend(&mut self, session: Uuid, id: Uuid, add: bool) -> ResultOf<()> {
        let me = &self.players[&session];
        let entries = self
            .friends
            .by_session
            .get(&session)
            .ok_or(Notice::Unavailable)?;
        if id == me.c.id
            || entries.iter().any(|f| f.id == id) == add
            || (add && entries.len() >= FRIEND_LIMIT)
        {
            return Err(Notice::Unavailable.into());
        }
        let name = if add {
            let target = &self.players[&self.session_for(id).ok_or(Notice::Unavailable)?];
            Some(target.identity.character_name(&target.c).to_owned())
        } else {
            None
        };
        self.db
            .edit_friend(&me.identity.owner, me.c.id, id, name.as_deref())
            .await?;
        let entries = self.friends.by_session.entry(session).or_default();
        if let Some(name) = name {
            entries.push(Friend {
                id,
                name,
                online: true,
            });
            entries.sort_by_key(|f| f.id);
        } else {
            entries.retain(|f| f.id != id);
        }
        self.friends.dirty.insert(session);
        Ok(())
    }

    pub(super) fn publish_friends(&mut self) {
        if self.friends.dirty.is_empty() {
            return;
        }
        let online: BTreeSet<_> = self.players.values().map(|p| p.c.id).collect();
        for session in std::mem::take(&mut self.friends.dirty) {
            let Some(player) = self.players.get(&session) else {
                continue;
            };
            let mut entries = self.friends.by_session[&session].clone();
            for entry in &mut entries {
                entry.online = online.contains(&entry.id);
            }
            self.send(
                session,
                Event::Friends {
                    me: player.c.id,
                    entries,
                },
            );
        }
    }
}

#[test]
fn presence_only_refreshes_subscribers_and_leaving_drops_pending_updates() {
    let [subscriber, peer, guest, owner_id, peer_id, guest_id] =
        std::array::from_fn(|_| Uuid::now_v7());
    let mut friends = Directories::default();
    friends.enter(
        subscriber,
        owner_id,
        vec![Friend {
            id: peer_id,
            name: "Rin".into(),
            online: false,
        }],
    );
    friends.dirty.clear();
    friends.enter(guest, guest_id, vec![]);
    assert!(friends.dirty.is_empty());
    friends.enter(peer, peer_id, vec![]);
    assert_eq!(
        std::mem::take(&mut friends.dirty),
        BTreeSet::from([subscriber])
    );
    friends.leave(peer, peer_id);
    assert_eq!(friends.dirty, BTreeSet::from([subscriber]));
    friends.leave(subscriber, owner_id);
    assert!(friends.dirty.is_empty());
}
