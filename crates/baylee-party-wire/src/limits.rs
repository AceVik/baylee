//! How much a party takes from one person, and from all of them.

use std::time::Duration;

/// Where a party listens. Always the same, so that a firewall rule and an address
/// somebody typed stay right; nobody else is known to use it.
pub const PORT: u16 = 28799;

/// The most people at a party, the host included.
pub const PEOPLE: usize = 16;

/// The most chairs at one table.
pub const CHAIRS: usize = 8;

/// The most tables at once: the host opens each.
pub const TABLES: usize = 8;

/// Connections that have proven nothing yet, from one address.
pub const STRANGERS_PER_ADDRESS: usize = 4;

/// The same from an address somebody at the party speaks from: they come back to
/// the room and to every table at once.
pub const KNOWN_PER_ADDRESS: usize = 12;

/// Connections that have proven nothing yet, in all, without those of people at
/// the party.
pub const STRANGERS: usize = 16;

/// New connections a second from one address, and how many of them at once.
/// Looking, proving the code and coming in are three.
pub const ARRIVALS_PER_ADDRESS: (u32, u32) = (1, 10);

/// The same from an address somebody at the party speaks from.
pub const ARRIVALS_KNOWN: (u32, u32) = (4, 40);

/// The same from all strangers together.
pub const ARRIVALS: (u32, u32) = (8, 40);

/// How long somebody who proved the code has to come into the room. Their place
/// at the party is another's then.
pub const COMING_IN: Duration = Duration::from_secs(30);

/// How many people of one address may have proven the code and not come in yet. One
/// more takes the place of the first: nobody sees them, so the host could not ask
/// them to leave.
pub const COMING_IN_PER_ADDRESS: usize = 2;

/// How long the address of somebody who left has its own places at the door. They
/// come back as a stranger afterwards, with the same pass.
pub const REMEMBERED: Duration = Duration::from_secs(600);

/// How long a connection may take to prove itself, handshake included.
pub const STRANGER_TIME: Duration = Duration::from_secs(10);

/// The longest message of the code exchange.
pub const DOOR_BYTES: usize = 512;

/// Wrong codes from one address before it has to wait.
pub const WRONG_PER_ADDRESS: u32 = 5;

/// How long an address waits after them.
pub const WRONG_WAIT: Duration = Duration::from_secs(60);

/// Codes tried in a minute, right or wrong, from everybody together.
pub const TRIES_PER_MINUTE: u32 = 10;

/// Wrong codes in all before the party locks until the host unlocks it.
pub const WRONG_IN_ALL: u32 = 20;

/// The longest request a person sends: a deck of the largest size
/// ([`baylee_core::decklimits::MAX_TEXT_BYTES`]) with every byte of it escaped
/// once, and room for the rest.
pub const ASK_BYTES: usize = 300 * 1024;

/// How many requests a person sends in [`ASKS_IN`].
pub const ASKS: u32 = 60;

/// The time [`ASKS`] counts over.
pub const ASKS_IN: Duration = Duration::from_secs(10);

/// The longest message the party sends about itself. A full table with every
/// starting position filled to its limit stays below it.
pub const TELL_BYTES: usize = 2 * 1024 * 1024;

/// The longest frame a seated player sends the engine, as at a gateway.
pub const SEAT_FRAME_BYTES: usize = 64 * 1024;

/// The longest frame a table sends a player, as a client reads from a gateway.
pub const TABLE_FRAME_BYTES: usize = 4 * 1024 * 1024;

/// What may wait to be sent to one connection. A guest too slow to take it is
/// hung up on, comes back, and gets the table as it is by then.
pub const WAITING_BYTES: usize = 2 * TABLE_FRAME_BYTES;

/// How many connections a person opens in [`OPENINGS_IN`], one replacing the other.
/// Past it they are closed without an answer.
pub const OPENINGS: u32 = 20;

/// The time [`OPENINGS`] counts over.
pub const OPENINGS_IN: Duration = Duration::from_secs(20);

/// How often a connection is asked whether somebody is still there.
pub const ASK_ALIVE: Duration = Duration::from_secs(10);

/// How long it may say nothing at all before it counts as lost.
pub const SILENCE: Duration = Duration::from_secs(30);
