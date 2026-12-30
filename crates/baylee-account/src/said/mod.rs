//! What crosses between the game and the account's program: every type a
//! question or an answer is made of, and what can be checked about one without
//! asking anybody. Nothing here has a key, a session or a connection, so the
//! game may be built with this and without the account ([`crate`]'s features).
#[cfg(feature = "asks")]
mod advent;
#[cfg(feature = "asks")]
mod arrival;
#[cfg(feature = "asks")]
mod assistant;
mod gateway;
#[cfg(feature = "asks")]
mod gateway_import;
#[cfg(feature = "asks")]
mod invites;
#[cfg(feature = "asks")]
mod own;
#[cfg(feature = "asks")]
mod ranked;
#[cfg(feature = "asks")]
mod settings;
#[cfg(feature = "asks")]
mod socket;
#[cfg(feature = "asks")]
mod table_art;
#[cfg(feature = "asks")]
mod tower;

#[cfg(feature = "client")]
pub(crate) use gateway::seat_secret;
pub use gateway::{Admission, ChallengeSeat, Turned};
#[cfg(feature = "asks")]
pub use {
    advent::check_advent_image,
    arrival::Arrival,
    assistant::{Polled, Started},
    gateway_import::GatewayDeckImport,
    invites::{CreatedInvite, FriendInvites, MAX_INVITE_EMAIL, NewInvite, plausible_email},
    own::{
        AccountSummary, Own, OwnPicture, Part, PictureNotice, PictureReason, PictureRefusal, Sent,
        SignedIn, UploadBlock,
    },
    ranked::{
        RankedConsent, RankedDeck, RankedHost, RankedHostDocument, RankedHostDocuments, RankedPlay,
        RankedSeat, SeatRefusal, TableDecks as RankedTableDecks,
    },
    settings::saved_over,
    socket::TicketedSocket,
    table_art::{ArtPages, NextPage, TablePage, Taken},
    tower::{TowerHttp, TowerPlay, TowerSeat, TowerSocket},
};
#[cfg(feature = "client")]
pub(crate) use {
    gateway_import::Reading,
    own::format_profile_handle,
    ranked::{Claim, same_match},
    settings::{overlay, reconcile, retire},
    tower::validate_response,
};
#[cfg(all(test, feature = "client"))]
pub(crate) use {settings::merge, tower::validate_location};
