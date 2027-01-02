//! What a gateway administrator's page shows (`docs/client-lobby/admin.md`
//! §"Administration"): the gateway's answers as they are read
//! ([`answers`]), an hour of its measurements ([`history`]), and the rows a
//! table is made of, searched and sorted ([`rows`]).
//!
//! What else an administrator asks and orders, and with which token of Baylee
//! Central's, is in [`asks`]; its answers have a module for each subject:
//! [`statistics`] and the sums beside them ([`card_use`], [`balance`],
//! [`play_times`], [`connections`], [`ai_results`], [`modes`]), finished
//! [`games`], [`players`], [`cards`], [`notices`] to
//! players, running [`tables`], the [`server`] over time, its [`machine`] right
//! now and its [`database`]. Central's own administrators
//! read Central's answers in [`central`]. Each of them stands made up in
//! [`made_up`]. The page itself, without its pixels, is [`desk`].
//!
//! The answers are read leniently: a field a newer gateway adds is passed
//! over, and a word it says that this client does not know is `Other`.

pub mod ai_results;
pub mod answers;
pub mod asks;
pub mod balance;
pub mod card_use;
pub mod cards;
pub mod central;
pub mod configuration;
pub mod connections;
pub mod database;
pub mod desk;
pub mod detail;
pub mod games;
pub mod history;
pub mod log;
pub mod machine;
pub mod made_up;
pub mod modes;
pub mod notices;
pub mod ordered;
pub mod play_times;
pub mod players;
pub mod range;
pub mod rows;
pub mod say;
pub mod search;
pub mod server;
pub mod settings;
pub mod statistics;
pub mod sums;
pub mod tables;
pub mod today;
pub mod wanted_cards;

pub use answers::{Acts, Barred, Kind, Live, Metrics, Overview, Role, Stage, Table};
pub use history::{Column, History};
pub use rows::{GameRow, GameSort, Place, PlayerRow, PlayerSort, game_rows, player_rows};

#[cfg(test)]
mod contract_tests;
#[cfg(test)]
mod tests;
