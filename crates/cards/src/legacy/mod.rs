//! Cards as an earlier rules revision plays them (`HouseRules::rules_revision`).
//!
//! A fix that changes how a card plays is written for a revision
//! (`baylee_core::preset::RULES_REVISION`), and the card's file holds the
//! fixed definition. The definition from before the fix stays here, a
//! verbatim copy, so a game below that revision, every record from before
//! the fix among them, plays the card it was played with, down to the
//! hashes it recorded (owner, 07.12.2026: the trained AI learns from those
//! records). [`before`] is the one door; the engine asks it through
//! `CardLookup::card_at_revision`.
//!
//! Adding one: copy the card's definition as it was before the fix into a
//! file here (`r<last revision it held>_<slug>.rs`), unchanged below its
//! module comment, and add a row to [`ROWS`] with the revision the fix was
//! written for. Never edit a copy afterwards.
//!
//! `COMPAT(rules_revision 1)`: every row here exists for records below
//! the revision its fix was written for; a row goes when they are retired.

use baylee_cards_dsl::CardDef;
use baylee_core::ids::CardIndex;

mod r0_balduvian_dead;
mod r0_binding_agony;
mod r0_clamavus;
mod r0_ebony_charm;
mod r0_elephant_grass;
mod r0_hand_to_hand;
mod r0_haunting_apparition;
mod r0_mangara_s_blessing;
mod r0_nurturing_pixie;
mod r0_pallimud;
mod r0_rampant_growth;
mod r0_relentless_assault;
mod r0_rhox;
mod r0_rysorian_badger;
mod r0_secret_rendezvous;
mod r0_soldevi_heretic;
mod r0_stature_size_shifter;
mod r0_tetsuko_umezawa_fugitive;
mod r0_thieves_tools;
mod r0_thorn_elemental;
mod r0_toxrill_the_corrosive;
mod r0_undergrowth;
mod r0_urza_s_saga;
mod r0_warping_wurm;

/// One card's definition below the revision that changed it.
struct Row {
    card: CardIndex,
    /// The first revision that plays the card's current definition.
    fixed_in: u16,
    old: &'static CardDef,
}

/// Every card a revision changed, by card; one row per change.
static ROWS: &[Row] = &[
    Row {
        card: baylee_core::generated::index::BALDUVIAN_DEAD,
        fixed_in: 1,
        old: &r0_balduvian_dead::CARD,
    },
    Row {
        card: baylee_core::generated::index::BINDING_AGONY,
        fixed_in: 1,
        old: &r0_binding_agony::CARD,
    },
    Row {
        card: baylee_core::generated::index::CLAMAVUS,
        fixed_in: 1,
        old: &r0_clamavus::CARD,
    },
    Row {
        card: baylee_core::generated::index::EBONY_CHARM,
        fixed_in: 1,
        old: &r0_ebony_charm::CARD,
    },
    Row {
        card: baylee_core::generated::index::ELEPHANT_GRASS,
        fixed_in: 1,
        old: &r0_elephant_grass::CARD,
    },
    Row {
        card: baylee_core::generated::index::HAND_TO_HAND,
        fixed_in: 1,
        old: &r0_hand_to_hand::CARD,
    },
    Row {
        card: baylee_core::generated::index::HAUNTING_APPARITION,
        fixed_in: 1,
        old: &r0_haunting_apparition::CARD,
    },
    Row {
        card: baylee_core::generated::index::MANGARA_S_BLESSING,
        fixed_in: 1,
        old: &r0_mangara_s_blessing::CARD,
    },
    Row {
        card: baylee_core::generated::index::NURTURING_PIXIE,
        fixed_in: 1,
        old: &r0_nurturing_pixie::CARD,
    },
    Row {
        card: baylee_core::generated::index::PALLIMUD,
        fixed_in: 1,
        old: &r0_pallimud::CARD,
    },
    Row {
        card: baylee_core::generated::index::RAMPANT_GROWTH,
        fixed_in: 1,
        old: &r0_rampant_growth::CARD,
    },
    Row {
        card: baylee_core::generated::index::RELENTLESS_ASSAULT,
        fixed_in: 1,
        old: &r0_relentless_assault::CARD,
    },
    Row {
        card: baylee_core::generated::index::RHOX,
        fixed_in: 1,
        old: &r0_rhox::CARD,
    },
    Row {
        card: baylee_core::generated::index::RYSORIAN_BADGER,
        fixed_in: 1,
        old: &r0_rysorian_badger::CARD,
    },
    Row {
        card: baylee_core::generated::index::SECRET_RENDEZVOUS,
        fixed_in: 1,
        old: &r0_secret_rendezvous::CARD,
    },
    Row {
        card: baylee_core::generated::index::SOLDEVI_HERETIC,
        fixed_in: 1,
        old: &r0_soldevi_heretic::CARD,
    },
    Row {
        card: baylee_core::generated::index::STATURE_SIZE_SHIFTER,
        fixed_in: 1,
        old: &r0_stature_size_shifter::CARD,
    },
    Row {
        card: baylee_core::generated::index::TETSUKO_UMEZAWA_FUGITIVE,
        fixed_in: 1,
        old: &r0_tetsuko_umezawa_fugitive::CARD,
    },
    Row {
        card: baylee_core::generated::index::THIEVES_TOOLS,
        fixed_in: 1,
        old: &r0_thieves_tools::CARD,
    },
    Row {
        card: baylee_core::generated::index::THORN_ELEMENTAL,
        fixed_in: 1,
        old: &r0_thorn_elemental::CARD,
    },
    Row {
        card: baylee_core::generated::index::TOXRILL_THE_CORROSIVE,
        fixed_in: 1,
        old: &r0_toxrill_the_corrosive::CARD,
    },
    Row {
        card: baylee_core::generated::index::UNDERGROWTH,
        fixed_in: 1,
        old: &r0_undergrowth::CARD,
    },
    Row {
        card: baylee_core::generated::index::URZA_S_SAGA,
        fixed_in: 1,
        old: &r0_urza_s_saga::CARD,
    },
    Row {
        card: baylee_core::generated::index::WARPING_WURM,
        fixed_in: 1,
        old: &r0_warping_wurm::CARD,
    },
];

/// The definition `card` had at rules revision `revision`, when a later fix
/// changed it; `None` when the card's own file is what that revision plays.
/// With two fixes of one card, the earliest one the revision is below wins.
#[must_use]
pub fn before(card: CardIndex, revision: u16) -> Option<&'static CardDef> {
    ROWS.iter()
        .filter(|row| row.card == card && revision < row.fixed_in)
        .min_by_key(|row| row.fixed_in)
        .map(|row| row.old)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every copy names the card its row is for, and no fix is written for a
    /// revision this build does not play.
    #[test]
    fn every_row_is_its_own_card_at_a_known_revision() {
        for row in ROWS {
            assert_eq!(row.old.index, row.card);
            assert!((1..=baylee_core::preset::RULES_REVISION).contains(&row.fixed_in));
            assert!(before(row.card, row.fixed_in).is_none());
            assert!(before(row.card, row.fixed_in - 1).is_some());
        }
    }
}
