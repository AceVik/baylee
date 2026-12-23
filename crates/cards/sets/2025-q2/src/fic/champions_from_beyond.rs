//! Champions from Beyond — {X}{W}{W} — Enchantment
//! Oracle: When this enchantment enters, create X 1/1 colorless Hero creature tokens.
//! Oracle: Light Party — Whenever you attack with four or more creatures, scry 2, then draw a card.
//! Oracle: Full Party — Whenever you attack with eight or more creatures, those creatures get +4/+4 until end of turn.
//! Set: FIC #11 — Final Fantasy Commander | Scryfall ID: d1031ce5-063f-4c38-a6a9-abc15d254dfc | Oracle ID: 57e4a1c0-4218-4a07-88e7-d6083884c2b6
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

card!(
    index = index::CHAMPIONS_FROM_BEYOND,
    oracle_id = "57e4a1c0-4218-4a07-88e7-d6083884c2b6",
    scryfall_id = "d1031ce5-063f-4c38-a6a9-abc15d254dfc",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Champions from Beyond",
        mana_cost = mana!("{X}{W}{W}"),
        types = TypeSet::ENCHANTMENT
    )],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::CreateTokenN {
                token: &generated_tokens::HERO_1_1,
                amount: Amount::X
            }]
        ),
        triggered!(
            Trigger::AttackWithAtLeast(4),
            &[
                Effect::Scry {
                    amount: Amount::Fixed(2)
                },
                Effect::draw(1)
            ]
        ),
        triggered!(
            Trigger::AttackWithThese {
                n: 8,
                filter: &Filter::CREATURE
            },
            &[Effect::RepeatEachObject {
                zone: ZoneSel::Battlefield,
                filter: &Filter::Any,
                only_found: true,
                then: &[Effect::PumpEventObject {
                    power: Amount::Fixed(4),
                    toughness: Amount::Fixed(4),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                }]
            }]
        )
    ],
);
