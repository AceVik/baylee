//! Both friend menus use the same permission and bind a click to the game
//! that was actually shown. A listing can veto a share, never create one.
use super::{Social, SocialHost};
use crate::hud::glyph;
use crate::lobby::LobbyState;
use baylee_client_core::lobby::{Lobby, Screen};
use baylee_client_core::social::{ChatPhrase, Intent};
use baylee_protocol::social::{Place, Presence, Shown};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Action {
    Join,
    Watch,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct Visit {
    tag: String,
    game: String,
    action: Action,
}

impl Visit {
    /// The way to watch a friend's game, for a row without a gateway.
    #[cfg(test)]
    pub(super) fn watching(tag: &str) -> Self {
        Self {
            tag: tag.into(),
            game: "game".into(),
            action: Action::Watch,
        }
    }

    pub(super) fn offered(
        machine: &Social,
        tag: &str,
        state: Option<&LobbyState>,
        in_duel: bool,
    ) -> Option<Self> {
        let lobby = &state?.lobby;
        if in_duel
            || lobby.busy()
            || !lobby.can_play_online()
            || !matches!(lobby.screen(), Screen::Table)
        {
            return None;
        }
        let friend = machine.contacts().friend(tag)?;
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
        })
    }

    pub(super) fn label(&self) -> ChatPhrase {
        match self.action {
            Action::Join => ChatPhrase::JoinFriendTable,
            Action::Watch => ChatPhrase::WatchFriendGame,
        }
    }

    pub(super) fn icon(&self) -> char {
        match self.action {
            Action::Join => glyph::ARROW_RIGHT,
            Action::Watch => glyph::EYE,
        }
    }

    pub(super) fn press(self, host: &mut SocialHost, state: Option<&LobbyState>, in_duel: bool) {
        let current = host
            .machine()
            .and_then(|machine| Self::offered(machine, &self.tag, state, in_duel));
        if current.as_ref() != Some(&self) {
            return;
        }
        host.act(match self.action {
            Action::Join => Intent::Join { tag: self.tag },
            Action::Watch => Intent::Watch { tag: self.tag },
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
