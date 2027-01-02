//! Both friend menus use the same permission and bind a click to the game
//! that was actually shown. A listing can veto a share, never create one.
use super::{ChatUi, Social, SocialHost};
use crate::hud::glyph;
use crate::lobby::LobbyState;
use baylee_client_core::Lang;
use baylee_client_core::lobby::{Lobby, Screen};
use baylee_client_core::social::doing::origin_of;
use baylee_client_core::social::{ChatPhrase, Intent};
use baylee_protocol::social::{Place, Presence, Shown};

/// The action a contact can offer now.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Action {
    /// Sit in a free chair.
    Join,
    /// Follow the friend here.
    Watch,
    /// Ask before switching to another known gateway.
    WatchElsewhere,
}

/// A row or menu action bound to the person and game it showed.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Visit {
    tag: String,
    game: String,
    action: Action,
    destination: Option<(String, String)>,
}

impl Visit {
    /// The way to watch a friend's game, for a row without a gateway.
    #[cfg(test)]
    pub(super) fn watching(tag: &str) -> Self {
        Self {
            tag: tag.into(),
            game: "game".into(),
            action: Action::Watch,
            destination: None,
        }
    }

    /// The current action, or none if the player cannot visit this friend.
    #[must_use]
    pub fn offered(
        machine: &Social,
        tag: &str,
        state: Option<&LobbyState>,
        in_duel: bool,
    ) -> Option<Self> {
        let state = state?;
        let lobby = &state.lobby;
        #[cfg(feature = "dev-control")]
        let staged = state.seeded_social;
        #[cfg(not(feature = "dev-control"))]
        let staged = false;
        if in_duel
            || lobby.busy()
            || (!lobby.can_play_online() && !staged)
            || !matches!(lobby.screen(), Screen::Table)
            || machine.contacts().is_blocked(tag)
        {
            return None;
        }
        let friend = machine.contacts().friend(tag)?;
        if friend.presence.status != Shown::Offline
            && matches!(
                friend.presence.place,
                Some(Place::Playing { game: None, .. })
            )
            && lobby.awaiting().is_none()
            && baylee_client_core::lobby::strips::strip(lobby).is_none()
            && !state.one_gateway()
            && let Some((origin, game)) = remote(state, tag)
            && let Some(url) = trusted(state, &origin)
        {
            let name =
                baylee_client_core::lobby::gateway_list::display_name(&url, state.probes.get(&url))
                    .to_owned();
            return Some(Self {
                tag: tag.into(),
                game,
                action: Action::WatchElsewhere,
                destination: Some((url, name)),
            });
        }
        let (game, action) = target(&friend.presence, lobby)?;
        if action == Action::Join
            && (lobby.awaiting().is_some()
                || baylee_client_core::lobby::strips::strip(lobby).is_some())
        {
            return None;
        }
        if machine.table().is_some_and(|table| table.game == game)
            || lobby.table().is_some_and(|seat| seat.game_id == game)
        {
            return None;
        }
        Some(Self {
            tag: tag.into(),
            game: game.into(),
            action,
            destination: None,
        })
    }

    /// Which action to show.
    #[must_use]
    pub const fn action(&self) -> Action {
        self.action
    }

    /// The translated label, including the destination for a switch.
    #[must_use]
    pub fn words(&self, lang: Lang) -> String {
        if let Some((_, name)) = &self.destination {
            return ChatPhrase::WatchAtGateway.fill(lang, &[name]);
        }
        self.label().text(lang).to_owned()
    }

    pub(super) fn label(&self) -> ChatPhrase {
        match self.action {
            Action::Join => ChatPhrase::JoinFriendTable,
            Action::Watch => ChatPhrase::WatchFriendGame,
            Action::WatchElsewhere => ChatPhrase::WatchAtGateway,
        }
    }

    /// The matching mark in the icon font.
    #[must_use]
    pub fn icon(&self) -> char {
        match self.action {
            Action::Join => glyph::ARROW_RIGHT,
            Action::Watch => glyph::EYE,
            Action::WatchElsewhere => glyph::GLOBE,
        }
    }

    /// Repeat the checks at release before sending the intent.
    pub fn press(self, host: &mut SocialHost, state: Option<&LobbyState>, in_duel: bool) {
        let current = host
            .machine()
            .and_then(|machine| Self::offered(machine, &self.tag, state, in_duel));
        if current.as_ref() != Some(&self) {
            return;
        }
        host.act(match self.action {
            Action::Join => Intent::Join { tag: self.tag },
            Action::Watch | Action::WatchElsewhere => Intent::Watch { tag: self.tag },
        });
    }
}

