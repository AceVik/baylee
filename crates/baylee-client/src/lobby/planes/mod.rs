//! Same-device exercise. Never creates a room or joins matchmaking. The lobby
//! has no way in until 0.5.1 brings Planechase as a kind of table
//! (`docs/client-lobby.md`).
use super::{Hub, List, LobbyState, press::Cx};
use baylee_cards::planechase::{Action, Table};

mod draw;
#[cfg(test)]
mod tests;
pub(super) use draw::draw;

pub(super) struct Practice {
    epoch: u64,
    session: u64,
    table: Table,
}

pub(super) fn available(state: &LobbyState) -> bool {
    (state.hub == Hub::Tables || state.hub == Hub::Play && !state.book_open())
        && state.lobby.awaiting().is_none()
        && (state.lobby.offline() || state.lobby.token().is_some())
        && !state.draft.visible(state)
}

pub(super) fn current(state: &LobbyState) -> Option<&Practice> {
    state.planes.as_ref().filter(|p| {
        p.epoch == state.gateway_epoch
            && p.session == state.lobby.session_serial()
            && available(state)
    })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Press {
    /// No button opens it in 0.5.0; the board's own tests do.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "returns with 0.5.1 as a kind of table")
    )]
    Open,
    Back,
    Reset,
    Act(Action),
}

impl Press {
    pub(super) fn handle(self, cx: Cx<'_, '_, '_, '_, '_>) {
        let state = &mut **cx.state;
        let valid = match self {
            Self::Open => available(state) && current(state).is_none(),
            Self::Reset | Self::Back | Self::Act(_) => current(state).is_some(),
        };
        if !valid {
            return;
        }
        match self {
            Self::Open | Self::Reset => {
                state.planes = Some(Practice {
                    epoch: state.gateway_epoch,
                    session: state.lobby.session_serial(),
                    table: Table::new(crate::host::fresh_seed()),
                });
                cx.scrolled.set(List::Planes, 0.);
            }
            Self::Back => state.planes = None,
            Self::Act(action) => {
                if let Some(practice) = &mut state.planes {
                    practice.table.act(action);
                }
            }
        }
    }
}
