//! Balan, Wandering Knight — {2}{W}{W} — Legendary Creature — Cat Knight
//! Oracle: First strike
//! Oracle: Balan has double strike as long as two or more Equipment are attached to it.
//! Oracle: {1}{W}: Attach all Equipment you control to Balan.
//! Set: CMM #16 — Commander Masters | Scryfall ID: 049ebad9-bf65-48e2-9640-c11b5f04e38b | Oracle ID: d12cfd46-73c2-4206-9a10-0d2e7d6ac87e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static EQUIPMENT_ON_IT: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
    Filter::AttachedToSource,
]);

static YOUR_EQUIPMENT: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
    Filter::ControlledByYou,
]);

card!(
    index = index::BALAN_WANDERING_KNIGHT,
    oracle_id = "d12cfd46-73c2-4206-9a10-0d2e7d6ac87e",
    scryfall_id = "049ebad9-bf65-48e2-9640-c11b5f04e38b",
    color_identity = ColorSet::from_slice(&[Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FIRST_STRIKE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Balan, Wandering Knight",
        mana_cost = mana!("{2}{W}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::CAT, subtypes::creature::KNIGHT],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::DOUBLE_STRIKE),
            condition = Some(Condition::BattlefieldCount(&EQUIPMENT_ON_IT, 2))
        ),
        activated!(
            cost!("{1}{W}"),
            &[Effect::RepeatEachObject {
                zone: ZoneSel::Battlefield,
                filter: &YOUR_EQUIPMENT,
                only_found: false,
                then: &[Effect::AttachObject {
                    object: TargetSpec::EventObject,
                    to: TargetSpec::ThisObject,
                    optional: false
                }]
            }]
        ),
    ],
);
