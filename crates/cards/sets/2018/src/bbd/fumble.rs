//! Fumble — {1}{U} — Instant
//! Oracle: Return target creature to its owner's hand. Gain control of all Auras and Equipment that were attached to it, then attach them to another creature.
//! Set: BBD #34 — Battlebond | Scryfall ID: 64019dd4-b00b-4521-a869-e302f23167da | Oracle ID: cbf68ddd-596f-4b2d-b93c-3b7976ba4d37
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static WORN: Filter = Filter::Or(&[
    Filter::HasSubtype(subtypes::enchantment::AURA),
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
]);

card!(
    index = index::FUMBLE,
    oracle_id = "cbf68ddd-596f-4b2d-b93c-3b7976ba4d37",
    scryfall_id = "64019dd4-b00b-4521-a869-e302f23167da",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Fumble",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::bounce(TargetSpec::Object(&Filter::CREATURE)),
            Effect::GainControlLtbAttached {
                filter: &WORN,
                duration: Duration::Indefinitely
            },
            Effect::ChooseCard {
                chooser: PlayerRel::You,
                zone: ChooseZone::Battlefield,
                filter: &Filter::CREATURE,
                min: 1,
                max: Amount::Fixed(1),
                movement: ChooseMove::None,
                then: &[Effect::AttachLtbAttachments {
                    of: TargetSpec::Object(&Filter::CREATURE),
                    filter: &WORN,
                    to: TargetSpec::EventObject,
                    optional: false
                }]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
