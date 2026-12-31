//! What the game reads without its account: Central's public pages, and what a
//! gateway shows to whoever names it. On a desktop the caller's own thread
//! reads it. A page's game cannot wait, so there a worker reads it, and not
//! the account's: that one is busy while it answers, and what strangers wrote
//! has no business beside the key.
use super::{far::Far, wire::Crosses};
use crate::{
    Error, TablePage,
    advent::{self, SeatLooks},
    decks::DeckDraft,
    funding::Funding,
    ranked,
    social::FriendInvitePreview,
};
use central_api::{
    awards::PlayerAwards,
    games::{GameCursor, PlayerGames},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zeroize::Zeroizing;
#[cfg(feature = "client")]
use {crate::Endpoint, crate::GatewayHttp};

/// One line per errand: the variant of [`Errand`] and [`Fetched`], the method
/// of [`Errands`], and who reads it.
macro_rules! errands {
    ($(
        $(#[doc = $doc:literal])+
        $variant:ident: $method:ident($($field:ident: $kind:ty),*) -> $answer:ty
            = |$central:ident| $work:expr;
    )+) => {
        /// One errand.
        pub enum Errand {
            $($(#[doc = $doc])+ $variant($($kind),*),)+
        }

        /// What the [`Errand`] of the same name brought.
        #[allow(clippy::large_enum_variant)] // one at a time, never stored in number
        pub enum Fetched {
            $(
                #[doc = concat!("Answers [`Errand::", stringify!($variant), "`].")]
                $variant(Result<$answer, Error>),
            )+
        }

        /// An [`Errand`] on its way to another program.
        #[derive(Serialize, Deserialize)]
        #[allow(clippy::large_enum_variant)] // as above
        pub(crate) enum ErrandWire {
            $($variant($(<$kind as Crosses>::Wire),*),)+
        }

        /// A [`Fetched`] on its way back.
        #[derive(Serialize, Deserialize)]
        #[allow(clippy::large_enum_variant)] // as above
        pub(crate) enum FetchedWire {
            $($variant(<Result<$answer, Error> as Crosses>::Wire),)+
        }

        impl Crosses for Errand {
            type Wire = ErrandWire;
            fn out(self) -> ErrandWire {
                match self {
                    $(Self::$variant($($field),*) => ErrandWire::$variant($($field.out()),*),)+
                }
            }
            fn back(wire: ErrandWire) -> Result<Self, Error> {
                Ok(match wire {
                    $(ErrandWire::$variant($($field),*) =>
                        Self::$variant($(Crosses::back($field)?),*),)+
                })
            }
        }

        impl Crosses for Fetched {
            type Wire = FetchedWire;
            fn out(self) -> FetchedWire {
                match self {
                    $(Self::$variant(answer) => FetchedWire::$variant(answer.out()),)+
                }
            }
            fn back(wire: FetchedWire) -> Result<Self, Error> {
                Ok(match wire {
                    $(FetchedWire::$variant(answer) => Self::$variant(Crosses::back(answer)?),)+
                })
            }
        }

        #[cfg(feature = "client")]
        impl Errand {
            /// Runs it. `central` is the Central of this program, which no
            /// errand names itself.
            #[must_use]
            pub fn run(self, central: &Endpoint) -> Fetched {
                match self {
                    $(Self::$variant($($field),*) => {
                        let $central = central;
                        Fetched::$variant($work)
                    })+
                }
            }
        }

        impl Errands {
            $(
                $(#[doc = $doc])+
                ///
                /// # Errors
                /// It could not be read, or is not what was asked for.
                pub async fn $method(&self, $($field: $kind),*) -> Result<$answer, Error> {
                    match self.fetch(Errand::$variant($($field),*)).await {
                        Some(Fetched::$variant(answer)) => answer,
                        _ => Err(Error::Unavailable),
                    }
                }
            )+
        }
    };
}

/// Runs errands, here or in another program.
pub struct Errands(By);

enum By {
    #[cfg(feature = "client")]
    Here(Endpoint),
    Far(Far),
}

impl Errands {
    /// Runs them on the caller's thread, which waits.
    #[cfg(feature = "client")]
    #[must_use]
    pub const fn here(central: Endpoint) -> Self {
        Self(By::Here(central))
    }

    pub(super) const fn far(far: Far) -> Self {
        Self(By::Far(far))
    }

    async fn fetch(&self, errand: Errand) -> Option<Fetched> {
        match &self.0 {
            #[cfg(feature = "client")]
            By::Here(central) => Some(errand.run(central)),
            By::Far(far) => far.fetch(errand).await,
        }
    }
}

/// A gateway as the game names it: any `https` one beside the live Central, a
/// loopback one beside a local.
#[cfg(feature = "client")]
fn gateway(central: &Endpoint, origin: &str) -> Result<GatewayHttp, Error> {
    if central.legacy_origin().is_some() {
        GatewayHttp::live(origin)
    } else {
        GatewayHttp::development(origin)
    }
}

errands! {
    /// Reads a public leaderboard, a season or a published profile.
    Ranked: ranked_read(request: ranked::Request) -> ranked::Response
        = |central| crate::account::ranked_read(central, request);
    /// Reads what a player's public profile shows of their awards, by the full
    /// handle.
    Awards: player_awards(handle: String) -> PlayerAwards
        = |central| crate::account::player_awards(central, &handle);
    /// Published standings, including current places by format.
    PlayerSeasons: player_seasons(handle: String) -> Option<central_api::book::PlayerSeasons>
        = |central| central_client::player_seasons(&crate::CentralHttp::new(central.clone()), &handle);
    /// Published covers only, by the full public handle.
    PlayerDecks: player_decks(handle: String) -> Option<central_api::book::PlayerDecks>
        = |central| central_client::player_decks(&crate::CentralHttp::new(central.clone()), &handle);
    /// Reads a page of the ranked games a player's public profile shows.
    Games: player_games(handle: String, after: Option<GameCursor>) -> PlayerGames
        = |central| crate::account::player_games(central, &handle, after);
    /// Finished games a visitor can see here. None when unavailable on this gateway.
    PlayerReplays: player_replays(origin: String, bearer: Zeroizing<String>, handle: String, after: Option<Uuid>, limit: u8)
        -> Option<crate::player_replays::PlayerReplays>
        = |central| gateway(central, &origin)
            .and_then(|gateway| gateway.player_replays(&bearer, &handle, after, limit));
    /// A spectator recording, as gzip JSON Lines. None when unavailable here.
    PlayerTape: player_replay_tape(origin: String, bearer: Zeroizing<String>, handle: String, game: Uuid)
        -> Option<Vec<u8>>
        = |central| gateway(central, &origin)
            .and_then(|gateway| gateway.player_replay_tape(&bearer, &handle, game));
    /// Reads what Baylee costs and what was given.
    Funding: funding_read() -> Funding = |central| crate::account::funding_read(central);
    /// Reads whom a friend invite is from.
    Invite: friend_invite_info(code: String) -> FriendInvitePreview
        = |central| crate::account::friend_invite_info(central, &code);
    /// Reads a published deck from its gateway, with the gateway's own bearer.
    PublishedDeck: published_deck(origin: String, bearer: Zeroizing<String>, id: Uuid, version: u64)
        -> DeckDraft
        = |central| gateway(central, &origin)
            .and_then(|gateway| gateway.published_deck(&bearer, id, version));
    /// Reads what the seats of an ordinary table wear, with the token of one of them.
    TableLooks: table_looks(origin: String, game: Uuid, seat: Zeroizing<String>)
        -> [SeatLooks; 8]
        = |central| gateway(central, &origin)
            .and_then(|gateway| gateway.advent_table_looks(game, seat.as_str()));
    /// Reads a page of what one of them wears, with that token.
    TableArt: table_art(origin: String, game: Uuid, seat: Zeroizing<String>, page: TablePage)
        -> advent::Response
        = |central| gateway(central, &origin)
            .and_then(|gateway| gateway.advent_table_page(game, seat.as_str(), &page));
}
