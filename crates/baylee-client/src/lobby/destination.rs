//! A table can open from either the gateway lobby or an Adventure visit.
//! Only the former owns a shell camera, lobby inputs and activity cards.

use crate::DuelPhase;
use bevy::prelude::*;

#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) enum Destination {
    #[default]
    Lobby,
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    Adventure,
    /// The shell owns the screen while the original visit stays connected.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    AdventureDeck,
}

impl Destination {
    /// The deck builder still belongs to the Adventure visit, but uses the
    /// shell's camera, input, scrollbars and other retained controls.
    #[allow(clippy::unused_self)] // a page asks nothing of it
    pub(super) const fn shows_shell(self) -> bool {
        #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
        {
            !matches!(self, Self::Adventure)
        }
        #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
        {
            true
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct LobbyShown;

/// Existing headless and seat-only clients have no destination state.
pub(crate) fn away(destination: Option<Res<State<Destination>>>) -> bool {
    destination.is_some_and(|d| *d.get() != Destination::Lobby)
}

impl ComputedStates for LobbyShown {
    type SourceStates = (Destination, DuelPhase);

    fn compute((destination, phase): Self::SourceStates) -> Option<Self> {
        (destination.shows_shell() && phase == DuelPhase::Closed).then_some(Self)
    }
}

/// Keep only a public, scoped discovery result in the shell. Network handles
/// and credentials live exclusively in the native connection.
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
#[derive(Default)]
pub(crate) struct Entry {
    pub(crate) available: Option<(u64, u64)>,
    pub(crate) unavailable: Option<(u64, u64)>,
    pub(crate) retry: bool,
    pub(crate) requested: bool,
    pub(crate) deck: Option<crate::world::decks::Session>,
}

impl super::LobbyState {
    /// The account's session at the gateway it is signed in to, where nothing
    /// is left to agree to. Another sign-in or gateway is another one.
    pub(crate) fn world_session(&self) -> Option<(u64, u64)> {
        (self.can_play_online()
            && !self.gateway.is_empty()
            && !self.terms.up()
            && !self.central_terms_pending())
        .then_some((self.gateway_epoch, self.lobby.session_serial()))
    }
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
impl super::LobbyState {
    /// The lobby feed and the world socket can receive the same revocation.
    /// The first one delivered changes the epoch, discarding the duplicate.
    pub(crate) fn world_session_ended(&self, mailbox: &super::Mailbox, reason: super::Phrase) {
        if let Ok(mut replies) = mailbox.0.lock() {
            let said = reason.text(self.lobby.lang()).to_owned();
            let closed = Box::new(super::Reply::ClosedSaying(said));
            replies.push(super::Reply::Remote(self.gateway_epoch, closed));
        }
    }

    /// Ask the normal authenticated seat-discovery flow to recover a chair
    /// if the world connection was lost between allocation and delivery.
    pub(crate) fn check_adventure_seat(&mut self, mailbox: &super::Mailbox) {
        if matches!(self.lobby.screen(), super::Screen::Table) && self.lobby.awaiting().is_none() {
            super::http::dispatch(self, mailbox, Some(super::LobbyRequest::ListSeats));
        }
    }

    pub(crate) fn can_adventure(&self) -> bool {
        self.adventure.available.is_some()
            && self.adventure.available == self.world_session()
            && self.free_to_adventure()
    }

    /// Only a locally launched world is expected to exist before discovery.
    pub(crate) fn checking_local_world(&self) -> bool {
        self.stack_gateway.as_deref() == Some(self.gateway.as_str())
            && self.world_session().is_some()
            && self.free_to_adventure()
            && !self.can_adventure()
    }

    pub(crate) fn can_retry_local_world(&self) -> bool {
        self.checking_local_world() && self.adventure.unavailable == self.world_session()
    }

    /// An Adventure stack can share Central with earlier, incompatible
    /// gateways. Offer the normal switcher there, never an unverified entry.
    pub(crate) fn adventure_switch(&self) -> Option<&str> {
        let target = self.stack_gateway.as_deref()?;
        (target != self.gateway
            && self.central_ready()
            && self.world_session().is_some()
            && self.free_to_adventure()
            && !self.can_adventure())
        .then_some(target)
    }

    /// How the Adventure stands on the home's map, and what a press there
    /// does: enter, ask again, or go to the gateway it runs at.
    pub(super) fn way_to_adventure(
        &self,
    ) -> (baylee_client_core::lobby::home::Stand, Option<super::Press>) {
        use super::{HubPress, Press};
        use baylee_client_core::lobby::home::{Stand, Why};
        if self.can_adventure() {
            (Stand::Open, Some(Press::Hub(HubPress::Adventure)))
        } else if self.can_retry_local_world() {
            (
                Stand::Barred(Why::Unreachable),
                Some(Press::Hub(HubPress::RetryAdventure)),
            )
        } else if self.checking_local_world() {
            (Stand::Barred(Why::Asking), None)
        } else if self.adventure_switch().is_some() {
            (
                Stand::Closed,
                Some(Press::Header(super::header::HeaderPress::SwitchGateway)),
            )
        } else {
            (Stand::Missing, None)
        }
    }

    fn free_to_adventure(&self) -> bool {
        self.showing_play()
            && matches!(self.lobby.screen(), super::Screen::Table)
            && self.lobby.awaiting().is_none()
            && super::header::seated(self).is_none()
            && self.ranked_net.free_to_explore()
    }
}
