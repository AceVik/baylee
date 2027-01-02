//! A named watch needs agreement from the seated account. Only a fresh
//! contacts read on the account worker may authorize the requesting tag.
use super::{SocialHost, Up, http};
use baylee_client_core::{
    lobby::Screen,
    social::{doing, invites, presence::Table},
};
use baylee_protocol::social::Status;
use std::sync::{Mutex, mpsc};

/// How many questions a minute are looked at. A gateway may be anybody's, and
/// one that could ask about every public tag would read the contacts off the
/// answers, which Central does not show it.
const ASKED_A_MINUTE: u32 = 60;

/// The questions of the minute that began at `since`. It outlives the game
/// and the connection, or the gateway could begin again by dropping it.
#[derive(Default)]
pub(super) struct Asked {
    since: u64,
    count: u32,
}

impl Asked {
    fn admit(&mut self, now: u64) -> bool {
        if now.saturating_sub(self.since) >= 60_000 {
            *self = Self {
                since: now,
                count: 0,
            };
        }
        self.count = self.count.saturating_add(1);
        self.count <= ASKED_A_MINUTE
    }
}

#[derive(Default)]
pub(super) struct Following {
    game: Option<String>,
    confirmed: Option<Table>,
    retry: u64,
    checks: Vec<Check>,
}

struct Check {
    request: String,
    tag: String,
    game: String,
    reply: Mutex<mpsc::Receiver<bool>>,
}

impl Following {
    pub(super) fn offer(&mut self, gateway: &str, game: String, name: &str, seats: u8) {
        if self.game.as_ref() != Some(&game) {
            return;
        }
        let table = Table {
            game,
            origin: doing::origin_of(gateway).unwrap_or_default(),
            name: doing::plain(name, Table::MAX_NAME_CHARS),
            seats,
            taken: seats,
        };
        self.confirmed = table.valid().then_some(table);
    }
}

/// A missing or stale lobby row says nothing about a live seat. Ask its
/// gateway once after handover and after each reconnect.
pub(in crate::social) fn playing(
    host: &mut SocialHost,
    screen: &Screen,
    ranked: Option<&str>,
    finished: bool,
    now: u64,
) -> Option<Table> {
    let bridge = host.central.as_mut()?;
    let following = &mut bridge.following;
    let game = match (ranked, screen) {
        (Some(id), _) if !finished => id,
        (None, Screen::Seated(seat)) if !seat.local && !seat.watching() && !finished => {
            &seat.game_id
        }
        _ => {
            *following = Following::default();
            return None;
        }
    };
    if following.game.as_deref() != Some(game) {
        *following = Following {
            game: Some(game.to_owned()),
            ..Following::default()
        };
    }
    if bridge.game_welcomed
        && bridge.game.watch_offers
        && bridge.settings_heard
        && bridge.game.settings.share_table
        && bridge.game.settings.friend_watch
        && following.confirmed.is_none()
        && now >= following.retry
    {
        following.retry = now.saturating_add(15_000);
        if let Ok(frame) = serde_json::to_string(&Up::WatchOffer {
            game: game.to_owned(),
            previous: None,
        }) {
            host.socket.send(frame);
        }
    }
    following.confirmed.clone()
}

/// Whether the gateway has spoken and knows nothing of named visits: the
/// lobby's listing is then all there is to say which game is shared.
pub(in crate::social) fn older_gateway(host: &SocialHost) -> bool {
    host.central
        .as_ref()
        .is_some_and(|b| b.game_welcomed && b.settings_heard && !b.game.watch_offers)
}

/// Whether this device holds the seat asked about. Another device of the
/// account leaves the answer to the one that does.
fn seated(host: &SocialHost, game: &str) -> bool {
    host.machine()
        .is_some_and(|machine| machine.playing_game(game))
}

fn answer(host: &SocialHost, request: String, allow: bool) {
    if let Ok(frame) = serde_json::to_string(&Up::WatchAnswer { request, allow }) {
        host.socket.send(frame);
    }
}

fn eligible(host: &SocialHost, game: &str, tag: &str) -> bool {
    host.machine().is_some_and(|machine| {
        machine.status() != Status::Invisible
            && machine.contacts().is_friend(tag)
            && !machine.contacts().is_blocked(tag)
    }) && seated(host, game)
        && host.central.as_ref().is_some_and(|bridge| {
            bridge.handle.ws_live()
                && bridge.handle.takes_tables()
                && bridge.status.shared_game(game)
                && bridge.game.settings.friend_watch
                && bridge.game.settings.share_table
                && bridge.settings_heard
                && bridge
                    .following
                    .confirmed
                    .as_ref()
                    .is_some_and(|t| t.game == game)
        })
}

pub(super) fn ask(host: &mut SocialHost, game: String, tag: String, request: String) {
    if request.len() > 36 || !seated(host, &game) {
        return;
    }
    let now = super::now_ms();
    if !host.central.as_mut().is_some_and(|b| b.asked.admit(now)) {
        return;
    }
    // A disconnected device has no fresh answer. A new ticket still needs a
    // yes, but a missed question cannot withdraw a running visit.
    if !host
        .central
        .as_ref()
        .is_some_and(|b| b.handle.ws_live() && b.handle.takes_tables() && b.settings_heard)
    {
        return;
    }
    // A no at once frees the gateway's place for the next question. The
    // viewer is told no sooner than after a silence.
    if !eligible(host, &game, &tag) {
        answer(host, request, false);
        return;
    }
    let Some(bridge) = host.central.as_mut() else {
        return;
    };
    if bridge.following.checks.len() >= 4 {
        return;
    }
    let (send, reply) = mpsc::sync_channel(1);
    let viewer = tag.clone();
    if bridge.handle.submit(async move |account| {
        if let Ok(contacts) = http::contacts(account).await {
            let friend = contacts.iter().any(|c| {
                matches!(c.relation, baylee_account::social::Relation::Friend)
                    && invites::tag(&c.person) == viewer
            });
            let _ = send.send(friend);
        }
    }) {
        bridge.following.checks.push(Check {
            request,
            tag,
            game,
            reply: Mutex::new(reply),
        });
    }
}

pub(super) fn tick(host: &mut SocialHost) {
    let Some(bridge) = host.central.as_mut() else {
        return;
    };
    if bridge.following.checks.is_empty() {
        return;
    }
    let mut done = Vec::new();
    bridge.following.checks.retain_mut(|check| {
        let Ok(receiver) = check.reply.get_mut() else {
            return false;
        };
        match receiver.try_recv() {
            Ok(allowed) => {
                done.push((
                    check.request.clone(),
                    check.game.clone(),
                    check.tag.clone(),
                    allowed,
                ));
                false
            }
            Err(mpsc::TryRecvError::Empty) => true,
            Err(mpsc::TryRecvError::Disconnected) => false,
        }
    });
    for (request, game, tag, allowed) in done {
        if !allowed || eligible(host, &game, &tag) {
            answer(host, request, allowed);
        }
    }
}
