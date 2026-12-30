//! Ichthyomorphosis before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ICHTHYOMORPHOSIS,
    oracle_id = "816e13c6-79d8-431f-a04e-15c423baf7b3",
    scryfall_id = "e4763b6c-6471-41bd-b3e4-785564bcf06f",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Ichthyomorphosis",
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
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::BecomeType {
                types: TypeSet::CREATURE,
                subtype: subtypes::creature::FISH
            }
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::SetPT(0, 1)
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::SetColor(ColorSet::from_slice(&[Color::Blue]))
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::LoseAllAbilities
        ),
    ],
);
