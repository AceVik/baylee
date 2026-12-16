//! A single message at a time per authenticated link. Only this sender's
//! socket waits for the audience and block check. The coordinator never
//! sees the body, the public tag, account IDs or the block list.
use super::{Peer, Relay};
use crate::{Shared, sessions, social::Social};
use baylee_protocol::social::WhispersFrom;
use baylee_world_protocol::{
    ChatChannel, ChatMessage, Event, GatewayIn, Notice, PARTY_LIMIT, ZONE_LIMIT, valid_chat,
};
use std::time::{Duration, Instant};
use tokio::sync::oneshot;
use uuid::Uuid;

pub(super) struct Profile {
    pub name: String,
    pub tag: String,
    pub guest: bool,
}

pub(super) struct Request {
    id: Uuid,
    reply: oneshot::Sender<(Uuid, Vec<Uuid>)>,
}

impl Relay {
    fn request(
        &self,
        session: Uuid,
        channel: ChatChannel,
    ) -> Option<oneshot::Receiver<(Uuid, Vec<Uuid>)>> {
        let mut routes = self.routes.lock();
        let route = routes.get_mut(&session)?;
        if !route.live.as_ref()?.stands(sessions::now()) {
            return None;
        }
        let request = Uuid::now_v7();
        let (reply, receive) = oneshot::channel();
        if !self.upstream.send(&GatewayIn::Chat {
            session,
            request,
            channel,
        }) {
            return None;
        }
        route.audience = Some(Request { id: request, reply });
        Some(receive)
    }

    /// Late, unsolicited and replayed replies have no waiting writer.
    pub(in crate::world) fn audience(
        &self,
        session: Uuid,
        request: Uuid,
        author: Uuid,
        recipients: Vec<Uuid>,
    ) {
        let mut routes = self.routes.lock();
        if let Some(route) = routes.get_mut(&session)
            && route.audience.as_ref().is_some_and(|r| r.id == request)
            && let Some(pending) = route.audience.take()
        {
            let _ = pending.reply.send((author, recipients));
        }
    }

    fn admit(
        &self,
        social: &Social,
        account: &str,
        guest: bool,
        text: &str,
        now: Instant,
    ) -> Result<(), Notice> {
        if !social.on() {
            return Err(Notice::Unavailable);
        }
        if !valid_chat(text) {
            return Err(Notice::ChatInvalid);
        }
        // The per-account allowance is shared across reconnects and devices.
        // A second bound limits the cost of a broadcast and its database read.
        if !social.admit_send(account, guest, now) || !self.chat_rate.lock().admit(now) {
            return Err(Notice::ChatLimited);
        }
        Ok(())
    }

    fn accounts(&self, ids: &[Uuid]) -> Vec<(Uuid, Uuid)> {
        let routes = self.routes.lock();
        let now = sessions::now();
        ids.iter()
            .filter_map(|&id| {
                let live = routes.get(&id)?.live.as_ref()?;
                if !live.stands(now) {
                    return None;
                }
                Some((id, Uuid::try_parse(live.account()).ok()?))
            })
            .collect()
    }
}

impl Peer {
    pub(in crate::world) async fn chat(
        &self,
        state: &Shared,
        channel: ChatChannel,
        text: String,
    ) -> bool {
        let send = self.send_chat(state, channel, text);
        match tokio::time::timeout(Duration::from_secs(1), send).await {
            Ok(Ok(())) => true,
            Ok(Err(reason)) => self.relay.send_player(self.id, &Event::Notice(reason)),
            Err(_) => self
                .relay
                .send_player(self.id, &Event::Notice(Notice::Interrupted)),
        }
    }

