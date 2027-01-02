//! The gateway's HTTP and socket routes, one concern to a file. `main.rs`
//! builds the router from them; everything they share (the state, the
//! answers, the session check) stays there.

pub(crate) mod advent;
mod catalog;
mod chair_decks;
pub(super) mod deck_export;
mod deck_lines;
mod decks;
pub(crate) mod draft;
pub(crate) mod event_looks;
pub(crate) mod game_types;
mod info;
mod listing;
mod lobby_feed;
pub(crate) mod mana;
pub(crate) mod participation;
mod rematch;
pub(crate) mod remove_player;
mod replays;
pub(crate) mod room_list;
mod rooms;
mod seat_grant;
pub(crate) mod seating;
pub(crate) use seat_grant::SeatGrant;
pub(crate) mod seat_socket;
mod settings;
pub(crate) mod signin;
mod stats;
mod submitted_deck;
mod table_view;
mod tables;
mod terms;
mod tickets;
pub(crate) mod wanted;
pub(crate) mod watch;

pub(crate) use catalog::*;
pub(crate) use chair_decks::{
    MAX_BODY as MAX_CHAIR_DECKS_BODY, ShelfVerdicts, read as read_chair_decks,
    set as set_chair_decks,
};
pub(crate) use deck_lines::*;
pub(crate) use decks::*;
pub(crate) use info::*;
pub(crate) use listing::*;
pub(crate) use lobby_feed::*;
pub(crate) use rematch::*;
pub(crate) use replays::*;
pub(crate) use rooms::*;
pub(crate) use seat_socket::*;
pub(crate) use settings::*;
pub(crate) use signin::*;
pub(crate) use stats::*;
pub(crate) use submitted_deck::SUBMITTED;
pub(crate) use table_view::*;
pub(crate) use tables::*;
pub(crate) use terms::mark_standing;
pub(crate) use tickets::*;
pub(crate) use watch::*;

#[cfg(test)]
mod tests;
