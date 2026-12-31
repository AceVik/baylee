//! The seat bridge: a mind at a table, as an ordinary socket player.
//!
//! The bridge signs in, takes a chair, opens the seat's socket with a ticket
//! like any client, and plays: every question the table asks this seat is
//! either answered by the seat's standing orders or handed to a [`Mind`],
//! whose answer is checked against the question before it is sent. It knows
//! nothing the seat's own view does not show, and the gateway cannot tell it
//! from a person, except by the name it must sit under ([`Disclosure`]).
//!
//! The pieces, from the wire in:
//!
//! - [`link`]: the socket, bought with a ticket and dialled again when it
//!   drops, by the client's own rules ([`baylee_client_core::wsticket`],
//!   [`baylee_client_core::reconnect`]);
//! - [`memory`]: what the seat has been told (the table, the newest view,
//!   the seat's log);
//! - [`wake`]: the standing orders, which answer what is not a decision;
//! - [`referee`]: an answer held to its question before it is sent;
//! - [`seat`]: the rules between a frame and an answer, with no socket and
//!   no clock ([`SeatCore`]);
//! - [`mind`]: what answers the real decisions ([`HouseMind`] and
//!   [`ScriptedMind`] here; a language model and a trained net later);
//! - [`transcript`]: what happened, one JSON line at a time;
//! - [`lobby`] and [`deck`]: signing in, the deck, the room;
//! - [`config`] and [`spend`]: a language model's settings file and the
//!   spend book that holds its caps across games (`docs/llm-seat.md`);
//! - [`reports`] and [`lookup`]: the rules or engine errors a language
//!   model reports, and the card text it may read before it answers
//!   (`docs/protocol/llm-protocol.md` §"Reports and lookups");
//! - [`ranked`]: an AI account that plays Ranked through Baylee Central,
//!   as a person's native client does (`docs/llm-seat.md` §"The ranked
//!   runner").
//!
//! [`bridge::play`] runs them all against a gateway.

// The tests look cards up, so their binary holds the pool.
#[cfg(test)]
use baylee_cards_pool as _;

pub mod bridge;
pub mod canary;
pub mod config;
pub mod deck;
pub mod deckbuild;
pub mod declare;
pub mod house;
pub mod keys;
pub mod link;
pub mod llm;
pub mod lobby;
pub mod lookup;
pub mod mcp_codex;
pub mod memory;
pub mod mind;
pub mod narrator;
pub mod ranked;
pub mod referee;
pub mod reports;
pub mod scripted;
pub mod seat;
pub mod show;
pub mod spend;
pub mod stop;
#[cfg(test)]
mod testnet;
pub mod transcript;
pub mod wake;

pub use house::HouseMind;
pub use memory::TableMemory;
pub use mind::{
    Answer, BatchMind, Batched, DeckCard, DeckList, Deliberation, Disclosure, GameContext, Mind,
    MindError, Readiness, Refusal, RefusedBy, Request, Thinking,
};
pub use scripted::ScriptedMind;
pub use seat::{BridgeConfig, By, Labelled, SeatCore, Stats, Step};
pub use transcript::Transcript;
pub use wake::WakeFilter;
