//! What the host's client and the party program say over the private pipe
//! between them. This is where the host's rights are: nothing here has a form
//! on the network, so no guest can ask for it, whatever they send.
//!
//! The client starts the program with no argument that says anything, writes
//! one [`Begin`], and reads one [`News::Begun`] or [`News::Failed`]. After that
//! it sends [`Order`]s with numbers and reads [`FromParty`]. When the pipe closes,
//! the party ends: the program never outlives its client.
//!
//! The host plays like everybody else: their client connects to its own party
//! over loopback with the pass from [`News::Begun`], and sits down, picks a
//! deck and gets ready with [`crate::room::Ask`].

use crate::door::Pass;
use crate::room::{Refusal, SentDeck};
use crate::{Broken, Versions};
use baylee_core::preset::RoomSetup;
use baylee_protocol::seating::{SeatCommand, TeamNameCommand};
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, Ipv4Addr};
use uuid::Uuid;

/// The longest message in either direction, with its kind: the pipe is private,
/// so this only stops a broken program.
pub const MESSAGE_BYTES: usize = 8 * 1024 * 1024;

/// Whether a party may be heard on a network on this system. The program refuses one
/// where not ([`Failure::System`]), and the client offers none. **Windows waits for its
/// trial**: `docs/lan-party.md` §"To try on Windows". When that has passed,
/// this becomes `true` and nothing else changes.
pub const HEARD_ON_NETWORKS: bool = !cfg!(windows);

/// How far the party is heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reach {
    /// This computer only.
    Computer,
    /// One network this computer is on as well: the likely one, until the host
    /// picks another ([`Order::Network`]). Never a tunnel by itself.
    Network,
}

/// The client's first message.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Begin {
    /// The client's build. The program ends itself if it is another.
    pub versions: Versions,
    /// What the party is called.
    pub name: String,
    /// What the host is called.
    pub host: String,
    /// How far it is heard.
    pub reach: Reach,
    /// The TCP port; zero for any free one, which only a test asks for.
    pub port: u16,
}

/// One order with its number.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ordered {
    /// The client's own count, given back in the answer.
    pub id: u32,
    /// What.
    pub order: Order,
}

/// What only the host may do.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Order {
    /// Let nobody else in. The code disappears.
    Lock,
    /// Take guests again, with a new code.
    Unlock,
    /// Another code. Whoever is in stays in.
    NewCode,
    /// Send somebody away: their pass is void, their chair is empty or, in a
    /// running game, the house's. A new code follows, because they know the old.
    Remove {
        /// Who, by their number.
        person: u32,
    },
    /// Say that a newcomer is somebody who was here before and lost their pass:
    /// a client that was started again. They get that person's name and chairs.
    /// Only the host can know this, so nobody can claim it for themselves.
    Same {
        /// The newcomer, who sits nowhere yet.
        person: u32,
        /// Who they were. Not connected; their old pass is void from now on.
        was: u32,
    },
    /// Hold the party on this network instead. Whoever came over the other one is
    /// hung up on.
    Network {
        /// This computer's address there, one of [`Door::networks`].
        address: Ipv4Addr,
    },
    /// End the party for everybody.
    End,
    /// Set up another table.
    OpenTable {
        /// How many chairs, two to eight. All are empty.
        chairs: u8,
    },
    /// Take a table away that is not being played.
    CloseTable {
        /// Which.
        table: Uuid,
    },
    /// Change the chairs' number and the shared rules.
    Configure {
        /// Which table.
        table: Uuid,
        /// How many chairs. One somebody sits in is not taken away.
        chairs: u8,
        /// The rules and starting positions.
        setup: Box<RoomSetup>,
    },
    /// Give a chair to the house, or change its level.
    House {
        /// Which table.
        table: Uuid,
        /// Which chair: an empty one or the house's.
        chair: u8,
        /// The level (`AIProfile::NAMED`).
        level: String,
        /// Its deck; absent keeps the one it has.
        deck: Option<Box<SentDeck>>,
    },
    /// Make the house's chair a person's again, or ask somebody to stand up.
    Free {
        /// Which table.
        table: Uuid,
        /// Which chair.
        chair: u8,
    },
    /// Put a chair on a team.
    Team {
        /// Which table.
        table: Uuid,
        /// Which chair.
        chair: u8,
        /// The team from one; `None` for a chair on its own.
        team: Option<u8>,
    },
    /// Call a team something.
    NameTeam {
        /// Which table.
        table: Uuid,
        /// The name, against the names last seen.
        command: TeamNameCommand,
    },
    /// Change places with the host's say.
    Places {
        /// Which table.
        table: Uuid,
        /// The choice, against the arrangement last seen.
        command: SeatCommand,
    },
    /// Begin the game.
    Start {
        /// Which table.
        table: Uuid,
    },
    /// Let the house play on for somebody who is not here.
    LetHousePlay {
        /// Which table.
        table: Uuid,
        /// Which chair.
        chair: u8,
    },
    /// Open a table again whose game is over, with everybody in their chair.
    Again {
        /// Which table.
        table: Uuid,
    },
}

/// The six digits as they are read out, "482 913". Wiped when dropped.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, zeroize::ZeroizeOnDrop)]
#[serde(transparent)]
pub struct ShownCode(pub String);

impl std::fmt::Debug for ShownCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ShownCode(…)")
    }
}

