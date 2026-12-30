//! One with the Stars before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ENCHANT1: Filter = Filter::Or(&[Filter::CREATURE, Filter::ENCHANTMENT]);

card!(
    index = index::ONE_WITH_THE_STARS,
    oracle_id = "0ab43fc3-53ec-4686-873d-8dbeee2634f4",
    scryfall_id = "98b7070d-4b09-4390-aa21-1bc0aa2b629c",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "One with the Stars",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&ENCHANT1)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&ENCHANT1)))
        ),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::BecomeTypes {
                types: TypeSet::ENCHANTMENT,
                subtypes: &[]
            }
        ),
    ],
);
