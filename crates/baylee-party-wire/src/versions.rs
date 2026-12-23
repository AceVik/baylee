//! Which build speaks.

use crate::Broken;
use crate::bytes::{Reader, put_text};
use serde::{Deserialize, Serialize};

/// The longest release name, in bytes.
const RELEASE_BYTES: usize = 32;

/// What two programs have to agree on before they play together.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Versions {
    /// The release, as `/info` spells it. From another computer it is what somebody
    /// there wrote: text to show, never an address to open.
    pub release: String,
    /// `baylee_protocol::PROTOCOL_VERSION`.
    pub protocol: u32,
    /// `baylee_view::VIEW_VERSION`.
    pub view: u32,
    /// `baylee_core::preset::RULES_REVISION`.
    pub rules: u16,
}

/// Whether this is a release's name: a number, and what follows one.
fn is_release(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_digit())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'+'))
}

impl Versions {
    /// What a program of `release` with this view says about itself.
    #[must_use]
    pub fn new(release: &str, view: u32) -> Self {
        Self {
            release: release.to_owned(),
            protocol: baylee_protocol::PROTOCOL_VERSION,
            view,
            rules: baylee_core::preset::RULES_REVISION,
        }
    }

    /// The most bytes [`Self::put`] writes.
    pub(crate) const BYTES: usize = 1 + RELEASE_BYTES + 4 + 4 + 2;

    /// Whether the two can play together. A party asks for the same release
    /// on both sides; the numbers beside it tell two builds of one release
    /// apart while it is being made.
    #[must_use]
    pub fn same(&self, other: &Self) -> bool {
        self == other
    }

    pub(crate) fn put(&self, out: &mut Vec<u8>) {
        put_text(out, &self.release, RELEASE_BYTES);
        out.extend_from_slice(&self.protocol.to_be_bytes());
        out.extend_from_slice(&self.view.to_be_bytes());
        out.extend_from_slice(&self.rules.to_be_bytes());
    }

    pub(crate) fn read(from: &mut Reader<'_>) -> Result<Self, Broken> {
        let release = from.text(RELEASE_BYTES)?;
        if release.is_empty() || !is_release(release) {
            return Err(Broken);
        }
        Ok(Self {
            release: release.to_owned(),
            protocol: from.word()?,
            view: from.word()?,
            rules: from.short()?,
        })
    }
}
