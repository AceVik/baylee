//! The pictures of an event the stub hands to a table: everybody who presents
//! something wears the same sleeve and nothing else.

use central_api::advent::table::{HostRequest, HostResponse, Worn};
use central_api::advent::{AssetMeta, AssetPage, Finish, Kind, Mime};

/// The sleeve's bytes; nobody here decodes them.
pub const SLEEVE: [u8; 1024] = [0x5a; 1024];

/// What is told of it.
#[must_use]
pub fn sleeve() -> AssetMeta {
    AssetMeta {
        mat_framing: None,
        tier: Finish::Standard,
        digest: [9; 32],
        size: 1024,
        mime: Mime::Webp,
        width: 630,
        height: 880,
    }
}

pub(super) fn reply(request: &HostRequest) -> Option<HostResponse> {
    match request {
        HostRequest::Closed { .. } => Some(HostResponse::Closed),
        HostRequest::Confirm { .. } => Some(HostResponse::Confirmed {
            worn: Worn {
                event_sleeve: Some(sleeve()),
                event_playmat: None,
            },
            valid_for: 600,
        }),
        HostRequest::Art {
            kind: Kind::Sleeve,
            offset: 0,
            cached: None,
            ..
        } => Some(HostResponse::Asset {
            page: AssetPage {
                asset: sleeve(),
                offset: 0,
                bytes: SLEEVE.to_vec(),
            },
        }),
        HostRequest::Art {
            kind: Kind::Sleeve,
            cached: Some(_),
            ..
        } => Some(HostResponse::Cached { asset: sleeve() }),
        _ => None,
    }
}
