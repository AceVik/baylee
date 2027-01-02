//! Private chat files. Only the encrypted message carries the capability.
mod stream;
mod transfer;
pub mod voice;
use super::{Attachment, Body};
pub use central_api::chat_media::{self as api, Kind};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
pub use stream::{Sealed, most, sealed_len};
pub use transfer::{Failure, Transfer};
use zeroize::{Zeroize, Zeroizing};

/// How pictures are opened on this account.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Policy {
    /// Only after a press or a standing choice for this contact.
    #[default]
    Ask,
    /// Load visible pictures.
    Automatic,
    /// Keep just the words.
    Never,
}

/// The account's picture preferences, stored with its other chat settings.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pictures {
    /// The rule for incoming pictures.
    pub policy: Policy,
    /// Contacts explicitly allowed while the rule is Ask.
    pub allowed: std::collections::BTreeSet<String>,
}

impl Pictures {
    /// Check this on each presentation, including a cache hit. A standing
    /// choice holds only while its contact is a friend.
    pub fn opens(&self, sender: &str, own: bool, friend: bool) -> bool {
        own || match self.policy {
            Policy::Ask => friend && self.allowed.contains(sender),
            Policy::Automatic => true,
            Policy::Never => false,
        }
    }
}

/// What the files on a device may take up at most, in megabytes. The player
/// chooses one of these.
pub const ROOMS: [u32; 6] = [250, 500, 1_000, 2_000, 5_000, 10_000];

/// The player's choice, or what a desktop or a `phone` starts with.
#[must_use]
pub fn room(chosen: Option<u32>, phone: bool) -> u32 {
    chosen
        .filter(|room| ROOMS.contains(room))
        .unwrap_or(if phone { 500 } else { 2_000 })
}

/// The choice after `now`.
#[must_use]
pub fn next_room(now: u32) -> u32 {
    let larger = ROOMS.into_iter().find(|room| *room > now);
    larger.unwrap_or(ROOMS[0])
}

/// How many days Baylee Central keeps a file.
#[must_use]
pub fn days_kept() -> u32 {
    api::Limits::default().days
}

/// The longest side of a still picture: a 4K frame, or a photograph of twelve
/// megapixels.
pub const MAX_SIDE: u32 = 4096;
/// The longest side of a moving one.
pub const MAX_MOVING_SIDE: u32 = 1280;
/// The longest pass through a moving picture.
pub const MAX_MS: u32 = 60_000;
/// The shortest one of its frames stands, on average.
pub const MIN_FRAME_MS: u32 = 30;
/// The longest video.
pub const MAX_VIDEO_MS: u32 = 60_000;
/// A video's sides at most, whichever of them is the longer one: 4K.
pub const MAX_VIDEO: (u32, u32) = (3840, 2160);
/// The shortest side a video may have.
pub const MIN_VIDEO_SIDE: u32 = 32;
/// Pictures of a video in a second. Two more may come from rounding.
pub const MAX_VIDEO_RATE: u32 = 31;

/// Dimensions and a tiny preview. Kind number 3 is reserved by Central.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Description {
    /// Central's wire kind.
    pub what: Kind,
    /// Pixel width.
    pub width: u32,
    /// Pixel height.
    pub height: u32,
    /// Duration in milliseconds, zero for a still picture.
    pub ms: u32,
    /// Pictures that follow each other, one for a still, none for a sound.
    pub frames: u32,
    /// Row-major RGB samples for a picture or a video, or the bars of a
    /// recording.
    pub preview: Vec<u8>,
}