/// The same-gateway id comes exclusively from friend presence. A search or
/// a different page can legitimately leave the game out of the listing.
fn target<'a>(presence: &'a Presence, lobby: &Lobby) -> Option<(&'a str, Action)> {
    if presence.status == Shown::Offline {
        return None;
    }
    let (game, action) = match presence.place.as_ref()? {
        Place::Room {
            game: Some(id),
            seats,
            taken,
            locked: false,
            ..
        } if taken < seats => (id, Action::Join),
        Place::Playing { game: Some(id), .. } => (id, Action::Watch),
        _ => return None,
    };
    if let Some(row) = lobby.games().iter().find(|row| row.id == *game) {
        if row.locked || row.yours || row.seated() {
            return None;
        }
        match action {
            Action::Join if row.rematch || !row.joinable() => return None,
            Action::Watch if !row.watchable() => return None,
            _ => {}
        }
    }
    Some((game, action))
}

fn remote(state: &LobbyState, tag: &str) -> Option<(String, String)> {
    #[cfg(feature = "dev-control")]
    if state.seeded_social && tag == "fa04" {
        return Some(("https://watch.example".into(), "away".into()));
    }
    let table = state.central_handle()?.playing_at(tag)?;
    Some((table.origin, table.game))
}

/// A friend's address is only a comparison key. Dial the full saved address.
fn trusted(state: &LobbyState, origin: &str) -> Option<String> {
    #[cfg(feature = "dev-control")]
    if state.seeded_social && origin == "https://watch.example" {
        return Some("https://watch.example".into());
    }
    if !state.central_ready()
        || state.central_pending()
        || state.one_gateway()
        || state.lobby.guest()
    {
        return None;
    }
    if origin_of(&state.gateway).as_deref() == Some(origin) {
        return None;
    }
    known(state, origin)
}

fn known(state: &LobbyState, origin: &str) -> Option<String> {
    state
        .gateways
        .iter()
        .find(|url| origin_of(url).as_deref() == Some(origin))
        .cloned()
        .or_else(|| state.central_handle()?.listed_origin(origin))
}

#[derive(Clone, Debug)]
pub(crate) struct Follow {
    pub(crate) player: baylee_client_table::WatchingFriend,
    pub(crate) game: String,
    pub(crate) gateway: String,
    title: String,
    home: crate::lobby::Hub,
    origin: String,
    account: Option<u64>,
    panels: Panels,
    pub(crate) travelling: bool,
    /// The gateway and the friend's client know named visits. An older
    /// gateway closes the chat socket at a frame it cannot read, so without
    /// this no rematch is asked for.
    pub(crate) named: bool,
    pub(crate) next: Option<String>,
    pub(crate) continue_visit: bool,
    check_at: u64,
}

#[derive(Clone, Debug)]
struct Panels {
    drawer: bool,
    chat: bool,
}

impl Follow {
    pub(crate) fn question(&self, lang: Lang) -> String {
        ChatPhrase::ConfirmWatchAt.fill(lang, &[&self.title, &self.player.name])
    }

    pub(crate) fn still_shared(&self, state: &LobbyState) -> bool {
        state.central_ready()
            && !state.central_pending()
            && !state.one_gateway()
            && !state.lobby.guest()
            && self.same_account(state)
            && remote(state, &self.player.tag).is_some_and(|(origin, game)| {
                self.game == game && known(state, &origin).as_deref() == Some(self.gateway.as_str())
            })
    }

    fn same_account(&self, state: &LobbyState) -> bool {
        self.account == state.central_handle().map(|h| h.library_epoch())
    }

    pub(crate) fn return_gateway(&self, state: &LobbyState) -> Option<String> {
        if self.origin == state.gateway
            || !self.same_account(state)
            || state.lobby.guest()
            || state.one_gateway()
            || !state.central_ready()
            || state.central_pending()
        {
            return None;
        }
        state
            .gateways
            .iter()
            .find(|url| **url == self.origin)
            .cloned()
    }

    pub(crate) fn restore(self, state: &mut LobbyState, ui: Option<&mut ChatUi>) {
        state.hub = self.home;
        if let Some(ui) = ui {
            ui.drawer = self.panels.drawer;
            ui.open = self.panels.chat;
        }
    }
}

