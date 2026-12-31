//! Sepulchral Primordial before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SEPULCHRAL_PRIMORDIAL,
    oracle_id = "480454a0-fb10-432b-a963-8b0c0ffc6680",
    scryfall_id = "2ed2b1d9-3c23-4f2e-b816-6f2bea74b797",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    keywords = KeywordSet::INTIMIDATE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Sepulchral Primordial",
        mana_cost = mana!("{5}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::AVATAR],
        power = Some(5),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::MayDo {
            effects: &[Effect::GraveyardToBattlefield {
                target: TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::Opponent),
                owner_control: false,
                counters: None
            }]
        }],
        targets = Some(
            TargetReq::up_to_one(TargetSpec::CardInGraveyard(
                &Filter::CREATURE,
                PlayerRel::Opponent
            ))
            .with_constraint(TargetConstraint::OnePerPlayer)
        )
    ),],
);
