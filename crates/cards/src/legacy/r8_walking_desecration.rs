//! Walking Desecration before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::WALKING_DESECRATION,
    oracle_id = "dab6de91-29c1-4bbc-987f-b0e613999d7f",
    scryfall_id = "c39f3e91-571a-4990-b1e8-db2a5bac34af",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Walking Desecration",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ZOMBIE],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[activated!(
        cost!("{B}", TapSelf),
        &[
            Effect::ChooseCreatureType { exclude: None },
            Effect::continuous(
                &Filter::MatchesChosenTypeOfSource,
                Modifier::AttacksEachCombat,
                Duration::UntilEndOfTurn
            )
        ]
    ),],
);
