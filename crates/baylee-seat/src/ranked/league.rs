//! A league AI's seat (`docs/llm-seat.md` §"The AIs of the upper leagues",
//! baylee-central `central:docs/play/ai-setup.md` §13): Central says which
//! model holds the place, how hard it thinks, by which ways it is reached
//! and which models finish a match when all of them are gone; this machine
//! says which ways it has. What is pure of it is here; the pilot that walks
//! the ways is the program's.

pub mod fault;
pub mod minds;
pub mod purse;
pub mod ways;
pub mod words;

pub use minds::{Notes, Telling};
pub use purse::{Lease, Purse, Stand};
pub use ways::{Way, ways};
