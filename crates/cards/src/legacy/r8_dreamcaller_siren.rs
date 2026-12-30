//! Dreamcaller Siren before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BLOCKER1: Filter = Filter::And(&[Filter::CREATURE, Filter::This]);

static CHECK2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::PIRATE),
    Filter::Another,
    Filter::ControlledByYou,
]);

card!(
    index = index::DREAMCALLER_SIREN,
    oracle_id = "8ed7791d-6d75-4cd7-9428-c731f623b241",
    scryfall_id = "548c92c8-1ae1-48b4-8cbe-aa18f59c1efb",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::FLASH.union(KeywordSet::FLYING),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Dreamcaller Siren",
        mana_cost = mana!("{2}{U}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SIREN, subtypes::creature::PIRATE],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::Not(&Filter::HasKeyword(KeywordSet::FLYING))
            ]),
            Modifier::CantBeBlockedBy(&BLOCKER1)
        ),
        triggered!(
            Trigger::ETB,
            &[Effect::TapTarget],
            targets = Some(TargetReq::up_to(TargetSpec::Object(&Filter::NONLAND), 2)),
            condition = Some(Condition::BattlefieldCount(&CHECK2, 1))
        ),
    ],
);
