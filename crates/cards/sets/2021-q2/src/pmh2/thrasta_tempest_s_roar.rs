//! Thrasta, Tempest's Roar — {10}{G}{G} — Legendary Creature — Dinosaur
//! Oracle: This spell costs {3} less to cast for each other spell cast this turn.
//! Oracle: Trample, haste
//! Oracle: Trample over planeswalkers (This creature can deal excess combat damage to the controller of the planeswalker it's attacking.)
//! Oracle: Thrasta has hexproof as long as it entered this turn.
//! Set: MH2 #178 — Modern Horizons 2 | Scryfall ID: 6172da14-9a87-4cf9-aff5-aca3470a67ef | Oracle ID: 19d258fb-4cda-4cbb-b07a-8b4670488867
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::THRASTA_TEMPEST_S_ROAR,
    oracle_id = "19d258fb-4cda-4cbb-b07a-8b4670488867",
    scryfall_id = "6172da14-9a87-4cf9-aff5-aca3470a67ef",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    keywords = KeywordSet::TRAMPLE.union(KeywordSet::HASTE),
    faces = &[face!(
        name = "Thrasta, Tempest's Roar",
        mana_cost = mana!("{10}{G}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::DINOSAUR],
        power = Some(7),
        toughness = Some(7),
        cost_reduction = Some(CostReduction::PerCount {
            amount: Amount::SpellsCastThisTurn(PlayerRel::EachPlayer),
            each: 3,
        }),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::Rule(StaticRule::InCombat(CombatRule::TramplesOverPlaneswalkers))
        ),
        static_ability!(
            Filter::And(&[Filter::This, Filter::EnteredThisTurn]),
            Modifier::AddKeyword(KeywordSet::HEXPROOF)
        ),
    ],
);
