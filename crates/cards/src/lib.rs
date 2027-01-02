//! baylee-cards — the compiled card registry, as libraries read it.
//!
//! The card files and the tables that name them are compiled in
//! `baylee-cards-pool`, which only programs link; this crate reads them
//! through [`generated`] (`baylee-cards-base`), so a changed card rebuilds
//! none of the libraries that look cards up (`docs/cards.md`).

#![warn(missing_docs)]

use baylee_cards_dsl::CardDef;
use baylee_core::ids::CardIndex;

/// Deterministic CardDsl AST encoder and semantic summary vectors.
pub mod carddsl;
/// Synergistic, curve-balanced, pip-accurate deck generator and coverage corpus builder.
pub mod deckgen;
/// Deck parsing and name resolution against the registry (acceptance
/// deck format, `"N Card Name"` lines, preset assembly).
pub mod decks;
/// What the lobby's deck list says about a deck: copies, colours,
/// commanders (#254).
pub mod digest;
/// Booster draft, private picks and Limited deck registration.
pub mod draft;
/// Printed emblem cards worn by card-created emblems (CR 114).
pub mod emblems;
/// Deck shapes: size, copy limits, leaders and colour identity.
pub mod formats;
/// Generated: which printed sentence each ability came from.
pub mod generated_lines;
/// Generated: the name table — which card a printed English name is.
pub mod generated_names;
/// Generated: every card's English Oracle text, per face.
pub mod generated_oracle;
/// Generated: which cards have a back, and which are double-faced.
pub mod generated_sides;
/// Cards as an earlier rules revision plays them.
pub mod legacy;
/// Which printed sentence an ability came from (the reader of
/// [`generated_lines`]).
pub mod lines;
/// Pool-wide lints over the card data (tests only).
#[cfg(test)]
mod lints;
/// The L5 mutation switch, `BAYLEE_MUTATE` (tests and the `mutate` feature
/// only; `docs/verification-hooks.md`).
#[cfg(any(test, feature = "mutate"))]
pub mod mutate;
/// The English Oracle text of a card's face (the reader of
/// [`generated_oracle`]).
pub mod oracle;
/// The registry as deck-builder rows — what a deck may be built from.
pub mod pool;
/// Verified physical printing facts and per-copy deck choices.
pub mod print_rules;
/// Which kinds of mana a card's printed mana abilities name (`/pool`'s
/// `produces`).
pub mod produces;
pub mod ranked;
/// Whether a card has a back to show, and whether it is double-faced.
pub mod sides;
/// The cards without a definition, as they are printed: for building, showing
/// and checking a deck, never for a game.
pub mod unbuilt;
pub use baylee_cards_base::{filters, generated, generated_tokens, tokens};
pub use baylee_cards_dsl as dsl;

// The tests look cards up, so their binary holds the pool.
#[cfg(test)]
use baylee_cards_pool as _;

/// Looks up a card definition by Scryfall oracle id.
#[must_use]
pub fn by_oracle_id(oracle_id: &str) -> Option<&'static CardDef> {
    generated::by_oracle_id(oracle_id).map(mutated)
}

/// Looks up a card definition by its dense runtime index.
#[must_use]
pub fn by_index(index: CardIndex) -> Option<&'static CardDef> {
    generated::by_index(index).map(mutated)
}

/// A card's printed definition, also of a card this build cannot play
/// ([`unbuilt`]). For whoever builds, shows or checks a deck; a game asks
/// [`by_index`].
#[must_use]
pub fn known(index: CardIndex) -> Option<&'static CardDef> {
    by_index(index).or_else(|| unbuilt::by_index(index).map(|card| &card.def))
}

/// Whether a game may hold this card: it has a definition that claims every
/// printed sentence. A card read only in part is a card that plays wrong, so
/// it counts as not playable, as one without a definition does.
#[must_use]
pub fn plays(index: CardIndex) -> bool {
    by_index(index).is_some_and(CardDef::is_fully_read)
}

/// The definition a game at rules revision `revision` plays
/// (`HouseRules::rules_revision`): the card as it was before a later fix
/// ([`legacy`]), else [`by_index`].
#[must_use]
pub fn by_index_at(index: CardIndex, revision: u16) -> Option<&'static CardDef> {
    legacy::before(index, revision).or_else(|| by_index(index))
}

// The registry's three doors hand out a mutant in the card's place while
// `BAYLEE_MUTATE` names one (`mutate`), and the card itself everywhere else.
#[cfg(any(test, feature = "mutate"))]
use mutate::apply as mutated;

#[cfg(not(any(test, feature = "mutate")))]
#[inline]
const fn mutated(def: &'static CardDef) -> &'static CardDef {
    def
}

/// Number of cards in the ordinary deck pool.
#[must_use]
pub fn count() -> usize {
    static COUNT: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *COUNT.get_or_init(|| all().count())
}

/// Every card in the ordinary deck pool, in index order.
///
/// The pool is what a deck builder can offer, so something has to be able to
/// walk it. Index order rather than table order: the order is what a player
/// sees when nothing else sorts the list, and a `HashMap`'s order is not an
/// order.
pub fn all() -> impl Iterator<Item = &'static CardDef> {
    registered().filter(|def| !is_plane(def))
}

fn is_plane(def: &CardDef) -> bool {
    def.faces[0]
        .types
        .contains(baylee_core::types::TypeSet::PLANE)
}

/// The shared planar deck (CR 901.15), in stable index order before shuffling.
/// A plane with even one untested line stays out.
pub fn planes() -> impl Iterator<Item = &'static CardDef> {
    registered().filter(|def| is_plane(def) && def.coverage == dsl::Coverage::Implemented)
}

/// All definitions, including nontraditional cards, for the rules and codegen.
pub fn registered() -> impl Iterator<Item = &'static CardDef> {
    generated::BY_INDEX
        .iter()
        .filter_map(|slot| *slot)
        .map(mutated)
}

/// Hash of the whole pool (client cache invalidation / gateway handshake).
#[must_use]
pub fn pool_hash() -> u64 {
    generated::POOL_HASH
}

#[cfg(test)]
mod tests;
