//! Multiple Choice — {X}{U} — Sorcery
//! Oracle: If X is 1, scry 1, then draw a card.
//! Oracle: If X is 2, you may choose a player. They return a creature they control to its owner's hand.
//! Oracle: If X is 3, create a 4/4 blue and red Elemental creature token.
//! Oracle: If X is 4 or more, do all of the above.
//! Set: STX #48 — Strixhaven: School of Mages | Scryfall ID: 08c9890f-7081-42f6-89eb-35c83911b443 | Oracle ID: b4d23acf-ff1f-4a6a-9ede-2667a99e9665
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

static X_IS_FOUR_OR_MORE: Condition = Condition::XAtLeast(4);
static X_IS_ONE: Condition = Condition::All(&[
    Condition::XAtLeast(1),
    Condition::Not(&Condition::XAtLeast(2)),
]);
static X_IS_TWO: Condition = Condition::All(&[
    Condition::XAtLeast(2),
    Condition::Not(&Condition::XAtLeast(3)),
]);
static X_IS_THREE: Condition = Condition::All(&[
    Condition::XAtLeast(3),
    Condition::Not(&Condition::XAtLeast(4)),
]);

static THEIR_CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::ControlledByChooser]);

card!(
    index = index::MULTIPLE_CHOICE,
    oracle_id = "b4d23acf-ff1f-4a6a-9ede-2667a99e9665",
    scryfall_id = "08c9890f-7081-42f6-89eb-35c83911b443",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Multiple Choice",
        mana_cost = mana!("{X}{U}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::IfCondition {
            condition: Condition::Any(&[X_IS_ONE, X_IS_FOUR_OR_MORE]),
            then: &[
                Effect::Scry {
                    amount: Amount::Fixed(1)
                },
                Effect::draw(1)
            ],
            otherwise: &[]
        },
        Effect::IfCondition {
            condition: Condition::Any(&[X_IS_TWO, X_IS_FOUR_OR_MORE]),
            then: &[Effect::MayDo {
                effects: &[Effect::ChoosePlayerEx {
                    chooser: PlayerRel::You,
                    filter: PlayerFilter::Among(PlayerRel::EachPlayer),
                    random: false,
                    remember: false,
                    if_none: &[],
                    then: &[Effect::ChooseCard {
                        chooser: PlayerRel::Chosen,
                        zone: ChooseZone::Battlefield,
                        filter: &THEIR_CREATURE,
                        min: 1,
                        max: Amount::Fixed(1),
                        movement: ChooseMove::Hand,
                        then: &[]
                    }]
                }]
            }],
            otherwise: &[]
        },
        Effect::IfCondition {
            condition: Condition::Any(&[X_IS_THREE, X_IS_FOUR_OR_MORE]),
            then: &[Effect::CreateToken {
                token: &generated_tokens::ELEMENTAL_4_4_BLUE_RED
            }],
            otherwise: &[]
        },
    ]),],
);
