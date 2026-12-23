//! Sigarda, Champion of Light as rules revision 5 holds it: the rest went to
//! the bottom in the player's order. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static DIG1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::HUMAN),
]);

card!(
    index = index::SIGARDA_CHAMPION_OF_LIGHT,
    oracle_id = "24919141-82d2-42ad-963c-e53511a868b3",
    scryfall_id = "5c6cf357-c231-4512-aa9a-ab4a60007136",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING.union(KeywordSet::TRAMPLE),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Sigarda, Champion of Light",
        mana_cost = mana!("{1}{G}{W}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ANGEL],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::HUMAN),
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(1, 1)
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::LookAtTopFind {
                found: Find::HAND,
                count: 5,
                filter: &DIG1,
                random: false
            }],
            condition = Some(Condition::AmountAtLeast(
                Amount::DistinctPowersAmong(&Filter::YOUR_CREATURE),
                3
            ))
        ),
    ],
);
