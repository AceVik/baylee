//! Shared native Central transport. Strict TLS even in debug builds; never the game's relaxed TLS policy.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(feature = "client")]
mod account;
#[cfg(feature = "client")]
mod tower;
#[cfg(any(feature = "client", feature = "tower-host"))]
pub use baylee_tower_api as tower_api;
#[cfg(feature = "tower-host")]
mod tower_host;
#[cfg(feature = "client")]
pub use tower::{TowerHttp, TowerSocket};
#[cfg(feature = "tower-host")]
pub use tower_host::{Refused as TowerRefused, TowerHost};
pub mod chat;
pub mod client_record;
pub mod data;
pub mod decks;
pub mod reports;
#[cfg(feature = "client")]
pub use account::TowerPlay;
#[cfg(feature = "client")]
pub use account::check_advent_image;
#[cfg(feature = "client")]
pub use account::{
    Account, CreatedInvite, FriendInvites, GatewayDeckImport, MAX_INVITE_EMAIL, NewInvite,
    PairedSession, PairingClaim, friend_invite_info, funding_read, plausible_email, saved_over,
};
#[cfg(feature = "client")]
pub use account::{
    AccountSummary, Own, OwnPicture, Part, PictureNotice, PictureReason, PictureRefusal, Sent,
    SignedIn, UploadBlock,
};
#[cfg(feature = "client")]
pub use account::{
    RankedConsent, RankedHost, RankedHostDocument, RankedHostDocuments, RankedModelPlay,
    RankedPlay, RankedTableDecks, SeatRefusal, player_awards, player_games, ranked_read,
};
#[path = "gateway.rs"]
mod admission;
mod http;
#[cfg(target_arch = "wasm32")]
mod page;
#[cfg(target_arch = "wasm32")]
mod route {
    use std::sync::OnceLock;
    /// Spike only: Central's own origin, and where a page reaches it.
    pub static ROUTE: OnceLock<(String, String)> = OnceLock::new();
    pub(crate) fn page_route(url: &str) -> String {
        match ROUTE.get() {
            Some((from, to)) => url.replacen(from.as_str(), to, 1),
            None => url.to_owned(),
        }
    }
}
#[cfg(feature = "client")]
pub use admission::TowerSeat;
#[cfg(feature = "client")]
pub use admission::{
    Administration, Following, ListedGateway, RankedDeck, RankedSeat, Reading, Refusal,
};
pub use admission::{Admission, ChallengeSeat, GatewayHttp, Turned};
pub use central_api::{
    Bearer, Endpoint, Error, SignedToken, Token, admin, advent, assistant, challenges,
    chat as chat_api, email, funding, gateway, groups, owner, picture, profile, ranked, social,
    terms, wire,
};
#[cfg(feature = "client")]
pub use central_client as sdk;
pub use http::CentralHttp;
#[cfg(target_arch = "wasm32")]
pub use route::ROUTE;
#[cfg(target_arch = "wasm32")]
use route::page_route;

#[cfg(test)]
mod chat_tests;
#[cfg(test)]
mod data_tests;
#[cfg(all(test, feature = "client"))]
mod library_tests;
#[cfg(test)]
mod transport_tests;
