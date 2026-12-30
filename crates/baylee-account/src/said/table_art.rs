//! An event picture on its way, page by page: what is asked for, and what of an answer
//! counts. A thread that waits and a page that may not use the same rules.
use super::check_advent_image;
use crate::{
    Error,
    advent::{self, AssetMeta, Kind},
};
use serde::{Deserialize, Serialize};

/// What a gateway is asked about one slot of an ordinary table.
// The fields of a selection stay out of ordinary reads: a gateway from before variants
// refuses unknown fields with HTTP 422 before it serves a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TablePage {
    pub(crate) seat: u8,
    pub(crate) kind: Kind,
    pub(crate) offset: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) cached: Option<advent::Digest>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) variants: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) digest: Option<advent::Digest>,
}

impl TablePage {
    /// The first page of what a seat wears.
    #[must_use]
    pub const fn new((seat, kind): (u8, Kind)) -> Self {
        Self {
            seat,
            kind,
            offset: 0,
            cached: None,
            variants: None,
            digest: None,
        }
    }

    /// The same slot, where [`ArtPages`] goes on.
    #[must_use]
    pub const fn at(self, next: NextPage) -> Self {
        Self {
            offset: next.offset,
            cached: next.cached,
            ..self
        }
    }
}

/// Which page comes next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NextPage {
    /// Where it begins.
    pub offset: u32,
    /// The digest of the copy at hand, on the first page alone.
    pub cached: Option<advent::Digest>,
}

/// What an answer brought.
#[derive(Debug, PartialEq, Eq)]
pub enum Taken {
    /// A part. Ask for the next.
    Part,
    /// The copy at hand is the picture, and may be shown.
    Unchanged,
    /// All of it, checked.
    Whole(Vec<u8>),
}

/// The pages of one approved picture. It asks nobody: whoever has it asks for
/// [`Self::next`] and hands the answer to [`Self::take`].
pub struct ArtPages {
    meta: AssetMeta,
    cached: Option<advent::Digest>,
    bytes: Vec<u8>,
}

impl ArtPages {
    /// None of it yet, or `cached`, the digest of a whole copy at hand.
    ///
    /// # Errors
    /// Refuses malformed metadata and the copy of another picture.
    pub fn new(meta: &AssetMeta, cached: Option<advent::Digest>) -> Result<Self, Error> {
        meta.validate()?;
        if cached.is_some_and(|digest| digest != meta.digest) {
            return Err(Error::Rejected);
        }
        Ok(Self {
            meta: *meta,
            cached,
            bytes: Vec::new(),
        })
    }

    /// What to ask for now.
    ///
    /// # Errors
    /// Refuses a picture that is not approved, or no longer.
    pub fn next(&self) -> Result<NextPage, Error> {
        if !baylee_media::approved(&self.meta.digest) {
            return Err(Error::Rejected);
        }
        let offset = u32::try_from(self.bytes.len()).map_err(|_| Error::Rejected)?;
        Ok(NextPage {
            offset,
            cached: self.cached.filter(|_| offset == 0),
        })
    }

    /// Takes the answer to [`Self::next`].
    ///
    /// # Errors
    /// Refuses changed metadata, a cache hit nobody offered, wrong ranges and an
    /// invalid image.
    pub fn take(&mut self, answer: advent::Response) -> Result<Taken, Error> {
        let NextPage { offset, cached } = self.next()?;
        let page = match answer {
            advent::Response::Cached { asset } if cached.is_some() => {
                return if asset == self.meta {
                    Ok(Taken::Unchanged)
                } else {
                    Err(Error::Conflict)
                };
            }
            advent::Response::Asset { page } => page,
            _ => return Err(Error::Rejected),
        };
        if page.asset != self.meta {
            return Err(Error::Conflict);
        }
        let expected = (self.meta.size - offset).min(advent::PAGE_BYTES) as usize;
        if page.offset != offset || page.bytes.len() != expected {
            return Err(Error::Rejected);
        }
        if offset == 0 {
            self.bytes
                .try_reserve_exact(self.meta.size as usize)
                .map_err(|_| Error::Busy)?;
        }
        self.bytes.extend_from_slice(&page.bytes);
        if self.bytes.len() < self.meta.size as usize {
            return Ok(Taken::Part);
        }
        check_advent_image(&self.meta, &self.bytes)?;
        Ok(Taken::Whole(std::mem::take(&mut self.bytes)))
    }
}
