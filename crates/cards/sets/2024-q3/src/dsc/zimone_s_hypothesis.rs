//! Zimone's Hypothesis — {3}{U}{U} — Instant
//! Oracle: You may put a +1/+1 counter on a creature. Then choose odd or even. Return each creature with power of the chosen quality to its owner's hand. (Zero is even.)
//! Set: SOC #206 — Secrets of Strixhaven Commander | Scryfall ID: f91afbaf-e035-47cd-b493-0d5817fefa76 | Oracle ID: ae27fa09-ab73-44b4-8e86-44d626ec221d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static ODD: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Is(Trait::PowerParity { odd: true }),
]);
static EVEN: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Is(Trait::PowerParity { odd: false }),
]);

card!(
    index = index::ZIMONE_S_HYPOTHESIS,
    oracle_id = "ae27fa09-ab73-44b4-8e86-44d626ec221d",
    scryfall_id = "f91afbaf-e035-47cd-b493-0d5817fefa76",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Zimone's Hypothesis",
        mana_cost = mana!("{3}{U}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(&[
        Effect::ChooseCardEx {
            chooser: PlayerRel::You,
            zone: ChooseZone::Battlefield,
            filter: &Filter::CREATURE,
            min: 0,
            max: Amount::Fixed(1),
            reveal_chosen: false,
            movement: ChooseMove::None,
            not_chosen_movement: ChooseMove::None,
            then: &[Effect::AddCounterFilter {
                filter: &Filter::Reference,
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }],
            for_unchosen: &[]
        },
        Effect::ChooseOne {
            choices: &[
                Effect::ReturnAllToHand {
                    filter: &ODD,
                    opponents_only: false
                },
                Effect::ReturnAllToHand {
                    filter: &EVEN,
                    opponents_only: false
                }
            ]
        }
    ]),],
);