/// What the program tells the host's client.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum News {
    /// The party is open. The first message, unless it is [`News::Failed`].
    Begun {
        /// Its id.
        party: Uuid,
        /// The TCP port it listens on.
        port: u16,
        /// The digest of its key: whom the host's client expects on loopback.
        key: [u8; 32],
        /// The host's own number.
        person: u32,
        /// The host's own pass.
        pass: Pass,
    },
    /// The door, at the beginning and whenever it changes.
    Door(Door),
    /// Somebody came into the room from this address. For the host alone: before
    /// [`Order::Same`] it says whether the newcomer is where they were.
    Came {
        /// Who.
        person: u32,
        /// Where they are.
        address: IpAddr,
    },
    /// The order with this number is done.
    Done {
        /// The order's number.
        id: u32,
    },
    /// The order with this number changed nothing.
    Refused {
        /// The order's number.
        id: u32,
        /// Why.
        why: Refusal,
    },
    /// The program cannot go on and ends.
    Failed(Failure),
}

/// How newcomers get in just now.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Door {
    /// The code to read out; `None` while the party is locked, and for the
    /// moment a new one takes to make.
    pub code: Option<ShownCode>,
    /// Whether it is locked.
    pub locked: bool,
    /// Whether it locked itself because somebody was guessing the code.
    pub guessed: bool,
    /// Whether more people knock than it opens for: somebody may be keeping others
    /// out. Whoever was in before still comes in.
    pub crowded: bool,
    /// Whether others can reach it, and what the host has to do if not.
    pub heard: Heard,
    /// The networks this computer is on, the likely one first; empty while the
    /// party is for this computer only.
    pub networks: Vec<NetworkView>,
}

/// Where a party is heard beside its own computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Heard {
    /// Nowhere: this computer is on no network others could use, or the party is
    /// for this computer only.
    Nowhere,
    /// Nowhere until the host picks one ([`Order::Network`]): several could be the
    /// one, or each looks like a tunnel.
    Choose,
    /// Nowhere for now: its network is gone, or about to be opened.
    Waiting,
    /// On the network that is `open`.
    Network,
}

/// One network the party can be held on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NetworkView {
    /// What the system calls it: "Wi-Fi", "eth0".
    pub name: String,
    /// This computer's address there, which guests type.
    pub address: Ipv4Addr,
    /// Whether it looks like a tunnel to somewhere else, a company's for example.
    /// The people at its other end could reach the party.
    pub tunnel: bool,
    /// Whether the party is heard there. At most one.
    pub open: bool,
}

/// Why there is no party.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Failure {
    /// The client is another build than the program.
    Versions,
    /// The party's or the host's name is none.
    Name,
    /// Another program has the port.
    Port,
    /// This computer is on no network a party can use.
    NoNetwork,
    /// A party is not heard on a network on this system yet.
    System,
    /// Anything else.
    Internal,
}

/// One message from the program to its client, taken apart: a byte of kind, then
/// JSON (1), or a table's id and bytes (3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FromParty {
    /// Something to know.
    News(News),
    /// The next piece of a game's record, as the engine made it. The client
    /// writes it down: the program touches no disk.
    Record {
        /// Which table's.
        table: Uuid,
        /// The piece: whole lines, packed by themselves (one gzip member).
        piece: Vec<u8>,
    },
}

impl FromParty {
    /// The bytes for the pipe, without the length in front.
    ///
    /// # Errors
    /// [`Broken`] for one past [`MESSAGE_BYTES`].
    pub fn write(&self) -> Result<Vec<u8>, Broken> {
        let mut out = Vec::new();
        match self {
            Self::News(news) => {
                out.push(1);
                serde_json::to_writer(&mut out, news).map_err(|_| Broken)?;
            }
            Self::Record { table, piece } => {
                out.push(3);
                out.extend_from_slice(table.as_bytes());
                out.extend_from_slice(piece);
            }
        }
        if out.len() > MESSAGE_BYTES {
            return Err(Broken);
        }
        Ok(out)
    }

    /// Reads one.
    ///
    /// # Errors
    /// [`Broken`] for anything else.
    pub fn read(message: &[u8]) -> Result<Self, Broken> {
        match message.split_first() {
            Some((1, news)) => read(news).map(Self::News),
            Some((3, rest)) => {
                let (table, piece) = rest.split_first_chunk::<16>().ok_or(Broken)?;
                Ok(Self::Record {
                    table: Uuid::from_bytes(*table),
                    piece: piece.to_vec(),
                })
            }
            _ => Err(Broken),
        }
    }
}

/// Reads one JSON message to the program: [`Begin`], then [`Ordered`].
///
/// # Errors
/// [`Broken`] for anything else than one whole message.
pub fn read<T: serde::de::DeserializeOwned>(message: &[u8]) -> Result<T, Broken> {
    if message.len() > MESSAGE_BYTES {
        return Err(Broken);
    }
    serde_json::from_slice(message).map_err(|_| Broken)
}

/// One JSON message to the program.
///
/// # Errors
/// [`Broken`] for one past [`MESSAGE_BYTES`].
pub fn write<T: Serialize>(message: &T) -> Result<Vec<u8>, Broken> {
    let bytes = serde_json::to_vec(message).map_err(|_| Broken)?;
    if bytes.len() > MESSAGE_BYTES {
        return Err(Broken);
    }
    Ok(bytes)
}