pub(super) fn follow(
    state: &mut LobbyState,
    machine: &Social,
    ui: &mut ChatUi,
    tag: &str,
    in_duel: bool,
) {
    let Some(visit) =
        Visit::offered(machine, tag, Some(state), in_duel).filter(|v| v.action != Action::Join)
    else {
        state
            .lobby
            .say(ChatPhrase::FriendWatchUnavailable.text(state.lobby.lang()));
        return;
    };
    let travelling = visit.destination.is_some();
    let (gateway, title) = visit
        .destination
        .unwrap_or_else(|| (state.gateway.clone(), String::new()));
    let follow = Follow {
        player: baylee_client_table::WatchingFriend {
            tag: tag.into(),
            name: machine.shown_name(&machine.person(tag)),
            ranked: matches!(
                machine.contacts().friend(tag).and_then(|f| f.presence.place.as_ref()),
                Some(Place::Playing { name, .. }) if baylee_protocol::social::ranked_format(name).is_some()
            ),
        },
        game: visit.game,
        gateway,
        title,
        travelling,
        home: state.hub,
        origin: state.gateway.clone(),
        account: state.central_handle().map(|h| h.library_epoch()),
        panels: Panels {
            drawer: ui.drawer,
            chat: ui.open,
        },
        named: true,
        next: None,
        continue_visit: false,
        check_at: 0,
    };
    if travelling {
        state.confirmation = Some(crate::lobby::confirm::Destructive::WatchFriend(Box::new(
            follow,
        )));
    } else if state.lobby.watch_table(&follow.game) {
        state.friend_visit = Some(follow);
    } else {
        return;
    }
    ui.drawer = false;
    ui.open = false;
    ui.typing = false;
}

pub(crate) fn ended(state: &mut LobbyState) {
    state
        .lobby
        .say(ChatPhrase::FriendGameEnded.text(state.lobby.lang()));
}

/// A confirmed switch can outlive a session at the old gateway. Never
/// follow a different game, a different origin or a different sign-in.
pub(super) fn arrive(state: &mut bevy::prelude::ResMut<LobbyState>) {
    let Some(visit) = state.friend_visit.as_ref().filter(|v| v.travelling) else {
        return;
    };
    if !state.central_ready()
        || !visit.same_account(state)
        || visit.gateway != state.gateway
        || !state.gateway_selected
    {
        state.friend_visit = None;
        return;
    }
    if !matches!(state.lobby.screen(), Screen::Table) || state.lobby.busy() {
        return;
    }
    let Some(mut visit) = state.friend_visit.take() else {
        return;
    };
    if visit.still_shared(state) && state.lobby.watch_table(&visit.game) {
        visit.travelling = false;
        state.friend_visit = Some(visit);
    } else {
        ended(state);
    }
}

/// Two games can have the same name. Only the gateway knows their parent.
pub(super) fn rematch(state: &mut bevy::prelude::ResMut<LobbyState>, host: &SocialHost, now: u64) {
    let Some(visit) = state
        .friend_visit
        .as_ref()
        .filter(|v| v.named && !v.player.ranked)
    else {
        return;
    };
    let Some(machine) = host.machine() else {
        return;
    };
    let tag = &visit.player.tag;
    let game = machine.contacts().friend(tag).and_then(|friend| {
        if friend.presence.status == Shown::Offline || machine.contacts().is_blocked(tag) {
            return None;
        }
        match &friend.presence.place {
            Some(Place::Playing { game: Some(id), .. }) if id != &visit.game => Some(id),
            _ => None,
        }
    });
    let next = game.filter(|id| machine.watch_rematch() == Some(id.as_str()));
    if visit.next.as_ref() != next {
        if let Some(visit) = &mut state.friend_visit {
            visit.next = next.cloned();
        }
        state.replays.end_redraw = true;
    } else if let Some(game) = game
        && next.is_none()
        && now >= visit.check_at
    {
        let query = baylee_protocol::social::Up::WatchOffer {
            game: game.clone(),
            previous: Some(visit.game.clone()),
        };
        if let Ok(frame) = serde_json::to_string(&query) {
            host.socket.send(frame);
        }
        if let Some(visit) = &mut state.friend_visit {
            visit.check_at = now.saturating_add(15_000);
        }
    }
}