    async fn send_chat(
        &self,
        state: &Shared,
        channel: ChatChannel,
        text: String,
    ) -> Result<(), Notice> {
        if !channel.valid() {
            return Err(Notice::ChatInvalid);
        }
        let profile = self.profile.as_ref().ok_or(Notice::Unavailable)?;
        let live = self.live.as_ref().ok_or(Notice::Unavailable)?;
        self.relay.admit(
            &state.social,
            live.account(),
            profile.guest,
            &text,
            Instant::now(),
        )?;
        let answer = self
            .relay
            .request(self.id, channel)
            .ok_or(Notice::Interrupted)?;
        let (author, mut ids) = answer.await.map_err(|_| Notice::Interrupted)?;
        let (limit, refusal) = match channel {
            ChatChannel::Zone => (ZONE_LIMIT, Notice::Unavailable),
            ChatChannel::Party => (PARTY_LIMIT, Notice::Party),
            ChatChannel::Guild => (baylee_world_protocol::GUILD_LIMIT, Notice::Unavailable),
            ChatChannel::Whisper(_) => (2, Notice::Unavailable),
        };
        if ids.len() > limit || !ids.contains(&self.id) {
            return Err(refusal);
        }
        ids.sort_unstable();
        ids.dedup();
        let recipients = self.relay.accounts(&ids);
        let sender = Uuid::try_parse(live.account()).map_err(|_| Notice::Unavailable)?;
        let event = Event::Chat(ChatMessage {
            channel,
            author,
            text,
            name: profile.name.clone(),
            tag: profile.tag.clone(),
        });
        if !event.valid() {
            return Err(Notice::Unavailable);
        }
        if matches!(channel, ChatChannel::Whisper(_)) {
            let [(a, first), (b, second)] = recipients.as_slice() else {
                return Err(Notice::Unavailable);
            };
            let (other, partner) = if (*a, *first) == (self.id, sender) {
                (*b, *second)
            } else if (*b, *second) == (self.id, sender) {
                (*a, *first)
            } else {
                return Err(Notice::Unavailable);
            };
            if !may_whisper(state, sender, partner).await?
                || !live.stands(sessions::now())
                || !self.relay.routes.lock().contains_key(&self.id)
                || !self.relay.send_player(other, &event)
            {
                return Err(Notice::Unavailable);
            }
            self.relay.send_player(self.id, &event);
            return Ok(());
        }
        let accounts: Vec<_> = recipients.iter().map(|&(_, account)| account).collect();
        let blocked = baylee_db::social::blockers_of(&state.db, sender, &accounts)
            .await
            .map_err(|_| Notice::Interrupted)?;
        if !live.stands(sessions::now()) || !self.relay.routes.lock().contains_key(&self.id) {
            return Err(Notice::Unavailable);
        }
        self.deliver(&event, &recipients, &blocked);
        Ok(())
    }

    fn deliver(&self, event: &Event, recipients: &[(Uuid, Uuid)], blocked: &[Uuid]) {
        for &(session, account) in recipients {
            if !blocked.contains(&account) {
                self.relay.send_player(session, event);
            }
        }
    }
}

async fn may_whisper(state: &Shared, sender: Uuid, partner: Uuid) -> Result<bool, Notice> {
    if sender == partner {
        return Ok(false);
    }
    let relation = baylee_db::social::relation(&state.db, sender, partner)
        .await
        .map_err(|_| Notice::Interrupted)?;
    if relation.blocked || relation.blocks_me {
        return Ok(false);
    }
    if relation.friend {
        return Ok(true);
    }
    let settings = baylee_db::social::settings_of(&state.db, &[partner])
        .await
        .map_err(|_| Notice::Interrupted)?;
    Ok(settings.first().is_some_and(|(_, prefs)| {
        WhispersFrom::from_code(prefs.whispers_from) == WhispersFrom::FriendsAndTables
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_chat_when_social_is_off_and_both_limits_apply_before_lookup() {
        let (relay, _rx) = Relay::new();
        let social = Social::new(true, 1);
        let now = Instant::now();
        assert_eq!(
            relay.admit(&Social::new(false, 1), "one", false, "Hi", now),
            Err(Notice::Unavailable)
        );
        let admit = |id, guest| relay.admit(&social, id, guest, "Hi", now);
        for _ in 0..4 {
            assert_eq!(admit("one", true), Ok(()));
        }
        assert_eq!(admit("one", true), Err(Notice::ChatLimited));
        for _ in 0..8 {
            assert_eq!(admit("two", false), Ok(()));
        }
        assert_eq!(admit("three", false), Err(Notice::ChatLimited));
        assert_eq!(
            relay.admit(&social, "one", true, "Hi", now + Duration::from_secs(3)),
            Ok(())
        );
    }
}
