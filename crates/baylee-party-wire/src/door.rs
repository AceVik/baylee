//! The code exchange, on the TLS line `baylee-door/1`.
//!
//! ```text
//! host   Hello      who it says it is, which build, whether it takes anybody
//! guest  Knock      or hangs up: another build, locked, full, still waiting
//! host   Answer
//! guest  Proof      or hangs up: the code is wrong, or this is not the host
//! host   Admitted   or Turned
//! ```
//!
//! A guest learns from the host's `Answer` that the code is wrong and never
//! sends a proof, so the host counts every `Answer` it gives as a try and takes
//! it back when the right proof follows.
//!
//! Each message is a tag, a length of two bytes and a body of at most
//! [`DOOR_BYTES`](crate::limits::DOOR_BYTES). Nothing else is ever read on this
//! line, by either side.

use crate::bytes::{Reader, put_text};
use crate::limits::DOOR_BYTES;
use crate::{Broken, Versions, text};
use uuid::Uuid;

/// The bytes in front of every message: its tag and its length.
pub const HEAD: usize = 3;

/// The length of the message behind `head`, checked before it is read.
///
/// # Errors
/// [`Broken`] for an empty message or one past the limit.
pub fn length(head: [u8; HEAD]) -> Result<usize, Broken> {
    let length = usize::from(u16::from_be_bytes([head[1], head[2]]));
    if (1..=DOOR_BYTES).contains(&length) {
        Ok(length)
    } else {
        Err(Broken)
    }
}

/// Whether the host takes anybody just now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// Type the code.
    Open,
    /// The host lets nobody else in.
    Locked,
    /// Every place at the party is taken.
    Full,
    /// This address, or everybody, tried too often. In seconds.
    Wait(u16),
}

/// The host's first word. Nothing in it is proven: a guest shows it, sends
/// nothing personal for it, and believes it once the code is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hello {
    /// Which build the host runs.
    pub versions: Versions,
    /// The party's id, part of what the code proves.
    pub party: Uuid,
    /// How often the code was renewed, part of what the code proves.
    pub round: u64,
    /// Whether it takes anybody.
    pub standing: Standing,
    /// What the party is called.
    pub name: String,
    /// What the host is called.
    pub host: String,
}

/// Why somebody with a finished exchange stays outside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turned {
    /// The proof is not the code's.
    Code,
    /// The party filled or locked meanwhile.
    Closed,
    /// The name is none a person at a party can have.
    Name,
}

/// What lets a person back in without the code: 32 random bytes, made for one
/// person at one party and void with it. Never written to a disk or a log, and wiped when
/// dropped.
#[derive(Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, zeroize::ZeroizeOnDrop)]
#[serde(transparent)]
pub struct Pass(pub [u8; 32]);

impl std::fmt::Debug for Pass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Pass(…)")
    }
}

/// What the host says at the door.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FromHost {
    /// Always the first message.
    Hello(Hello),
    /// The host's half of the exchange.
    Answer(Vec<u8>),
    /// Come in.
    Admitted {
        /// Who the guest is at this party.
        person: u32,
        /// For every connection from now on ([`crate::opening`]).
        pass: Pass,
    },
    /// Stay outside.
    Turned(Turned),
}

/// What a guest says at the door.
#[derive(Clone, PartialEq, Eq)]
pub enum FromGuest {
    /// The guest's half of the exchange.
    Knock(Vec<u8>),
    /// The guest knows the code, and what to call them. The host reads the
    /// name after the proof holds, not before.
    Proof {
        /// The exchange's last message.
        proof: Vec<u8>,
        /// The typed name, by `baylee_protocol::names::username`.
        name: String,
    },
}

impl std::fmt::Debug for FromGuest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Knock(_) => "Knock(…)",
            Self::Proof { .. } => "Proof(…)",
        })
    }
}

/// Puts the head in front of a body.
fn framed(tag: u8, body: &[u8]) -> Vec<u8> {
    debug_assert!((1..=DOOR_BYTES).contains(&body.len()));
    let mut out = Vec::with_capacity(HEAD + body.len());
    out.push(tag);
    out.extend_from_slice(&u16::try_from(body.len()).unwrap_or(0).to_be_bytes());
    out.extend_from_slice(body);
    out
}

