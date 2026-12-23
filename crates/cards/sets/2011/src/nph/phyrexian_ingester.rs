//! Phyrexian Ingester — {6}{U} — Creature — Phyrexian Beast
//! Oracle: Imprint — When this creature enters, you may exile target nontoken creature.
//! Oracle: This creature gets +X/+Y, where X is the exiled creature card's power and Y is its toughness.
//! Set: CMM #111 — Commander Masters | Scryfall ID: 6fcefb3c-2581-4dfa-96c5-36a17d762526 | Oracle ID: ec9c35f2-6a68-45e7-a86e-9f5af9fe28fc
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::PHYREXIAN_INGESTER,
    oracle_id = "ec9c35f2-6a68-45e7-a86e-9f5af9fe28fc",
    scryfall_id = "6fcefb3c-2581-4dfa-96c5-36a17d762526",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Phyrexian Ingester",
        mana_cost = mana!("{6}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::PHYREXIAN, subtypes::creature::BEAST],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::MayDo {
                effects: &[Effect::ExileTargetsWithSource]
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(
                &Filter::NONTOKEN_CREATURE
            )))
        ),
        static_ability!(
            Filter::This,
            Modifier::ModifyPTByAmount {
                power: Amount::OfCardsInZone {
                    what: CardsNumber::TotalPower,
                    zone: ZoneSel::LinkedExile,
                    filter: &Filter::CREATURE,
                },
                toughness: Amount::OfCardsInZone {
                    what: CardsNumber::TotalToughness,
                    zone: ZoneSel::LinkedExile,
                    filter: &Filter::CREATURE,
                },
            }
        ),
    ],
);
