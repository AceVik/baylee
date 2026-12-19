//! Beseech the Mirror — {1}{B}{B}{B} — Sorcery
//! Oracle: Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
//! Oracle: Search your library for a card, exile it face down, then shuffle. If this spell was bargained, you may cast the exiled card without paying its mana cost if that spell's mana value is 4 or less. Put the exiled card into your hand if it wasn't cast this way.
//! Set: WOE #82 — Wilds of Eldraine | Scryfall ID: 18c59776-e1f1-4197-a128-db1d603f56b7 | Oracle ID: cbbe535b-12d6-4e6c-8b26-9220f06a1604
// IMPLEMENTED

use baylee_cards_dsl::prelude::*;

card!(
    index = index::BESEECH_THE_MIRROR,
    oracle_id = "cbbe535b-12d6-4e6c-8b26-9220f06a1604",
    scryfall_id = "18c59776-e1f1-4197-a128-db1d603f56b7",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Beseech the Mirror",
        mana_cost = mana!("{1}{B}{B}{B}"),
        types = TypeSet::SORCERY,
        bargain = true,
    ),],
    abilities = &[spell!(&[
        Effect::SearchLibrary {
            filter: &Filter::Any,
            finds: &[Find::EXILE_FACE_DOWN],
            optional: false
        },
        Effect::IfCondition {
            condition: Condition::Bargained,
            then: &[Effect::Play {
                source: PlaySource::LinkedExile,
                filter: &Filter::Any,
                controller: PlayerRel::You,
                count: PlayCount::One,
                cost: PlayCostMode::WithoutPayingIfManaValueAtMost(4),
                cast_only: true,
                copy: false,
                exile_instead_of_graveyard: false,
                optional: true
            }],
            otherwise: &[]
        },
        Effect::ReturnLinkedExile { to: ZoneRef::Hand }
    ]),],
);
