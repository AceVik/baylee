//! Weight of Conscience before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COST1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::SharesCreatureTypeWith(&Filter::This),
    Filter::ControlledByYou,
]);

card!(
    index = index::WEIGHT_OF_CONSCIENCE,
    oracle_id = "42989c6d-75d9-4ddd-bb9f-f18c0eb005fe",
    scryfall_id = "396c8c41-70b4-4189-9160-8b7367a817a2",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Weight of Conscience",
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
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::AddKeyword(KeywordSet::CANT_ATTACK)
        ),
        activated!(
            cost!(TapN {
                filter: &COST1,
                count: 2
            }),
            &[Effect::ExileAll {
                filter: &Filter::AttachedToBySource,
                linked: false
            }]
        ),
    ],
);
