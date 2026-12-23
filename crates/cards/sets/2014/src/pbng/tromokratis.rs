//! Tromokratis — {5}{U}{U} — Legendary Creature — Kraken
//! Oracle: Tromokratis has hexproof unless it's attacking or blocking.
//! Oracle: Tromokratis can't be blocked unless all creatures defending player controls block it. (If any creature that player controls doesn't block this creature, it can't be blocked.)
//! Set: CMM #129 — Commander Masters | Scryfall ID: f40ad933-ddd9-4975-a222-21fe3305137c | Oracle ID: 9aa2f27b-4c00-44c1-8bc4-014350f05b6d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static NOT_IN_COMBAT: Filter = Filter::And(&[
    Filter::This,
    Filter::Not(&Filter::Attacking),
    Filter::Not(&Filter::Blocking),
]);

card!(
    index = index::TROMOKRATIS,
    oracle_id = "9aa2f27b-4c00-44c1-8bc4-014350f05b6d",
    scryfall_id = "f40ad933-ddd9-4975-a222-21fe3305137c",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Tromokratis",
        mana_cost = mana!("{5}{U}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::KRAKEN],
        power = Some(8),
        toughness = Some(8),
    ),],
    abilities = &[
        static_ability!(NOT_IN_COMBAT, Modifier::AddKeyword(KeywordSet::HEXPROOF)),
        static_ability!(
            Filter::This,
            Modifier::Rule(StaticRule::InCombat(CombatRule::BlockedByAllOrNone))
        ),
    ],
);
