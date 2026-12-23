//! Urza, Lord Protector — {1}{W}{U} — Legendary Creature — Human Artificer
//! Oracle: Artifact, instant, and sorcery spells you cast cost {1} less to cast.
//! Oracle: {7}: If you both own and control Urza, Lord Protector and an artifact named The Mightstone and Weakstone, exile them, then meld them into Urza, Planeswalker. Activate only as a sorcery.
//! Set: BRO #225 — The Brothers' War | Scryfall ID: 8aefe8bd-216a-4ec1-9362-3f9dbf7fd083 | Oracle ID: df2af646-3e5b-43a3-8f3e-50565889f456
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use crate::tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::URZA_LORD_PROTECTOR,
    oracle_id = "df2af646-3e5b-43a3-8f3e-50565889f456",
    scryfall_id = "8aefe8bd-216a-4ec1-9362-3f9dbf7fd083",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Urza, Lord Protector",
        mana_cost = mana!("{1}{W}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ARTIFICER],
        power = Some(2),
        toughness = Some(4),
        meld_partner = Some("The Mightstone and Weakstone"),
    ),],
    abilities = &[
        static_ability!(
            Filter::Or(&[
                Filter::And(&[Filter::ARTIFACT, Filter::ControlledByYou]),
                Filter::And(&[Filter::HasType(TypeSet::INSTANT), Filter::ControlledByYou]),
                Filter::And(&[Filter::HasType(TypeSet::SORCERY), Filter::ControlledByYou])
            ]),
            Modifier::SpellsCostLess(1)
        ),
        activated!(
            cost!("{7}"),
            &[Effect::MeldPair {
                source_name: "Urza, Lord Protector",
                partner_name: "The Mightstone and Weakstone",
                partner_types: TypeSet::ARTIFACT,
                require_attacking: false,
                enters_tapped: false,
                enters_attacking: false,
                melded: &tokens::URZA_PLANESWALKER
            }],
            timing = ActivationTiming::SorcerySpeed
        ),
    ],
);
