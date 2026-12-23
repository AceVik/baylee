//! The player's account page (`docs/client.md` §"The account page"): what it
//! reads from Baylee Central, the picture being cut, and what its controls
//! do. The page itself is drawn by `settingsui::account`.
//!
//! Only a native build signs in at Central. A page in the browser has no
//! session there, so its account page opens the website for all of it, as
//! every build does for what a client's session must not do: the password,
//! the recovery key, personal details, gateways.

// PLATFORM(browser): a page has no session at Central; the website does all of
// this there.
#[cfg(not(target_arch = "wasm32"))]
mod desk;
#[cfg(target_arch = "wasm32")]
mod desk {
    use super::{AccountPress, LobbyState};

    pub(crate) const SESSIONS: bool = false;

    /// Nothing is kept: there is nothing to ask.
    #[derive(Default)]
    pub(crate) struct Desk {}

    impl Desk {
        #[allow(clippy::unused_self)]
        pub(crate) const fn chooses_name(&self) -> bool {
            false
        }
    }

    pub(super) fn press(_: AccountPress, state: &mut LobbyState) {
        let Desk {} = state.account;
    }
    pub(crate) fn remove_picture(_: &mut LobbyState) {}
    pub(crate) fn sign_out_others(_: &mut LobbyState) {}
    pub(crate) fn take_name(_: &mut LobbyState, _: String) {}
    pub(super) fn install(_: &mut bevy::prelude::App) {}
}

#[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
pub(crate) use desk::show_sample;
#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) use desk::tests::{all as sample, cut_a_sample};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use desk::{CropView, Page, Photo, Work, ZoomSlider, cut_out, start_dragging, words};
pub(crate) use desk::{Desk, SESSIONS, remove_picture, sign_out_others, take_name};

use crate::lobby::LobbyState;
use baylee_client_core::i18n::Lang;
use baylee_client_core::settings_map::Row;

/// A page of the website about the account.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Site {
    /// Name, picture, e-mail address, personal details, the public page.
    Profile,
    /// Password, recovery key, sessions.
    Security,
    /// The download of everything, and deleting the account.
    // PLATFORM(browser): only the row of a Central session leads there.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    Privacy,
}

impl Site {
    /// Its address, in the player's language.
    pub(crate) fn address(self, lang: Lang) -> String {
        let page = match self {
            Self::Profile => "profile",
            Self::Security => "security",
            Self::Privacy => "privacy",
        };
        format!(
            "{}/{}/account/{page}",
            crate::lobby::central_website_url().trim_end_matches('/'),
            lang.code()
        )
    }
}

/// What a control of the account page does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// PLATFORM(browser): only `Open` is ever drawn there.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub(crate) enum AccountPress {
    /// Opens the website's page in the player's browser.
    Open(Site),
    /// Asks Central again for what it did not answer.
    Retry,
    /// Lets the player choose a picture.
    Choose,
    /// Turns the picture being cut a quarter to the right.
    Turn,
    /// Sends the square.
    Save,
    /// Lays the picture being cut aside.
    Cancel,
    /// Asks before the picture is removed.
    Remove,
    /// Asks before the name in the box becomes the display name.
    TakeName,
    /// Shows the public page, or hides it.
    PublicPage(bool),
    /// Signs the account out on the website.
    EndWebsite,
    /// Signs it out in the browser with this play session.
    EndBrowser([u8; 16]),
    /// Signs it out everywhere but here.
    EndOthers,
    /// Saves what Central stores as a file.
    Export,
}

impl AccountPress {
    /// Carries the press out.
    pub(crate) fn handle(self, state: &mut LobbyState) {
        if let Self::Open(site) = self {
            crate::lobby::open_address(&site.address(state.lobby.lang()), state);
            return;
        }
        desk::press(self, state);
    }
}

/// Whether `row` of the account section has anything to show for whoever is
/// signed in here: most of it is Central's to tell, and only an account
/// signed in there has it.
pub(crate) fn drawn(row: Row, state: &LobbyState) -> bool {
    match row {
        Row::Picture | Row::PublicProfile | Row::AccountEmail | Row::SignedIn | Row::DataExport => {
            state.central_ready()
        }
        Row::DisplayName => state.central_ready() && state.account.chooses_name(),
        Row::OnWebsite => state.central_ready() || state.lobby.central_bound(),
        // Asked of the gateway. An account of Central's ends on the website,
        // and a page in the browser cannot ask for it.
        Row::DeleteAccount => {
            state.lobby.token().is_some() && (SESSIONS || !state.lobby.central_bound())
        }
        _ => true,
    }
}

/// The systems behind the page.
pub(crate) fn install(app: &mut bevy::prelude::App) {
    desk::install(app);
}
