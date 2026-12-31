//! Psychic Spear before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::PSYCHIC_SPEAR,
    oracle_id = "284b0605-4b33-499e-aff3-e8b9edcce39b",
    scryfall_id = "1c2f024b-e77e-426b-930e-85b87e046f9b",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Psychic Spear",
        mana_cost = mana!("{B}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::RevealHandDiscard {
            filter: &Filter::Or(&[
                Filter::And(&[
                    Filter::CREATURE,
                    Filter::HasSubtype(subtypes::creature::SPIRIT)
                ]),
                Filter::And(&[
                    Filter::HasType(TypeSet::INSTANT),
                    Filter::HasSubtype(subtypes::spell::ARCANE)
                ]),
                Filter::And(&[
                    Filter::HasType(TypeSet::SORCERY),
                    Filter::HasSubtype(subtypes::spell::ARCANE)
                ])
            ])
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    ),],
);
