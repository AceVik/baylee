//! Elspeth Conquers Death — {3}{W}{W} — Enchantment — Saga
//! Oracle: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! Oracle: I — Exile target permanent an opponent controls with mana value 3 or greater.
//! Oracle: II — Noncreature spells your opponents cast cost {2} more to cast until your next turn.
//! Oracle: III — Return target creature or planeswalker card from your graveyard to the battlefield. Put a +1/+1 counter or a loyalty counter on it.
//! Set: THB #13 — Theros Beyond Death | Scryfall ID: ea20208b-1939-4c69-8cfd-c0a42f9dc427 | Oracle ID: 40c88392-2aa7-4e12-86a4-8d680219e670
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BIG_OPPOSING_PERMANENT: Filter =
    Filter::And(&[Filter::ControlledByOpponent, Filter::CmcAtLeast(3)]);

static OPPOSING_NONCREATURE: Filter =
    Filter::And(&[Filter::NONCREATURE, Filter::ControlledByOpponent]);

card!(
    index = index::ELSPETH_CONQUERS_DEATH,
    oracle_id = "40c88392-2aa7-4e12-86a4-8d680219e670",
    scryfall_id = "ea20208b-1939-4c69-8cfd-c0a42f9dc427",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Elspeth Conquers Death",
        mana_cost = mana!("{3}{W}{W}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::SAGA],
    ),],
    abilities = &[
        chapter!(
            1,
            &[Effect::exile(TargetSpec::Object(&BIG_OPPOSING_PERMANENT))],
            targets = Some(TargetReq::one(TargetSpec::Object(&BIG_OPPOSING_PERMANENT)))
        ),
        chapter!(
            2,
            &[Effect::continuous(
                &OPPOSING_NONCREATURE,
                Modifier::SpellsCostMore(2),
                Duration::UntilYourNextTurn
            )]
        ),
        chapter!(
            3,
            &[
                Effect::GraveyardToBattlefield {
                    target: TargetSpec::CardInGraveyard(
                        &Filter::CREATURE_OR_PLANESWALKER,
                        PlayerRel::You
                    ),
                    owner_control: false,
                    counters: None
                },
                Effect::PutCounterChoice {
                    target: TargetSpec::Object(&Filter::CREATURE_OR_PLANESWALKER),
                    choices: &[CounterKind::P1P1, CounterKind::Loyalty],
                    amount: Amount::Fixed(1)
                },
            ],
            targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
                &Filter::CREATURE_OR_PLANESWALKER,
                PlayerRel::You
            )))
        ),
    ],
);
