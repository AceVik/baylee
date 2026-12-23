//! European Highlander, the one Highlander this game plays: at least a
//! hundred cards, one of each but basic lands and cards that say otherwise,
//! no sideboard, and the council's own bans over Vintage's paper cards
//! (owner, 23.12.2026; until 0.5.0 Ranked had a Highlander of its own).
//!
//! Its key is `highlander`, which ranked records and ratings carry.
//! `euhighlander` is what the deck builder stored while there were two, and
//! means the same ([`canonical_format`]).
//!
//! A gateway follows the council's page and sends each card's verdict in the
//! pool's table under `highlander`. [`EUROPEAN_BANS`] is what this build was
//! compiled with: where a gateway starts from, and the word where none says
//! better.

use baylee_cardtext::{Legality, PoolFacts};
use baylee_core::{generated::index, ids::CardIndex};

/// European Highlander's key.
pub const HIGHLANDER: &str = "highlander";
/// Its second name, in decks and lists stored before 0.5.0.
pub const EUROPEAN_HIGHLANDER: &str = "euhighlander";

/// The one key a stored format goes by: [`HIGHLANDER`] for both of its names,
/// and every other as it is written.
#[must_use]
pub fn canonical_format(format: &str) -> &str {
    if format.eq_ignore_ascii_case(HIGHLANDER) || format.eq_ignore_ascii_case(EUROPEAN_HIGHLANDER) {
        HIGHLANDER
    } else {
        format
    }
}

/// Which catalog column supplies a format's paper cards.
#[must_use]
pub fn catalog_key(format: &str) -> &str {
    if canonical_format(format) == HIGHLANDER {
        "vintage"
    } else {
        format
    }
}

/// The council's verdict on a card, from Vintage's and whether the council
/// bans it. Vintage keeps ante, conspiracies, stickers and Attractions out,
/// which the council does as categories; a card Vintage restricts is an
/// ordinary singleton.
#[must_use]
pub const fn highlander_verdict(vintage: Legality, banned: bool) -> Legality {
    if banned {
        return Legality::Banned;
    }
    match vintage {
        Legality::Restricted => Legality::Legal,
        other => other,
    }
}

/// One card verdict shared by the check, the picker and typed searches.
/// A named council ban can be reported offline too. A missing catalog can
/// never make any other card legal.
#[must_use]
pub fn card_legality(card: CardIndex, format: &str, facts: Option<&PoolFacts>) -> Option<Legality> {
    let said = |format: &str| facts?.of(card.get())?.legality(format);
    if canonical_format(format) != HIGHLANDER {
        return said(format);
    }
    if facts.is_some_and(|facts| facts.knows_format(HIGHLANDER)) {
        return said(HIGHLANDER);
    }
    let banned = EUROPEAN_BANS.contains(&card);
    match said("vintage") {
        Some(vintage) => Some(highlander_verdict(vintage, banned)),
        None => banned.then_some(Legality::Banned),
    }
}

/// The day the council's ruling took force that this build was compiled with.
pub const EUROPEAN_BANS_SINCE: &str = "2026-11-15";

/// The council's named bans as of [`EUROPEAN_BANS_SINCE`]
/// (<https://europeanhighlander.eu/rules/>). Use [`card_legality`] for a
/// verdict: it reads a gateway's newer list and accounts for the categories.
/// Identities cover every printing.
pub const EUROPEAN_BANS: &[CardIndex] = &[
    index::ANCESTRAL_RECALL,
    index::BLACK_LOTUS,
    index::FLASH,
    index::LIBRARY_OF_ALEXANDRIA,
    index::MANA_CRYPT,
    index::MANA_VAULT,
    index::MOX_EMERALD,
    index::MOX_JET,
    index::MOX_PEARL,
    index::MOX_RUBY,
    index::MOX_SAPPHIRE,
    index::NADU_WINGED_WISDOM,
    index::SOL_RING,
    index::STRIP_MINE,
    index::THASSA_S_ORACLE,
    index::TIME_VAULT,
    index::TIME_WALK,
    index::TINKER,
    index::TOLARIAN_ACADEMY,
    index::TREASURE_CRUISE,
    index::UNDERWORLD_BREACH,
    index::VAMPIRIC_TUTOR,
    index::WHITE_PLUME_ADVENTURER,
    index::CHAOS_ORB,
    index::FALLING_STAR,
    index::SHAHRAZAD,
    index::CLEANSE,
    index::CRUSADE,
    index::IMPRISON,
    index::INVOKE_PREJUDICE,
    index::JIHAD,
    index::PRADESH_GYPSIES,
    index::STONE_THROWING_DEVILS,
];

/// Those of [`EUROPEAN_BANS`] the council lists under dexterity and subgames.
pub const EUROPEAN_DEXTERITY: &[CardIndex] =
    &[index::CHAOS_ORB, index::FALLING_STAR, index::SHAHRAZAD];

/// Those of [`EUROPEAN_BANS`] taken out of every format for what they depict.
pub const EUROPEAN_POLICY: &[CardIndex] = &[
    index::CLEANSE,
    index::CRUSADE,
    index::IMPRISON,
    index::INVOKE_PREJUDICE,
    index::JIHAD,
    index::PRADESH_GYPSIES,
    index::STONE_THROWING_DEVILS,
];

/// The cards the council allows on trial, with the first day and the day of
/// its next review. They are legal until the council says otherwise.
pub const EUROPEAN_TRIALS: &[(CardIndex, &str, &str)] = &[
    (index::SENSEI_S_DIVINING_TOP, "2026-11-15", "2027-02-15"),
    (index::SKULLCLAMP, "2026-11-15", "2027-02-15"),
];
