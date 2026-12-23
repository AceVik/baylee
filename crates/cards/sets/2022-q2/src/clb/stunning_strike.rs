//! Stunning Strike — {2}{U} — Enchantment — Aura
//! Oracle: Flash
//! Oracle: Enchant creature
//! Oracle: When this Aura enters, tap enchanted creature and remove it from combat.
//! Oracle: As long as enchanted creature isn't legendary, it doesn't untap during its controller's untap step.
//! Set: CLB #97 — Commander Legends: Battle for Baldur's Gate | Scryfall ID: 582dffab-2851-4498-ad69-c4d072617f32 | Oracle ID: 139574fd-c61b-4615-9200-59f2c65f5703
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static NONLEGENDARY_HOST: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::AttachedToBySource,
    Filter::Not(&Filter::HasSupertype(SupertypeSet::LEGENDARY)),
]);

card!(
    index = index::STUNNING_STRIKE,
    oracle_id = "139574fd-c61b-4615-9200-59f2c65f5703",
    scryfall_id = "582dffab-2851-4498-ad69-c4d072617f32",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::FLASH,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Stunning Strike",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::CREATURE)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        triggered!(
            Trigger::ETB,
            &[
                Effect::TapAll {
                    filter: &Filter::AttachedToBySource
                },
                Effect::RepeatEachObject {
                    zone: ZoneSel::Battlefield,
                    filter: &Filter::AttachedToBySource,
                    only_found: false,
                    then: &[Effect::RemoveEventObjectFromCombat { unblock: false }]
                }
            ]
        ),
        static_ability!(NONLEGENDARY_HOST, Modifier::DoesNotUntap),
    ],
);
