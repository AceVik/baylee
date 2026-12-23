//! Ranger-Captain of Eos as rules revision 5 holds it: it searches without
//! asking whether to, and a search declined still counts as one. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::RANGER_CAPTAIN_OF_EOS,
    oracle_id = "cada3481-cc2b-4412-b9b5-0436af53aad2",
    scryfall_id = "af3928b4-813a-4120-8799-de34235d60ac",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Ranger-Captain of Eos",
        mana_cost = mana!("{1}{W}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::SOLDIER,
            subtypes::creature::RANGER
        ],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::SearchLibrary {
                filter: &Filter::And(&[Filter::CREATURE, Filter::CmcAtMost(1)]),
                finds: &[Find::HAND],
                optional: true,
            }]
        ),
        // "Your opponents can't cast noncreature spells this turn": the
        // filter is what separates this from Silence, which carries
        // `Filter::Any`.
        activated!(
            cost!(SacrificeSelf),
            &[Effect::continuous(
                &Filter::This,
                Modifier::OpponentsCantCast(&Filter::NONCREATURE),
                Duration::UntilEndOfTurn,
            )]
        ),
    ],
);
