//! Corpse Lunge — {2}{B} — Instant
//! Oracle: As an additional cost to cast this spell, exile a creature card from your graveyard.
//! Oracle: Corpse Lunge deals damage equal to the exiled card's power to target creature.
//! Set: ISD #93 — Innistrad | Scryfall ID: 2a74b987-527a-4560-a018-19d6bdf7e8b7 | Oracle ID: 1392cfbc-ea8a-4eb3-8680-ddd12a3bbb6d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::CORPSE_LUNGE,
    oracle_id = "1392cfbc-ea8a-4eb3-8680-ddd12a3bbb6d",
    scryfall_id = "2a74b987-527a-4560-a018-19d6bdf7e8b7",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Corpse Lunge",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::INSTANT,
        mandatory_additional_costs = &[CostPart::ExileFromGraveyard(&Filter::CREATURE)],
    ),],
    abilities = &[spell!(
        &[Effect::DealDamage {
            amount: Amount::OfCardsInZone {
                what: CardsNumber::TotalPower,
                zone: ZoneSel::LinkedExile,
                filter: &Filter::Any,
            },
            target: TargetSpec::Object(&Filter::CREATURE),
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
