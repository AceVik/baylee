//! What a gateway administrator's page shows (`docs/client-lobby.md`
//! §"Administration"): the gateway's answers as they are read
//! ([`answers`]), an hour of its measurements ([`history`]), and the rows a
//! table is made of, searched and sorted ([`rows`]).
//!
//! The answers are read leniently: a field a newer gateway adds is passed
//! over, and a word it says that this client does not know is `Other`.

pub mod answers;
pub mod history;
pub mod rows;
pub mod say;

pub use answers::{Acts, Barred, Kind, Live, Metrics, Overview, Role, Stage, Table};
pub use history::{Column, History};
pub use rows::{GameRow, GameSort, Place, PlayerRow, PlayerSort, game_rows, player_rows};

#[cfg(test)]
mod tests;
