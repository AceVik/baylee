//! How this client's own update stands, for the places that have to say that
//! a gateway is newer than it.
//!
//! "Update required" is right only while the player has to do something. A
//! gateway runs a new version before the client's packages are published, and
//! a client that fetches its update by itself then says that it is coming,
//! that it arrives, or that a restart is all it takes.

use crate::i18n::Phrase;

pub mod games;

/// How this client's own update stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Updating {
    /// Nothing comes by itself: the player switched it off, the installation
    /// takes none, or nothing newer is known. The player updates.
    #[default]
    ByHand,
    /// It is being prepared, and is fetched as soon as it is published.
    Awaited,
    /// It is being prepared, and the player installs it: this installation
    /// does not do it by itself.
    Preparing,
    /// It is on its way to this device.
    Arriving,
    /// It is there and starts with the client.
    Ready,
    /// It is there, and waits for a networked game this player has a seat at
    /// ([`games`]).
    AfterGame,
    /// A browser's page: loading it again is the update.
    Page,
}

impl Updating {
    /// The strip under the header, while the chosen gateway is too new for
    /// this client's games.
    #[must_use]
    pub fn strip(self) -> Phrase {
        match self {
            Self::ByHand => Phrase::ShellUpdateRequired,
            other => other.at_a_table(),
        }
    }

    /// The same as the front page's beam says it, in a word or two.
    #[must_use]
    pub fn short(self) -> Phrase {
        match self {
            Self::ByHand | Self::Page => Phrase::HomeUpdate,
            Self::Awaited | Self::Preparing | Self::Arriving | Self::AfterGame => {
                Phrase::HomeUpdateComing
            }
            Self::Ready => Phrase::HomeUpdateReady,
        }
    }

    /// What a table that speaks a newer protocol than this client says.
    #[must_use]
    pub fn at_a_table(self) -> Phrase {
        match self {
            Self::ByHand => Phrase::ClientOutdated,
            Self::Awaited => Phrase::NewerGatewayAwaited,
            Self::Preparing => Phrase::NewerGatewayPreparing,
            Self::Arriving => Phrase::NewerGatewayArriving,
            Self::Ready => Phrase::NewerGatewayReady,
            Self::AfterGame => Phrase::UpdateWaitsForGame,
            Self::Page => Phrase::WebReload,
        }
    }
}

/// The most characters of a version a gateway names that are looked at.
const LONGEST: usize = 48;

/// A build's release, as a version names it: without a leading `v`, the
/// `+build.…` part and the commit in brackets (`baylee_build::short`).
/// Nothing for what is too long to be one.
#[must_use]
pub fn release_of(version: &str) -> &str {
    let version = version.trim();
    let version = version.strip_prefix('v').unwrap_or(version);
    let release = version.split([' ', '+']).next().unwrap_or_default();
    if release.len() > LONGEST { "" } else { release }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;

    #[test]
    fn only_a_client_updated_by_hand_is_told_that_an_update_is_required() {
        for lang in Lang::ALL {
            let required = Updating::ByHand.strip().text(lang);
            for state in [
                Updating::Awaited,
                Updating::Preparing,
                Updating::Arriving,
                Updating::Ready,
                Updating::AfterGame,
            ] {
                assert_ne!(state.strip().text(lang), required, "{lang:?} {state:?}");
                assert_ne!(
                    state.short().text(lang),
                    Updating::ByHand.short().text(lang)
                );
            }
        }
    }

    #[test]
    fn a_release_is_read_out_of_what_a_build_calls_itself() {
        assert_eq!(
            release_of("v0.5.4-beta.1+build.7 (abcdef0123)"),
            "0.5.4-beta.1"
        );
        assert_eq!(release_of(" 0.5.4 "), "0.5.4");
        assert_eq!(release_of(&"9".repeat(200)), "");
    }
}
