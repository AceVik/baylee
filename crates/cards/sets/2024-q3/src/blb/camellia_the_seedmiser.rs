//! Camellia, the Seedmiser — {1}{B}{G} — Legendary Creature — Squirrel Warlock
//! Oracle: Menace
//! Oracle: Other Squirrels you control have menace.
//! Oracle: Whenever you sacrifice one or more Foods, create a 1/1 green Squirrel creature token.
//! Oracle: {2}, Forage: Put a +1/+1 counter on each other Squirrel you control. (To forage, exile three cards from your graveyard or sacrifice a Food.)
//! Set: BLB #207 — Bloomburrow | Scryfall ID: 2c16eaec-924c-42f6-9fea-07edd7ed93b9 | Oracle ID: 312c7a7b-2084-42b0-9b13-0a6d3e43a73d
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static OTHER_SQUIRRELS: Filter = Filter::And(&[
    Filter::Another,
    Filter::ControlledByYou,
    Filter::HasSubtype(subtypes::creature::SQUIRREL),
]);

card!(
    index = index::CAMELLIA_THE_SEEDMISER,
    oracle_id = "312c7a7b-2084-42b0-9b13-0a6d3e43a73d",
    scryfall_id = "2c16eaec-924c-42f6-9fea-07edd7ed93b9",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::MENACE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Camellia, the Seedmiser",
        mana_cost = mana!("{1}{B}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::SQUIRREL, subtypes::creature::WARLOCK],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(OTHER_SQUIRRELS, Modifier::AddKeyword(KeywordSet::MENACE)),
        triggered!(
            Trigger::AtOnce {
                what: AtOnce::Sacrificed(PlayerRel::You),
                filter: &Filter::HasSubtype(subtypes::artifact::FOOD)
            },
            &[Effect::CreateToken {
                token: &generated_tokens::SQUIRREL_1_1_GREEN
            }]
        ),
        activated!(
            cost!("{2}", Forage),
            &[Effect::AddCounterFilter {
                filter: &OTHER_SQUIRRELS,
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }]
        ),
    ],
);
