//! Account and guest participants use only their current home table's seat.
use super::GatewayHttp;
use crate::{
    ArtPages, Error, TablePage, Taken,
    advent::{self, AssetMeta, Kind, SeatLooks},
};
use serde::Deserialize;
use std::collections::BTreeMap;
use uuid::Uuid;

#[derive(Deserialize)]
struct Look {
    #[serde(default)]
    event_sleeve: Option<AssetMeta>,
    #[serde(default)]
    event_playmat: Option<AssetMeta>,
}

fn checked_variants(reply: &advent::Response) -> Result<(AssetMeta, Option<AssetMeta>), Error> {
    let advent::Response::Variants { asset, hevc } = reply else {
        return Err(Error::Rejected);
    };
    asset.validate()?;
    if let Some(other) = hevc {
        other.validate()?;
        let expected = AssetMeta {
            digest: other.digest,
            size: other.size,
            ..*asset
        };
        if *other != expected || other.digest == asset.digest {
            return Err(Error::Rejected);
        }
    }
    Ok((*asset, *hevc))
}

/// Who reads what a table wears.
#[derive(Clone, Copy)]
pub enum Eyes<'a> {
    /// Whoever sits there, with their seat's token.
    Seat(&'a str),
    /// An administrator of the gateway who follows the game, with their session.
    Administrator(&'a str),
}

impl<'a> From<&'a str> for Eyes<'a> {
    fn from(seat_token: &'a str) -> Self {
        Self::Seat(seat_token)
    }
}

impl<'a> Eyes<'a> {
    const fn bearer(self) -> &'a str {
        match self {
            Self::Seat(bearer) | Self::Administrator(bearer) => bearer,
        }
    }

    /// Where the looks of `game` are, or one of their pictures.
    fn at(self, origin: &str, game: Uuid, picture: bool) -> String {
        match (self, picture) {
            (Self::Seat(_), false) => format!("{origin}/games/{game}/cosmetics"),
            (Self::Seat(_), true) => format!("{origin}/games/{game}/event-art"),
            (Self::Administrator(_), false) => format!("{origin}/manage/games/{game}/looks"),
            (Self::Administrator(_), true) => format!("{origin}/manage/games/{game}/look-art"),
        }
    }

    fn eligible(self, game: Uuid) -> Result<(), Error> {
        let plain = |token: &str| {
            token.len() == 64
                && token
                    .bytes()
                    .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        };
        if game.get_version_num() != 7
            || game.get_variant() != uuid::Variant::RFC4122
            || matches!(self, Self::Seat(token) if !plain(token))
        {
            return Err(Error::Rejected);
        }
        Ok(())
    }
}

