//! Lightwheel Enhancements before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ENCHANT1: Filter = Filter::Or(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::artifact::VEHICLE),
]);

card!(
    index = index::LIGHTWHEEL_ENHANCEMENTS,
    oracle_id = "17fae94e-558f-449a-b30c-e3c37a068b79",
    scryfall_id = "9ab169c1-4e25-4a5d-8961-4f06298c3781",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Lightwheel Enhancements",
        mana_cost = mana!("{W}"),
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
        AbilityDef::StartYourEngines,
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPT(1, 1)
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::AddKeyword(KeywordSet::VIGILANCE)
        ),
        static_ability!(
            Filter::This,
            Modifier::CastSpellsFromGraveyard,
            zone = ZoneRef::Graveyard,
            condition = Some(Condition::MaxSpeed)
        ),
    ],
);
