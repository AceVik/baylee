//! The first bytes on the TLS line `baylee-party/1`, before anything else.
//!
//! A guest who was admitted shows the pass and says what the connection is
//! for, in [`LENGTH`] bytes. The host answers with one byte ([`Reply`]), and only
//! after [`Reply::Come`] does a WebSocket begin. So nobody without a pass ever
//! reaches a reader of HTTP, of WebSocket frames, of JSON or of protobuf.

use crate::Broken;
use crate::bytes::Reader;
use crate::door::Pass;
use uuid::Uuid;

/// The length of an [`Opening`].
pub const LENGTH: usize = 1 + 32 + 16;

/// What a connection is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// The party itself ([`crate::room`]), JSON in text frames. A second one
    /// for the same person replaces the first.
    Room,
    /// The person's own chair at a table being played: the frames a gateway's
    /// seat socket carries, unchanged. A second one replaces the first.
    Seat(Uuid),
}

/// Shows the pass and names the place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opening {
    /// What [`crate::door::FromHost::Admitted`] gave.
    pub pass: Pass,
    /// Where to.
    pub place: Place,
}

/// The host's answer, one byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    /// The WebSocket begins.
    Come,
    /// No such pass: the person was removed, or the host started over. The
    /// guest forgets the pass and asks for the code again.
    Unknown,
    /// The pass holds, and the person has no chair at such a table, or it is
    /// not being played.
    NoSeat,
}

impl Opening {
    /// The bytes to send.
    #[must_use]
    pub fn write(&self) -> [u8; LENGTH] {
        let mut out = [0; LENGTH];
        let (kind, table) = match self.place {
            Place::Room => (1, Uuid::nil()),
            Place::Seat(table) => (2, table),
        };
        out[0] = kind;
        out[1..33].copy_from_slice(&self.pass.0);
        out[33..].copy_from_slice(table.as_bytes());
        out
    }

    /// Reads them.
    ///
    /// # Errors
    /// [`Broken`] for another kind, or a room with a table.
    pub fn read(bytes: &[u8; LENGTH]) -> Result<Self, Broken> {
        let mut from = Reader(bytes);
        let kind = from.byte()?;
        let pass = Pass(from.array()?);
        let table = from.id()?;
        let place = match kind {
            1 if table.is_nil() => Place::Room,
            2 => Place::Seat(table),
            _ => return Err(Broken),
        };
        Ok(Self { pass, place })
    }
}

impl Reply {
    /// The byte to send.
    #[must_use]
    pub fn write(self) -> u8 {
        match self {
            Self::Come => 1,
            Self::Unknown => 2,
            Self::NoSeat => 3,
        }
    }

    /// Reads it.
    ///
    /// # Errors
    /// [`Broken`] for any other byte.
    pub fn read(byte: u8) -> Result<Self, Broken> {
        Ok(match byte {
            1 => Self::Come,
            2 => Self::Unknown,
            3 => Self::NoSeat,
            _ => return Err(Broken),
        })
    }
}
