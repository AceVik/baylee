//! Redemptor Dreadnought — {5} — Artifact Creature — Astartes Dreadnought
//! Oracle: Fallen Warrior — As an additional cost to cast this spell, you may exile a creature card from your graveyard.
//! Oracle: Trample
//! Oracle: Plasma Incinerator — Whenever this creature attacks, if a card is exiled with it, it gets +X/+X until end of turn, where X is the power of the exiled card.
//! Set: 40K #164 — Warhammer 40,000 Commander | Scryfall ID: 73b09833-c60b-4818-baa6-0bee7558c6f8 | Oracle ID: bcd48403-7c4b-4b57-8a28-4007b36fe4d7
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "The power of the exiled card."
const POWER: Amount = Amount::OfCardsInZone {
    what: CardsNumber::TotalPower,
    zone: ZoneSel::LinkedExile,
    filter: &Filter::Any,
};

card!(
    index = index::REDEMPTOR_DREADNOUGHT,
    oracle_id = "bcd48403-7c4b-4b57-8a28-4007b36fe4d7",
    scryfall_id = "73b09833-c60b-4818-baa6-0bee7558c6f8",
    keywords = KeywordSet::TRAMPLE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Redemptor Dreadnought",
        mana_cost = mana!("{5}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[
            subtypes::creature::ASTARTES,
            subtypes::creature::DREADNOUGHT
        ],
        power = Some(4),
        toughness = Some(4),
        optional_cost = Some(cost!(ExileFromGraveyard(&Filter::CREATURE))),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::PumpFilter {
            filter: &Filter::This,
            controlled_by: None,
            power: POWER,
            toughness: POWER,
            keywords: KeywordSet::EMPTY,
            duration: Duration::UntilEndOfTurn,
        }],
        condition = Some(Condition::AmountAtLeast(
            Amount::CountOf {
                filter: &Filter::Any,
                zone: ZoneSel::LinkedExile
            },
            1
        ))
    ),],
);
