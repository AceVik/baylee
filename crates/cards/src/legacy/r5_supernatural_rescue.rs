//! Supernatural Rescue as rules revision 5 holds it: it could enchant an
//! opponent's creature. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::SPIRIT),
    Filter::ControlledByYou,
]);

static TARGET2: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::ControlledByYou)]);

card!(
    index = index::SUPERNATURAL_RESCUE,
    oracle_id = "a77510ef-baf0-4cc5-b659-6aaaed0b02f4",
    scryfall_id = "960ca69c-916d-4af3-82a4-5f6fb614d6a4",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Supernatural Rescue",
        mana_cost = mana!("{3}{W}"),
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
            Filter::This,
            Modifier::AddKeyword(KeywordSet::FLASH),
            zone = ZoneRef::NotBattlefield,
            condition = Some(Condition::ControlCount(&CHECK1, 1))
        ),
        triggered!(
            Trigger::SpellCast(&Filter::This),
            &[Effect::TapTarget],
            targets = Some(TargetReq::up_to(TargetSpec::Object(&TARGET2), 2))
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPT(1, 2)
        ),
    ],
);
