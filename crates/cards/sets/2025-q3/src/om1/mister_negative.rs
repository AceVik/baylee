//! Mister Negative — {5}{W}{B} — Legendary Creature — Human Villain
//! Oracle: Vigilance, lifelink
//! Oracle: Darkforce Inversion — When Mister Negative enters, you may exchange life totals with target opponent. If you lost life this way, draw that many cards.
//! Set: SPM #135 — Marvel's Spider-Man | Scryfall ID: 2c9cb13d-55ff-4e26-aa49-755f8bcebc11 | Oracle ID: c8da3262-826d-4ea8-bb22-06374bebefe5
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MISTER_NEGATIVE,
    oracle_id = "c8da3262-826d-4ea8-bb22-06374bebefe5",
    scryfall_id = "2c9cb13d-55ff-4e26-aa49-755f8bcebc11",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Black]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::VIGILANCE.union(KeywordSet::LIFELINK),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Mister Negative",
        mana_cost = mana!("{5}{W}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::VILLAIN],
        power = Some(5),
        toughness = Some(5)
    )],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::MayDo {
            effects: &[
                Effect::ExchangeLifeTotals {
                    with: PlayerRel::Chosen
                },
                Effect::DrawCards {
                    amount: Amount::ThisWayBy {
                        what: ThisWay::LifeLost,
                        who: PlayerRel::You
                    }
                }
            ]
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    )],
);