impl FromHost {
    /// The message with its head.
    #[must_use]
    pub fn write(&self) -> Vec<u8> {
        match self {
            Self::Hello(hello) => {
                let mut body = Vec::with_capacity(DOOR_BYTES);
                hello.versions.put(&mut body);
                body.extend_from_slice(hello.party.as_bytes());
                body.extend_from_slice(&hello.round.to_be_bytes());
                let (standing, wait) = match hello.standing {
                    Standing::Open => (0, 0),
                    Standing::Locked => (1, 0),
                    Standing::Full => (2, 0),
                    Standing::Wait(seconds) => (3, seconds),
                };
                body.push(standing);
                body.extend_from_slice(&u16::to_be_bytes(wait));
                put_text(&mut body, &hello.name, text::PARTY_BYTES);
                put_text(&mut body, &hello.host, text::PERSON);
                framed(1, &body)
            }
            Self::Answer(answer) => framed(2, answer),
            Self::Admitted { person, pass } => {
                let mut body = person.to_be_bytes().to_vec();
                body.extend_from_slice(&pass.0);
                framed(3, &body)
            }
            Self::Turned(why) => framed(
                4,
                &[match why {
                    Turned::Code => 0,
                    Turned::Closed => 1,
                    Turned::Name => 2,
                }],
            ),
        }
    }

    /// Reads the body behind a head whose [`length`] was taken.
    ///
    /// # Errors
    /// [`Broken`] for anything else.
    pub fn read(tag: u8, body: &[u8]) -> Result<Self, Broken> {
        if body.is_empty() || body.len() > DOOR_BYTES {
            return Err(Broken);
        }
        let mut from = Reader(body);
        let message = match tag {
            1 => {
                let versions = Versions::read(&mut from)?;
                let party = from.id()?;
                let round = from.long()?;
                let standing = match (from.byte()?, from.short()?) {
                    (0, 0) => Standing::Open,
                    (1, 0) => Standing::Locked,
                    (2, 0) => Standing::Full,
                    (3, seconds) => Standing::Wait(seconds),
                    _ => return Err(Broken),
                };
                Self::Hello(Hello {
                    versions,
                    party,
                    round,
                    standing,
                    name: text::line(from.text(text::PARTY_BYTES)?, text::PARTY),
                    host: text::person(from.text(text::PERSON)?),
                })
            }
            2 => return Ok(Self::Answer(body.to_vec())),
            3 => Self::Admitted {
                person: from.word()?,
                pass: Pass(from.array()?),
            },
            4 => Self::Turned(match from.byte()? {
                0 => Turned::Code,
                1 => Turned::Closed,
                2 => Turned::Name,
                _ => return Err(Broken),
            }),
            _ => return Err(Broken),
        };
        from.end()?;
        Ok(message)
    }
}

impl FromGuest {
    /// The message with its head.
    #[must_use]
    pub fn write(&self) -> Vec<u8> {
        match self {
            Self::Knock(knock) => framed(1, knock),
            Self::Proof { proof, name } => {
                let mut body = Vec::with_capacity(1 + text::PERSON + proof.len());
                put_text(&mut body, name, text::PERSON);
                body.extend_from_slice(proof);
                framed(2, &body)
            }
        }
    }

    /// Reads the body behind a head whose [`length`] was taken.
    ///
    /// The name comes back as it was sent: whoever admits the guest checks it,
    /// after the proof.
    ///
    /// # Errors
    /// [`Broken`] for anything else.
    pub fn read(tag: u8, body: &[u8]) -> Result<Self, Broken> {
        if body.is_empty() || body.len() > DOOR_BYTES {
            return Err(Broken);
        }
        match tag {
            1 => Ok(Self::Knock(body.to_vec())),
            2 => {
                let mut from = Reader(body);
                let name = from.text(text::PERSON)?.to_owned();
                if from.0.is_empty() {
                    return Err(Broken);
                }
                Ok(Self::Proof {
                    proof: from.0.to_vec(),
                    name,
                })
            }
            _ => Err(Broken),
        }
    }
}
