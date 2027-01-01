//! Local gateway selection, independent of account-owned preferences.
#[allow(clippy::wildcard_imports)] // the lobby widget vocabulary
use super::*;
use baylee_client_core::lobby::gateway_info::Warning;
use baylee_client_core::lobby::gateway_list;

mod bars;
pub(super) mod card;
mod crest;
mod face;
mod grid;
mod keys;
mod menu;
mod motion;
mod stack;
#[cfg(feature = "dev-control")]
mod staged;
mod state;
#[cfg(test)]
mod tests;
mod words;

pub(super) use face::{Room, face};
#[cfg(test)]
pub(super) use grid::ROWS_IN_SIGHT;
pub(super) use keys::{Rested, begin, menu_has_the_keys, on_show};
pub(super) use menu::{GatewayPress, draw as menu};
pub(super) use stack::stack_gateway;
#[cfg(feature = "dev-control")]
pub(crate) use staged::Staged;
pub(crate) use state::Picker;
pub(super) use words::{WARNING_GLYPH, title_of, words_of};

/// The systems behind the cards; what they draw is [`face`]'s. [`begin`] and
/// [`menu_has_the_keys`] stand in the lobby's own chain, right after `ui`.
pub(super) fn install(app: &mut App) {
    use crate::shellkit::focus::{FocusSystems, FocusVisuals};
    use bevy::ui::UiSystems;
    crest::install(app);
    app.init_resource::<motion::Moves>()
        .add_systems(
            Update,
            (
                (face::save_wakes, state::settle).before(super::ui),
                (keys::rows, keys::menus_open)
                    .chain()
                    .after(FocusSystems)
                    .before(super::ui),
            )
                .run_if(in_state(super::destination::LobbyShown)),
        )
        .add_systems(
            PostUpdate,
            (
                motion::play.before(UiSystems::Layout),
                keys::follow.after(UiSystems::Layout).before(FocusVisuals),
            )
                .run_if(in_state(super::destination::LobbyShown)),
        );
}

/// Whether the cards can be pressed. A private Central shelf read can
/// continue while the player browses hosts.
fn picker_ready(state: &LobbyState) -> bool {
    let busy = if state.central_ready() {
        state.central_admitting()
    } else {
        state.lobby.busy()
    };
    !busy && state.adding.is_none()
}

/// Accept only an HTTP(S) origin/base path, with no embedded credentials, and no name of
/// the deployment this client does not belong to (`deployment::is_foreign`).
/// The live gateway's former address is today's (`gateway_list::moved`).
pub(super) fn normalize(value: &str) -> Option<String> {
    if baylee_client_core::deployment::is_foreign(value) {
        return None;
    }
    let url = url::Url::parse(value.trim()).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return None;
    }
    Some(gateway_list::moved(url.as_str().trim_end_matches('/')).to_string())
}
