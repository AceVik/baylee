//! Steel Hellkite — {6} — Artifact Creature — Dragon
//! Oracle: Flying
//! Oracle: {2}: This creature gets +1/+0 until end of turn.
//! Oracle: {X}: Destroy each nonland permanent with mana value X whose controller was dealt combat damage by this creature this turn. Activate only once each turn.
//! Set: TDC #327 — Tarkir: Dragonstorm Commander | Scryfall ID: 548cbc66-d915-4b94-86da-4c909a1ce645 | Oracle ID: 6e64f1e0-ddd6-4ee7-8797-086e234b02e8
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static THEIRS: Filter = Filter::And(&[
    Filter::NONLAND,
    Filter::ControllerIs(DefenderIs::DealtCombatDamageBySourceThisTurn),
]);

card!(
    index = index::STEEL_HELLKITE,
    oracle_id = "6e64f1e0-ddd6-4ee7-8797-086e234b02e8",
    scryfall_id = "548cbc66-d915-4b94-86da-4c909a1ce645",
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLYING,
    faces = &[face!(
        name = "Steel Hellkite",
        mana_cost = mana!("{6}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::DRAGON],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[
        activated!(
            cost!("{2}"),
            &[Effect::PumpFilter {
                filter: &Filter::This,
                controlled_by: None,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }]
        ),
        activated!(
            cost!("{X}"),
            &[Effect::DestroyAllWithManaValue {
                filter: &THEIRS,
                value: Amount::X
            }],
            limit = ActivationLimit::PerTurn(1)
        ),
    ],
);
