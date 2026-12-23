//! Griffin Rider as rules revision 5 holds it: it takes in objects with the
//! type that are no creatures. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::GRIFFIN),
    Filter::ControlledByYou,
]);

card!(
    index = index::GRIFFIN_RIDER,
    oracle_id = "af8aa11b-34be-42a3-a8a2-3cad38f29f66",
    scryfall_id = "3f1a5517-e442-4fbc-b8c3-fea28e5e44d2",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Griffin Rider",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::KNIGHT],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::ModifyPT(3, 3),
            condition = Some(Condition::ControlCount(&CHECK1, 1))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::FLYING),
            condition = Some(Condition::ControlCount(&CHECK1, 1))
        ),
    ],
);
