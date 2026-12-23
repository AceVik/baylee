//! Green Sun's Twilight — {X}{G} — Sorcery
//! Oracle: Reveal the top X plus one cards of your library. Choose a creature card and/or a land card from among them. Put those cards into your hand and the rest on the bottom of your library in a random order. If X is 5 or more, instead put the chosen cards onto the battlefield or into your hand and the rest on the bottom of your library in a random order.
//! Set: ONE #169 — Phyrexia: All Will Be One | Scryfall ID: 184c985d-cb70-41a7-9f66-3506708b7e26 | Oracle ID: 0221330a-3e7a-40aa-9c78-85c88a4c1a53
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::GREEN_SUN_S_TWILIGHT,
    oracle_id = "0221330a-3e7a-40aa-9c78-85c88a4c1a53",
    scryfall_id = "184c985d-cb70-41a7-9f66-3506708b7e26",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Green Sun's Twilight",
        mana_cost = mana!("{X}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[Effect::IfCondition {
        condition: Condition::AmountAtLeast(Amount::X, 5),
        then: &[Effect::CaptureAffected {
            first: &[Effect::PickEach {
                from: PickFrom::RevealedTop(Amount::Sum {
                    left: &Amount::X,
                    right: &Amount::Fixed(1)
                }),
                picks: &[
                    CardPick {
                        filter: &Filter::CREATURE,
                        to: ChooseMove::None
                    },
                    CardPick {
                        filter: &Filter::LAND,
                        to: ChooseMove::None
                    }
                ],
                rest: ChooseMove::BottomOfLibraryRandom
            }],
            then: &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Remembered,
                filter: &Filter::Any,
                min: 0,
                max: Amount::RememberedCount,
                reveal_chosen: false,
                movement: ChooseMove::Battlefield { tapped: false },
                not_chosen_movement: ChooseMove::Hand,
                then: &[],
                for_unchosen: &[]
            }]
        }],
        otherwise: &[Effect::PickEach {
            from: PickFrom::RevealedTop(Amount::Sum {
                left: &Amount::X,
                right: &Amount::Fixed(1)
            }),
            picks: &[
                CardPick {
                    filter: &Filter::CREATURE,
                    to: ChooseMove::Hand
                },
                CardPick {
                    filter: &Filter::LAND,
                    to: ChooseMove::Hand
                }
            ],
            rest: ChooseMove::BottomOfLibraryRandom
        }]
    }]),],
);
