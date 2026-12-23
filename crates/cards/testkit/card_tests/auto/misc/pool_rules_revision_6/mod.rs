//! The cards of the pool that rules revision 6 changed, kind by kind: each
//! walk plays every card of its list by the rules of revision 5 and by those
//! of revision 6, and each card has to differ (`docs/cards.md` §"A fix that
//! changes how a card plays").

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

mod copies_of_the_dead;
mod creature_filters;
mod kept_haste;
mod kit;
mod optional_searches;
mod tapping_any_number;
