//! Crush Underfoot — {1}{R} — Kindred Instant — Giant
//! Oracle: Choose a Giant creature you control. It deals damage equal to its power to target creature.
//! Set: MMA #109 — Modern Masters | Scryfall ID: 756025a8-1096-4e7c-bbfe-6237e4a76216 | Oracle ID: 81686da0-85fc-4938-962b-24443de3ada1
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_GIANT: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::GIANT),
    Filter::ControlledByYou,
]);

card!(
    index = index::CRUSH_UNDERFOOT,
    oracle_id = "81686da0-85fc-4938-962b-24443de3ada1",
    scryfall_id = "756025a8-1096-4e7c-bbfe-6237e4a76216",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Crush Underfoot",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::KINDRED.union(TypeSet::INSTANT),
        subtypes = &[subtypes::creature::GIANT],
    ),],
    abilities = &[
        // The Giant is no target: it is chosen as the spell resolves.
        spell!(
            &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Battlefield,
                filter: &YOUR_GIANT,
                min: 1,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then: &[Effect::EventObjectDealsDamageEqualToPower {
                    target: TargetSpec::Object(&Filter::CREATURE)
                }],
                for_unchosen: &[]
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
    ],
);
