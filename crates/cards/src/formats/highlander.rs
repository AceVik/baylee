//! Highlander formats share the catalog's paper-card coverage. Only the
//! Ranked variant inherits Vintage restrictions. European Highlander has
//! its own council and an independent ban list.

use baylee_cardtext::{Legality, PoolFacts};
use baylee_core::{generated::index, ids::CardIndex};

/// Baylee Ranked's format key.
pub const HIGHLANDER: &str = "highlander";
/// European Highlander, for deck construction outside Ranked.
pub const EUROPEAN_HIGHLANDER: &str = "euhighlander";

/// Which catalog column supplies a format's paper legality.
#[must_use]
pub fn catalog_key(format: &str) -> &str {
    if format.eq_ignore_ascii_case(HIGHLANDER) || format.eq_ignore_ascii_case(EUROPEAN_HIGHLANDER) {
        "vintage"
    } else {
        format
    }
}

/// One card verdict shared by the check, the picker and typed searches.
/// A named council ban can be reported offline too. A missing catalog can
/// never make any other card legal.
#[must_use]
pub fn card_legality(card: CardIndex, format: &str, facts: Option<&PoolFacts>) -> Option<Legality> {
    let european = format.eq_ignore_ascii_case(EUROPEAN_HIGHLANDER);
    if european && EUROPEAN_BANS.contains(&card) {
        return Some(Legality::Banned);
    }
    let verdict = facts?.of(card.get())?.legality(catalog_key(format))?;
    // Vintage excludes ante, conspiracies, stickers and Attractions too.
    // Its restricted cards are otherwise ordinary singletons in Europe.
    Some(match verdict {
        Legality::Restricted if european => Legality::Legal,
        other => other,
    })
}

/// Named bans for the deck cache to fingerprint. Use [`card_legality`]
/// for a verdict that also accounts for category restrictions.
/// Effective 2026-11-15. <https://europeanhighlander.eu/rules/>
/// The two starred trial cards (Top and Skullclamp) are legal until the
/// council's February 2027 review. Identities cover every printing.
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
