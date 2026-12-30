//! The Black Arrow before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static REM_COND1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::DRAGON),
    Filter::IsRemembered,
]);

card!(
    index = index::THE_BLACK_ARROW,
    oracle_id = "cb2803ee-825b-420e-b404-c7c44f15ec15",
    scryfall_id = "ab181190-d53d-4972-8cd5-8e54b45f2276",
    keywords = KeywordSet::FLASH,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "The Black Arrow",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        equip!(cost!("{1}")),
        triggered!(
            Trigger::ETB,
            &[Effect::CaptureAffected {
                first: &[Effect::DealDamage {
                    amount: Amount::Fixed(1),
                    target: TargetSpec::AnyTarget
                }],
                then: &[Effect::ForEachRemembered {
                    filter: &REM_COND1,
                    effects: &[Effect::destroy_all(&Filter::IsRemembered)]
                }]
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyTarget))
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPT(1, 1)
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::AddKeyword(KeywordSet::REACH)
        ),
    ],
);