impl Description {
    /// Check the kind before using its dimensions in layout or allocation.
    pub fn valid(&self) -> bool {
        match self.what {
            Kind::Picture => {
                let still = self.frames == 1;
                let side = if still { MAX_SIDE } else { MAX_MOVING_SIDE };
                let times = self.frames.saturating_mul(MIN_FRAME_MS)..=MAX_MS;
                (1..=side).contains(&self.width)
                    && (1..=side).contains(&self.height)
                    && if still {
                        self.ms == 0
                    } else {
                        self.frames > 1 && times.contains(&self.ms)
                    }
                    && self.preview.len() == 36
            }
            Kind::Voice => {
                self.frames == 0
                    && self.width == 0
                    && self.height == 0
                    && (1..=voice::MAX_MS).contains(&self.ms)
                    && self.preview.len() == voice::BARS
            }
            Kind::Video => {
                let long = self.width.max(self.height);
                let short = self.width.min(self.height);
                long <= MAX_VIDEO.0
                    && (MIN_VIDEO_SIDE..=MAX_VIDEO.1).contains(&short)
                    && (1..=MAX_VIDEO_MS).contains(&self.ms)
                    && (1..=(self.ms * MAX_VIDEO_RATE).div_ceil(1000) + 2).contains(&self.frames)
                    && self.preview.len() == 36
            }
        }
    }
}

/// A reference to a file, kept only with the sealed line.
#[derive(Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Media {
    /// Central's storage identifier.
    pub id: [u8; 16],
    key: [u8; 32],
    secret: [u8; 32],
    /// Exact unpadded length.
    pub len: u32,
    /// Digest before padding.
    pub sha256: [u8; 32],
    /// What an opened copy must contain.
    pub description: Description,
    /// Local history only. Replaced on receipt from the authenticated inbox.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) seq: Option<u64>,
}

/// A file as a message names it: everything the message says about the sealed
/// bytes, and not Central's id alone. Whoever knows an id can send another
/// message with it, and what comes of that one must not touch the true file.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct FileId(pub(in crate::social) [u8; 32]);

impl std::fmt::Debug for FileId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("FileId(..)")
    }
}

impl Drop for Media {
    fn drop(&mut self) {
        self.key.zeroize();
        self.secret.zeroize();
    }
}

impl std::fmt::Debug for Media {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Media")
            .field("what", &self.description.what)
            .finish_non_exhaustive()
    }
}

impl Media {
    pub(super) fn valid(&self) -> bool {
        self.id[6] >> 4 == 7
            && self.id[8] >> 6 == 2
            && self.description.valid()
            && sealed_len(self.description.what, self.len).is_some()
    }

    /// The capability for the fixed download route.
    pub fn download(&self) -> api::Download {
        api::Download {
            id: self.id,
            secret: central_api::Token::from_secret_bytes(Zeroizing::new(self.secret)),
        }
    }

    /// Build a separate report, never a copy of the message or its keys.
    /// `copy` is what the reporter agreed to show an administrator.
    pub fn report(&self, note: String, copy: Option<&[u8]>) -> Option<api::Request> {
        if note.trim().is_empty() || note.chars().count() > 4000 {
            return None;
        }
        Some(api::Request::Report {
            seq: self.seq?,
            id: self.id,
            secret: self.download().secret,
            note,
            evidence: match copy {
                Some(copy) => Some(api::Evidence {
                    bytes: u32::try_from(copy.len()).ok()?,
                    sha256: Sha256::digest(copy).into(),
                }),
                None => None,
            },
        })
    }

    /// The final gate before any decoder, including on a cache hit.
    pub fn matches(&self, bytes: &[u8]) -> bool {
        self.valid()
            && usize::try_from(self.len) == Ok(bytes.len())
            && <[u8; 32]>::from(Sha256::digest(bytes)) == self.sha256
    }

    /// The bracketed word stays readable on clients that ignore the extension.
    pub fn body(self, word: &str, caption: &str) -> Option<Body> {
        let mut text = format!("[{word}]");
        if !caption.trim().is_empty() {
            text.push(' ');
            text.push_str(caption.trim());
        }
        if super::text::needs_cleaning(&text) || self.seq.is_some() {
            return None;
        }
        let body = Body {
            text,
            attachment: Some(Attachment::Media(Box::new(self))),
            ..Body::default()
        };
        body.fits_chat().then_some(body)
    }
}
