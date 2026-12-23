//! Alania, Divergent Storm — {3}{U}{R} — Legendary Creature — Otter Wizard
//! Oracle: Whenever you cast a spell, if it's the first instant spell, the first sorcery spell, or the first Otter spell other than Alania you've cast this turn, you may have target opponent draw a card. If you do, copy that spell. You may choose new targets for the copy.
//! Set: BLB #204 — Bloomburrow | Scryfall ID: 436d6a84-4cea-4ca7-94aa-9d08280652af | Oracle ID: 63d50d5e-56de-44c4-b906-b2a21a56e3f3
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static OTHER_OTTER: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::OTTER),
    Filter::Another,
]);

static FIRST_OF_ITS_KIND: Filter = Filter::And(&[
    Filter::ControlledByYou,
    Filter::Or(&[
        Filter::And(&[
            Filter::INSTANT,
            Filter::FirstMatchingSpellThisTurn(&Filter::INSTANT),
        ]),
        Filter::And(&[
            Filter::SORCERY,
            Filter::FirstMatchingSpellThisTurn(&Filter::SORCERY),
        ]),
        Filter::And(&[
            Filter::HasSubtype(subtypes::creature::OTTER),
            Filter::Another,
            Filter::FirstMatchingSpellThisTurn(&OTHER_OTTER),
        ]),
    ]),
]);

card!(
    index = index::ALANIA_DIVERGENT_STORM,
    oracle_id = "63d50d5e-56de-44c4-b906-b2a21a56e3f3",
    scryfall_id = "436d6a84-4cea-4ca7-94aa-9d08280652af",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Alania, Divergent Storm",
        mana_cost = mana!("{3}{U}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::OTTER, subtypes::creature::WIZARD],
        power = Some(3),
        toughness = Some(5),
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&FIRST_OF_ITS_KIND),
        &[Effect::MayDo {
            effects: &[
                Effect::DrawCardsFor {
                    amount: Amount::Fixed(1),
                    who: PlayerRel::Chosen
                },
                Effect::CopyEventSpellOrAbility
            ]
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    ),],
);
