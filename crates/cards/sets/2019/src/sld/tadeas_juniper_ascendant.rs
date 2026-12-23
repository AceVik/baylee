//! Tadeas, Juniper Ascendant — {2}{G}{W} — Legendary Creature — Human Monk
//! Oracle: Reach
//! Oracle: Tadeas has hexproof unless it's attacking.
//! Oracle: Whenever a creature you control with reach attacks, untap it and it can't be blocked by creatures with greater power this combat.
//! Oracle: Whenever one or more creatures you control deal combat damage to a player, draw a card.
//! Set: SLX #16 — Universes Within | Scryfall ID: eb79f973-2384-4de4-81fb-14ba5a0e5556 | Oracle ID: b4b5b928-8b98-4f65-9f15-212859874fe4
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::TADEAS_JUNIPER_ASCENDANT,
    oracle_id = "b4b5b928-8b98-4f65-9f15-212859874fe4",
    scryfall_id = "eb79f973-2384-4de4-81fb-14ba5a0e5556",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::REACH,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Tadeas, Juniper Ascendant",
        mana_cost = mana!("{2}{G}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::MONK],
        power = Some(1),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[Filter::This, Filter::Not(&Filter::Attacking)]),
            Modifier::AddKeyword(KeywordSet::HEXPROOF)
        ),
        triggered!(
            Trigger::Attacks(&Filter::And(&[
                Filter::YOUR_CREATURE,
                Filter::HasKeyword(KeywordSet::REACH),
            ])),
            &[
                Effect::UntapAll {
                    filter: &Filter::Reference,
                },
                Effect::ModifyEvent {
                    modifier: Modifier::CantBeBlockedByGreaterPower,
                    duration: Duration::UntilEndOfCombat,
                },
            ]
        ),
        triggered!(
            Trigger::OneOrMoreDealCombatDamageToPlayer(&Filter::YOUR_CREATURE),
            &[Effect::draw(1)]
        ),
    ],
);
