//! Jurin, Leading the Charge — {4}{R}{R} — Legendary Creature — Human Barbarian
//! Oracle: Haste
//! Oracle: Jurin must be blocked if able.
//! Oracle: Whenever Jurin attacks, each creature you control attacking a player gets +1/+0 until end of turn for each creature that player controls.
//! Set: SLX #27 — Universes Within | Scryfall ID: 867b4e3d-e175-4d6b-868a-87b3d6f61b07 | Oracle ID: de384867-8bb4-4edf-b542-970538718fdd
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::JURIN_LEADING_THE_CHARGE,
    oracle_id = "de384867-8bb4-4edf-b542-970538718fdd",
    scryfall_id = "867b4e3d-e175-4d6b-868a-87b3d6f61b07",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::HASTE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Jurin, Leading the Charge",
        mana_cost = mana!("{4}{R}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::BARBARIAN],
        power = Some(4),
        toughness = Some(6),
    ),],
    abilities = &[
        static_ability!(Filter::This, Modifier::MustBeBlockedByAtLeastIfAble(1)),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::ForEachPlayer {
                players: PlayerRel::EachOpponent,
                effects: &[Effect::CaptureMatching {
                    filter: &Filter::And(&[
                        Filter::YOUR_CREATURE,
                        Filter::AttackingPlayer(PlayerRel::EventPlayer),
                    ]),
                    then: &[Effect::PumpFilter {
                        filter: &Filter::IsRemembered,
                        controlled_by: None,
                        power: Amount::ControlledCount {
                            who: PlayerRel::EventPlayer,
                            filter: &Filter::CREATURE,
                        },
                        toughness: Amount::Fixed(0),
                        keywords: KeywordSet::EMPTY,
                        duration: Duration::UntilEndOfTurn,
                    }],
                }],
            }]
        ),
    ],
);
