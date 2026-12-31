//! Simian Sling before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::Or(&[
    Filter::This,
    Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
]);

card!(
    index = index::SIMIAN_SLING,
    oracle_id = "e49c4d9a-6413-440f-ba5b-396fea6c03d9",
    scryfall_id = "37a00f95-d563-4d51-a5f2-af139261921a",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Simian Sling",
        mana_cost = mana!("{R}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::artifact::EQUIPMENT, subtypes::creature::MONKEY],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::RemoveType(TypeSet::CREATURE),
            condition = Some(Condition::SourceMatches(&Filter::IsAttached))
        ),
        activated!(
            cost!("{2}"),
            &[Effect::ReconfigureAttach],
            target = Some(TargetSpec::Object(&Filter::ANOTHER_CREATURE_YOU_CONTROL)),
            timing = ActivationTiming::SorcerySpeed
        ),
        activated!(
            cost!("{2}"),
            &[Effect::DetachSource],
            timing = ActivationTiming::SorcerySpeed,
            condition = Some(Condition::SourceMatches(&Filter::IsAttached))
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPT(1, 1)
        ),
        triggered!(
            Trigger::ControlledBecomesBlocked(&TRIGGER1),
            &[Effect::DealDamage {
                amount: Amount::Fixed(1),
                target: TargetSpec::Player(PlayerRel::DefendingPlayer)
            }]
        ),
    ],
);
