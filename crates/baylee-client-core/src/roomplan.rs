//! What the room's assistant proposes, worked out against the room as it is
//! (`docs/client/room.md` §"The assistant at the table").
//!
//! Central answers a host's words with a closed list of steps and nothing
//! else. Here every step is held to the room again and becomes lines a host
//! can read and leave out ([`Proposal`]); what is left is turned into the
//! presses the host would make by hand, in the order the room takes them
//! ([`route`]). Each press is tried on a copy of the room first
//! ([`Table::press`]), with the seating rules the server itself uses, so a
//! line that says it can be done has been done once already.
//!
//! Nothing here sends anything. The room's page makes the presses one by one
//! and looks after each whether the room is what the copy said.

mod judge;
mod lines;
mod proposal;
mod route;
mod seats;
mod table;
mod words;

pub use judge::life_of;
pub use lines::{BanList, Facts, Group, Line, Listed, Offered, Reason, State, What};
pub use proposal::{Proposal, game_of};
pub use route::{Goal, Presses, Stay, route, undo};
pub use table::{Chair, Kind, Press, Table};
pub use words::{Names, ask, picture, speaks_of_a_password};

#[cfg(test)]
mod tests;
