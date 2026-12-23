//! Moonstone Harbinger as rules revision 5 holds it:
//! "whenever you gain or lose life" was one ability for each event,
//! each with a limit of its own. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static PUMP_ALL1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::BAT),
    Filter::ControlledByYou,
]);

card!(
    index = index::MOONSTONE_HARBINGER,
    oracle_id = "fcae4f9d-8f81-42f9-93a3-82a482851bdd",
    scryfall_id = "59e4aa8d-1d06-48db-b205-aa2f1392bbcb",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    keywords = KeywordSet::FLYING.union(KeywordSet::DEATHTOUCH),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Moonstone Harbinger",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::BAT, subtypes::creature::WARRIOR],
        power = Some(1),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::GainsLife(PlayerRel::You),
            &[Effect::PumpFilter {
                filter: &PUMP_ALL1,
                controlled_by: None,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::DEATHTOUCH,
                duration: Duration::UntilEndOfTurn
            }],
            once_per_turn = true,
            condition = Some(Condition::YourTurn)
        ),
        triggered!(
            Trigger::LosesLife(PlayerRel::You),
            &[Effect::PumpFilter {
                filter: &PUMP_ALL1,
                controlled_by: None,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::DEATHTOUCH,
                duration: Duration::UntilEndOfTurn
            }],
            once_per_turn = true,
            condition = Some(Condition::YourTurn)
        ),
    ],
);
