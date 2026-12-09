//! Which definition of a card the trainer reads (`--rules-revision`).
//!
//! A game plays each card at its own rules revision
//! (`HouseRules::rules_revision`): the engine reads the card as it was
//! before a fix written for a later revision (`baylee_cards::legacy`,
//! through `RevisedLookup`), so a record replays the card it was played
//! with. The trainer reads cards too, for its observations, its card tables
//! and its structure catalog, and by default it reads the current
//! definitions, as every build before. A record of revision 0 then replays
//! the old card while the model is shown the new one, and
//! `card_structure4 --check-model` withdraws every card a fix changed.
//!
//! `convert4 --rules-revision N` and `card_structure4 --rules-revision N`
//! set the revision once, at the start, for a conversion whose records all
//! played at it: every card the trainer reads is then the one that revision
//! plays (owner, 08.12.2026: the training data stays fully usable). Unset,
//! nothing changes. Live play never sets it.
//!
//! `COMPAT(rules_revision 1)`: exists for records below the newest
//! revision; it goes with `baylee_cards::legacy`.

use baylee_cards_dsl::CardDef;
use baylee_core::ids::CardIndex;
use std::sync::OnceLock;

static REVISION: OnceLock<u16> = OnceLock::new();

/// Reads every card at rules revision `revision` from now on, in this
/// process.
///
/// # Errors
/// Another revision was set before.
pub fn read_at(revision: u16) -> anyhow::Result<()> {
    let set = *REVISION.get_or_init(|| revision);
    anyhow::ensure!(
        set == revision,
        "cards are read at rules revision {set} already, not {revision}"
    );
    Ok(())
}

/// The rules revision every card is read at, if one was set ([`read_at`]).
#[must_use]
pub fn revision() -> Option<u16> {
    REVISION.get().copied()
}

/// The definition of `card` the trainer reads: the one [`revision`] plays
/// (`baylee_cards::by_index_at`), or the current one when none was set.
#[must_use]
pub fn card(index: CardIndex) -> Option<&'static CardDef> {
    match revision() {
        Some(revision) => baylee_cards::by_index_at(index, revision),
        None => baylee_cards::by_index(index),
    }
}
