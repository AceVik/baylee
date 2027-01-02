//! Shared native Central transport. Strict TLS even in debug builds; never the game's relaxed TLS policy.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(feature = "client")]
mod account;
#[cfg(any(feature = "asks", feature = "http"))]
mod said;
#[cfg(feature = "client")]
mod tower;
#[cfg(feature = "tower-host")]
mod tower_host;

// PLATFORM(browser): the browser makes the requests, and its worker waits and tells the time its own way.
#[cfg(all(feature = "http", target_arch = "wasm32"))]
#[path = "machine/page.rs"]
mod machine;
#[cfg(all(feature = "http", not(target_arch = "wasm32")))]
#[path = "machine/desktop.rs"]
mod machine;

#[cfg(feature = "http")]
#[path = "gateway.rs"]
mod admission;
pub mod chat;
#[cfg(feature = "asks")]
pub mod clerk;
pub mod client_record;
#[cfg(feature = "asks")]
pub mod covers;
pub mod data;
pub mod decks;
#[cfg(feature = "http")]
mod http;
pub mod reports;
pub use baylee_protocol::player_replays;

#[cfg(any(feature = "asks", feature = "tower-host"))]
pub use baylee_tower_api as tower_api;
pub use central_api::{
    Bearer, Deployment, Endpoint, Error, SignedToken, Token, admin, advent, assistant, book, call,
    challenges, chat as chat_api, device, email, funding, gateway, groups, owner, picture, profile,
    ranked, social, terms, wire,
};
#[cfg(feature = "client")]
pub use central_client as sdk;
// PLATFORM(browser): pages have neither native file routes nor a local seal.
#[cfg(all(feature = "client", not(target_arch = "wasm32")))]
pub use machine::{calls, chat_media, quick};
#[cfg(feature = "asks")]
pub use said::{
    AccountSummary, Arrival, ArtPages, CreatedInvite, FriendInvites, GatewayDeckImport,
    MAX_INVITE_EMAIL, NewInvite, NextPage, Own, OwnPicture, Part, PictureNotice, PictureReason,
    PictureRefusal, Polled, RankedConsent, RankedDeck, RankedHost, RankedHostDocument,
    RankedHostDocuments, RankedPlay, RankedSeat, RankedTableDecks, SeatRefusal, Sent, SignedIn,
    Started, TablePage, Taken, TicketedSocket, TowerHttp, TowerPlay, TowerSeat, TowerSocket,
    UploadBlock, check_advent_image, plausible_email, saved_over,
};
#[cfg(any(feature = "asks", feature = "http"))]
pub use said::{Admission, ChallengeSeat, Turned};
#[cfg(feature = "tower-host")]
pub use tower_host::{Refused as TowerRefused, TowerHost};
#[cfg(feature = "client")]
pub use {
    account::{
        Account, PairedSession, PairingClaim, RankedModelPlay, friend_invite_info, funding_read,
        player_awards, player_games, ranked_read,
    },
    admission::{Administration, Eyes, Following, ListedGateway, Reading, Refusal},
};
#[cfg(feature = "http")]
pub use {admission::GatewayHttp, http::CentralHttp};

#[cfg(test)]
mod chat_tests;
#[cfg(test)]
mod data_tests;
#[cfg(all(test, feature = "client"))]
mod library_tests;
#[cfg(all(test, feature = "http"))]
mod transport_tests;
