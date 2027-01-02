//! Bonds of Faith as rules revision 9 holds it: a creature type names creatures
//! only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::BONDS_OF_FAITH,
    oracle_id = "79af045e-2c73-4003-8f62-b8611a225f08",
    scryfall_id = "cc5dbb93-63a2-478e-b874-1fdf3a03cbff",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Bonds of Faith",
        mana_cost = mana!("{1}{W}"),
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
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::AttachedToBySource,
                Filter::HasSubtype(subtypes::creature::HUMAN)
            ]),
            Modifier::ModifyPT(2, 2)
        ),
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::AttachedToBySource,
                Filter::Not(&Filter::HasSubtype(subtypes::creature::HUMAN))
            ]),
            Modifier::AddKeyword(KeywordSet::CANT_ATTACK.union(KeywordSet::CANT_BLOCK))
        ),
    ],
);
