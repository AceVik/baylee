//! Wave of Rats — {3}{B} — Creature — Rat
//! Oracle: Trample
//! Oracle: When this creature dies, if it dealt combat damage to a player this turn, return it to the battlefield under its owner's control.
//! Oracle: Blitz {4}{B} (If you cast this spell for its blitz cost, it gains haste and "When this creature dies, draw a card." Sacrifice it at the beginning of the next end step.)
//! Set: NCC #41 — New Capenna Commander | Scryfall ID: 154dc126-67ca-4759-a424-37f0eb52e1fa | Oracle ID: ccb0f59b-7947-4563-9e16-5d23246f4232
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static IT_HIT: Filter = Filter::Did(
    Deed::DealtCombatDamageTo(PlayerRel::EachPlayer),
    Since::ThisTurn,
);

card!(
    index = index::WAVE_OF_RATS,
    oracle_id = "ccb0f59b-7947-4563-9e16-5d23246f4232",
    scryfall_id = "154dc126-67ca-4759-a424-37f0eb52e1fa",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::TRAMPLE,
    faces = &[face!(
        name = "Wave of Rats",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::RAT],
        power = Some(4),
        toughness = Some(2),
        blitz = Some(cost!("{4}{B}")),
    ),],
    abilities = &[triggered!(
        Trigger::Dies(&Filter::This),
        &[Effect::GraveyardToBattlefieldModified {
            target: TargetSpec::EventObject,
            owner_control: true,
            tapped: false,
            counters: None,
            modifiers: &[]
        }],
        condition = Some(Condition::ObjectMatches {
            what: &TargetSpec::EventObject,
            filter: &IT_HIT
        })
    ),],
);
