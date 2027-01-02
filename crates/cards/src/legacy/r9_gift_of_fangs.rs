//! Gift of Fangs as rules revision 9 holds it: a creature type names creatures
//! only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::GIFT_OF_FANGS,
    oracle_id = "901f0a8f-7462-4970-8d21-265c8c0188e6",
    scryfall_id = "ee9cb082-a74d-448e-a37b-d0c30601e6af",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Gift of Fangs",
        mana_cost = mana!("{B}"),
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
                Filter::HasSubtype(subtypes::creature::VAMPIRE)
            ]),
            Modifier::ModifyPT(2, 2)
        ),
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::AttachedToBySource,
                Filter::Not(&Filter::HasSubtype(subtypes::creature::VAMPIRE))
            ]),
            Modifier::ModifyPT(-2, -2)
        ),
    ],
);
