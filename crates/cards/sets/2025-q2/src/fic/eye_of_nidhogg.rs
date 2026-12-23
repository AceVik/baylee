//! Eye of Nidhogg — {2}{B} — Legendary Enchantment — Aura
//! Oracle: Enchant creature
//! Oracle: Enchanted creature is a black Dragon with base power and toughness 4/2, has flying and deathtouch, and is goaded. (It attacks each combat if able and attacks a player other than you if able.)
//! Oracle: When Eye of Nidhogg is put into a graveyard from the battlefield, return it to its owner's hand.
//! Set: FIC #44 — Final Fantasy Commander | Scryfall ID: 186862e7-91ba-47e9-bc38-e8e20772d40c | Oracle ID: c288f184-0beb-4cc9-9b0a-5f3c4b9e70d7
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::EYE_OF_NIDHOGG,
    oracle_id = "c288f184-0beb-4cc9-9b0a-5f3c4b9e70d7",
    scryfall_id = "186862e7-91ba-47e9-bc38-e8e20772d40c",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Eye of Nidhogg",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::ENCHANTMENT,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::enchantment::AURA]
    )],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::CREATURE)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::ReplaceCreatureTypes(subtypes::creature::DRAGON)
        ),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::SetColor(ColorSet::from_slice(&[Color::Black]))
        ),
        static_ability!(Filter::AttachedToBySource, Modifier::SetPT(4, 2)),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::AddKeyword(KeywordSet::FLYING.union(KeywordSet::DEATHTOUCH))
        ),
        static_ability!(Filter::AttachedToBySource, Modifier::Goaded),
        triggered!(
            Trigger::Dies(&Filter::This),
            &[Effect::ReturnToHand {
                target: TargetSpec::ThisObject
            }]
        )
    ],
);
