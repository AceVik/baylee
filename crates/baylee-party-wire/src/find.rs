//! Looking for a party on one's own networks: one question, one answer (UDP).
//!
//! The question carries a random number and nothing about who asks. It is as
//! long as the answer, so it is no use for flooding somebody with a forged
//! sender address. Anybody can forge an answer: it is a hint for a list, and
//! the code is what proves the host.

use crate::bytes::{Reader, put_text};
use crate::{Broken, Versions, text};
use uuid::Uuid;

/// The length of a question and of an answer.
pub const PACKET: usize = 320;

const ASKS: [u8; 8] = *b"baylee?\x01";
const TELLS: [u8; 8] = *b"baylee!\x01";

/// Whether there is a party, from anybody.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Question {
    /// Random; an answer without it answers somebody else.
    pub nonce: [u8; 16],
}

/// What a listed party says about itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Listed {
    /// It takes guests.
    Open,
    /// The host lets nobody else in.
    Locked,
    /// Every place is taken.
    Full,
}

/// One party's answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    /// The question's.
    pub nonce: [u8; 16],
    /// Which build the host runs.
    pub versions: Versions,
    /// The party's id: the same party on two networks is one row, and a guest
    /// who lost the host's address finds the party again by it.
    pub party: Uuid,
    /// The TCP port, at the address the answer came from.
    pub port: u16,
    /// Whether it takes guests.
    pub listed: Listed,
    /// Chairs nobody sits in, at tables that have not begun.
    pub free: u8,
    /// What the party is called.
    pub name: String,
    /// What the host is called.
    pub host: String,
}

impl Question {
    /// The packet to send.
    #[must_use]
    pub fn write(self) -> [u8; PACKET] {
        let mut out = [0; PACKET];
        out[..8].copy_from_slice(&ASKS);
        out[8..24].copy_from_slice(&self.nonce);
        out
    }

    /// Reads a packet.
    ///
    /// # Errors
    /// [`Broken`] for another length, another start or anything in the padding.
    pub fn read(packet: &[u8]) -> Result<Self, Broken> {
        let mut from = packet_of(packet, ASKS)?;
        let nonce = from.array()?;
        from.padding()?;
        Ok(Self { nonce })
    }
}

impl Answer {
    /// The packet to send.
    #[must_use]
    pub fn write(&self) -> [u8; PACKET] {
        let mut body = Vec::with_capacity(PACKET);
        body.extend_from_slice(&TELLS);
        body.extend_from_slice(&self.nonce);
        self.versions.put(&mut body);
        body.extend_from_slice(self.party.as_bytes());
        body.extend_from_slice(&self.port.to_be_bytes());
        body.push(match self.listed {
            Listed::Open => 0,
            Listed::Locked => 1,
            Listed::Full => 2,
        });
        body.push(self.free);
        put_text(&mut body, &self.name, text::PARTY_BYTES);
        put_text(&mut body, &self.host, text::PERSON);
        let mut out = [0; PACKET];
        out[..body.len()].copy_from_slice(&body);
        out
    }

    /// Reads a packet. The caller compares the nonce.
    ///
    /// # Errors
    /// [`Broken`] for anything else.
    pub fn read(packet: &[u8]) -> Result<Self, Broken> {
        let mut from = packet_of(packet, TELLS)?;
        let answer = Self {
            nonce: from.array()?,
            versions: Versions::read(&mut from)?,
            party: from.id()?,
            port: from.short()?,
            listed: match from.byte()? {
                0 => Listed::Open,
                1 => Listed::Locked,
                2 => Listed::Full,
                _ => return Err(Broken),
            },
            free: from.byte()?,
            name: text::line(from.text(text::PARTY_BYTES)?, text::PARTY),
            host: text::person(from.text(text::PERSON)?),
        };
        from.padding()?;
        Ok(answer)
    }
}

fn packet_of(packet: &[u8], start: [u8; 8]) -> Result<Reader<'_>, Broken> {
    if packet.len() != PACKET {
        return Err(Broken);
    }
    let mut from = Reader(packet);
    if from.array()? != start {
        return Err(Broken);
    }
    Ok(from)
}

/// The longest answer fits its packet.
const _: () = assert!(
    8 + 16 + Versions::BYTES + 16 + 2 + 1 + 1 + (1 + text::PARTY_BYTES) + (1 + text::PERSON)
        <= PACKET
);
