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

// PLATFORM(browser): the browser makes the requests, and its worker waits and tells the time its own way.
#[cfg(target_arch = "wasm32")]
#[path = "machine/page.rs"]
mod machine;
#[cfg(not(target_arch = "wasm32"))]
#[path = "machine/desktop.rs"]
mod machine;

pub mod chat;
#[cfg(feature = "client")]
pub mod clerk;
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
#[cfg(feature = "client")]
pub use admission::TowerSeat;
#[cfg(feature = "client")]
pub use admission::{
    Administration, Eyes, Following, ListedGateway, RankedDeck, RankedSeat, Reading, Refusal,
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

#[cfg(test)]
mod chat_tests;
#[cfg(test)]
mod data_tests;
#[cfg(all(test, feature = "client"))]
mod library_tests;
#[cfg(test)]
mod transport_tests;