impl GatewayHttp {
    /// Read only event cosmetics visible to this seat at its ordinary table.
    ///
    /// # Errors
    /// Rejects an expired seat, malformed metadata and oversized responses.
    pub fn advent_table_looks<'a>(
        &self,
        game: Uuid,
        eyes: impl Into<Eyes<'a>>,
    ) -> Result<[SeatLooks; 8], Error> {
        let eyes = eyes.into();
        eyes.eligible(game)?;
        let reply = self
            .agent
            .get(eyes.at(&self.origin, game, false))
            .header(advent::framing::CAPABILITY_HEADER, "1")
            .header("Authorization", format!("Bearer {}", eyes.bearer()))
            .call()
            .map_err(|_| Error::Unavailable)?;
        let raw: BTreeMap<u8, Look> = crate::http::decode_response(reply)?;
        let mut seats = [SeatLooks::default(); 8];
        for (index, look) in raw {
            let dest = seats.get_mut(usize::from(index)).ok_or(Error::Rejected)?;
            for asset in [look.event_sleeve, look.event_playmat]
                .into_iter()
                .flatten()
            {
                asset.validate()?;
            }
            *dest = SeatLooks {
                sleeve: look.event_sleeve,
                playmat: look.event_playmat,
            };
        }
        Ok(seats)
    }

    /// Read the exact visible art through its home gateway with the current game seat.
    ///
    /// # Errors
    /// Refuses stale game/seat authorizations, changed metadata and unbounded ranges.
    pub fn advent_table_asset<'a>(
        &self,
        game: Uuid,
        eyes: impl Into<Eyes<'a>>,
        seat: u8,
        kind: Kind,
        meta: &AssetMeta,
        active: impl Fn() -> bool,
    ) -> Result<Vec<u8>, Error> {
        self.advent_table_asset_if_changed(game, eyes, (seat, kind), meta, None, active)?
            .ok_or(Error::Rejected)
    }

    /// Ask the home table to authorize this exact slot again. Only a confirmed
    /// digest at offset zero returns `None`. A full reply still works on a hit.
    ///
    /// # Errors
    /// Refuses revoked seats, unsolicited cache hits, changed metadata and invalid images.
    pub fn advent_table_asset_if_changed<'a>(
        &self,
        game: Uuid,
        eyes: impl Into<Eyes<'a>>,
        slot: (u8, Kind),
        meta: &AssetMeta,
        cached: Option<advent::Digest>,
        active: impl Fn() -> bool,
    ) -> Result<Option<Vec<u8>>, Error> {
        let mut query = TablePage::new(slot);
        query.cached = cached;
        self.transfer_art(game, eyes.into(), query, meta, active)
    }

    /// Ask for the authorized primary and optional HEVC descriptors without
    /// transferring image data. An older gateway rejects this query before
    /// serving a page, reported as `Ok(None)` for a standard read.
    ///
    /// # Errors
    /// Refuses revoked seats, unsolicited pages and invalid descriptors.
    pub fn advent_table_variants<'a>(
        &self,
        game: Uuid,
        eyes: impl Into<Eyes<'a>>,
        slot: (u8, Kind),
    ) -> Result<Option<(AssetMeta, Option<AssetMeta>)>, Error> {
        let eyes = eyes.into();
        eyes.eligible(game)?;
        if slot.0 >= 8 {
            return Err(Error::Rejected);
        }
        let mut query = TablePage::new(slot);
        query.variants = Some(true);
        let url = eyes.at(&self.origin, game, true);
        let reply = self.art_request(&url, eyes, &query)?;
        if reply.status().as_u16() == 422 {
            return Ok(None);
        }
        checked_variants(&crate::http::decode_response(reply)?).map(Some)
    }

    /// Fetch or reauthorize just the selected rendition, pinned by digest
    /// on every page. Never retry with the other rendition.
    ///
    /// # Errors
    /// Refuses revoked seats, unsolicited cache hits, changed metadata and invalid images.
    pub fn advent_table_variant_if_changed<'a>(
        &self,
        game: Uuid,
        eyes: impl Into<Eyes<'a>>,
        slot: (u8, Kind),
        meta: &AssetMeta,
        cached: Option<advent::Digest>,
        active: impl Fn() -> bool,
    ) -> Result<Option<Vec<u8>>, Error> {
        let mut query = TablePage::new(slot);
        query.cached = cached;
        query.digest = Some(meta.digest);
        self.transfer_art(game, eyes.into(), query, meta, active)
    }

    fn art_request(
        &self,
        url: &str,
        eyes: Eyes<'_>,
        query: &TablePage,
    ) -> Result<ureq::http::Response<ureq::Body>, Error> {
        let body = central_api::encode(query)?;
        self.agent
            .post(url)
            .header(advent::framing::CAPABILITY_HEADER, "1")
            .header("Authorization", format!("Bearer {}", eyes.bearer()))
            .header("Content-Type", "application/json")
            .send(body.as_slice())
            .map_err(|_| Error::Unavailable)
    }

    /// Ask for one page of what a seat wears, for a caller who puts the pages
    /// together ([`ArtPages`]).
    ///
    /// # Errors
    /// Refuses stale game and seat authorizations and a malformed answer.
    pub fn advent_table_page<'a>(
        &self,
        game: Uuid,
        eyes: impl Into<Eyes<'a>>,
        page: &TablePage,
    ) -> Result<advent::Response, Error> {
        let eyes = eyes.into();
        eyes.eligible(game)?;
        if page.seat >= 8 {
            return Err(Error::Rejected);
        }
        let reply = self.art_request(&eyes.at(&self.origin, game, true), eyes, page)?;
        crate::http::decode_response(reply)
    }

    fn transfer_art(
        &self,
        game: Uuid,
        eyes: Eyes<'_>,
        query: TablePage,
        meta: &AssetMeta,
        active: impl Fn() -> bool,
    ) -> Result<Option<Vec<u8>>, Error> {
        let mut pages = ArtPages::new(meta, query.cached)?;
        loop {
            if !active() {
                return Err(Error::Conflict);
            }
            let answer = self.advent_table_page(game, eyes, &query.at(pages.next()?))?;
            if !active() {
                return Err(Error::Conflict);
            }
            match pages.take(answer)? {
                Taken::Part => {}
                Taken::Unchanged => return Ok(None),
                Taken::Whole(bytes) => return Ok(Some(bytes)),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn primary_requests_remain_compatible_and_metadata_never_asks_for_a_page() {
        let mut query = TablePage::new((1, Kind::Playmat));
        assert_eq!(json!(query), json!({"seat":1,"kind":"playmat","offset":0}));
        query.variants = Some(true);
        assert_eq!(
            json!(query),
            json!({"seat":1,"kind":"playmat","offset":0,"variants":true})
        );
        query.variants = None;
        let digest = [2_u8; 32];
        query.digest = Some(digest);
        query.offset = advent::PAGE_BYTES;
        assert_eq!(
            json!(query),
            json!({"seat":1,"kind":"playmat","offset":advent::PAGE_BYTES,"digest":digest})
        );
    }

    #[test]
    fn one_design_must_have_equivalent_descriptors_with_distinct_digests() {
        let asset = AssetMeta {
            tier: advent::Finish::Standard,
            mat_framing: None,
            digest: [1; 32],
            size: 12,
            width: 256,
            height: 128,
            mime: advent::Mime::Webp,
        };
        let other = AssetMeta {
            digest: [2; 32],
            size: 17,
            ..asset
        };
        let check = |hevc| checked_variants(&advent::Response::Variants { asset, hevc });
        assert_eq!(check(None), Ok((asset, None)));
        assert_eq!(check(Some(other)), Ok((asset, Some(other))));
        for bad in [
            asset,
            AssetMeta {
                width: 128,
                ..other
            },
            AssetMeta { size: 0, ..other },
            AssetMeta {
                tier: advent::Finish::Finale,
                ..other
            },
        ] {
            assert!(check(Some(bad)).is_err());
        }
        assert!(checked_variants(&advent::Response::Cached { asset }).is_err());
    }
}
