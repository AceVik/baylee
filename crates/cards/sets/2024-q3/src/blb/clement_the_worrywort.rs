//! Clement, the Worrywort — {1}{G}{U} — Legendary Creature — Frog Druid
//! Oracle: Vigilance
//! Oracle: Whenever Clement or another creature you control enters, return up to one target creature you control with lesser mana value to its owner's hand.
//! Oracle: Frogs you control have "{T}: Add {G} or {U}. Spend this mana only to cast a creature spell."
//! Set: BLB #209 — Bloomburrow | Scryfall ID: 7028130c-c91d-4bf7-b0b0-450f71107d7a | Oracle ID: 57ce5ebd-cfac-4bb9-b010-04d0c285be27
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "Lesser mana value": below the entering creature's, so at most one less,
/// and nothing where that one has none.
static SMALLER_CREATURE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledByYou,
    Filter::Not(&Filter::Or(&[
        Filter::CmcEqualsAmount(&Amount::EventManaValue),
        Filter::Not(&Filter::CmcAtMostAmount(&Amount::EventManaValue)),
    ])),
]);

static FROG_MANA: AbilityDef =
    mana_ability!(&[Effect::mana_choice(&[ManaColor::Green, ManaColor::Blue])
        .restricted(&Filter::CREATURE, SpendRider::None)]);

card!(
    index = index::CLEMENT_THE_WORRYWORT,
    oracle_id = "57ce5ebd-cfac-4bb9-b010-04d0c285be27",
    scryfall_id = "7028130c-c91d-4bf7-b0b0-450f71107d7a",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Green]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::VIGILANCE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Clement, the Worrywort",
        mana_cost = mana!("{1}{G}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::FROG, subtypes::creature::DRUID],
        power = Some(3),
        toughness = Some(3)
    )],
    abilities = &[
        triggered!(
            Trigger::EntersBattlefield(&Filter::YOUR_CREATURE),
            &[Effect::bounce(TargetSpec::Object(&SMALLER_CREATURE))],
            targets = Some(TargetReq::up_to_one(TargetSpec::Object(&SMALLER_CREATURE)))
        ),
        static_ability!(
            Filter::And(&[
                Filter::HasSubtype(subtypes::creature::FROG),
                Filter::ControlledByYou
            ]),
            Modifier::GrantActivatedDefinition(&FROG_MANA)
        )
    ],
);
