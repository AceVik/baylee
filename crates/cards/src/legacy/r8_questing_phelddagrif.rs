//! Questing Phelddagrif as rules revision 8 holds it: All opponents get the
//! Hippo token. Fixed in revision 9 (`COMPAT(rules_revision 9)`). A verbatim
//! copy of the definition from before the fix, so a record from before it
//! replays with the hashes it holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::QUESTING_PHELDDAGRIF,
    oracle_id = "97f3afdb-dcee-44da-b210-c8d20030baff",
    scryfall_id = "cea4cfef-6736-42a5-9f3e-10de8d0cd8d3",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Blue, Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Questing Phelddagrif",
        mana_cost = mana!("{1}{G}{W}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::PHELDDAGRIF],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        activated!(
            cost!("{G}"),
            &[
                Effect::PumpFilter {
                    filter: &Filter::This,
                    controlled_by: None,
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                },
                Effect::CreateTokensFor {
                    player: PlayerRel::Opponent,
                    token: &generated_tokens::HIPPO_1_1_GREEN,
                    amount: Amount::Fixed(1)
                }
            ],
            target = Some(TargetSpec::AnyOpponent)
        ),
        activated!(
            cost!("{W}"),
            &[
                Effect::continuous(
                    &Filter::This,
                    Modifier::ProtectionFrom(&Filter::HasColor(ColorSet::from_slice(&[
                        Color::Black
                    ]))),
                    Duration::UntilEndOfTurn
                ),
                Effect::continuous(
                    &Filter::This,
                    Modifier::ProtectionFrom(&Filter::HasColor(ColorSet::from_slice(&[
                        Color::Red
                    ]))),
                    Duration::UntilEndOfTurn
                ),
                Effect::GainLifeFor {
                    amount: Amount::Fixed(2),
                    who: PlayerRel::Chosen
                }
            ],
            target = Some(TargetSpec::AnyOpponent)
        ),
        activated!(
            cost!("{U}"),
            &[
                Effect::PumpFilter {
                    filter: &Filter::This,
                    controlled_by: None,
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::FLYING,
                    duration: Duration::UntilEndOfTurn
                },
                Effect::MayDoFor {
                    player: PlayerRel::Chosen,
                    effects: &[Effect::DrawCardsFor {
                        amount: Amount::Fixed(1),
                        who: PlayerRel::Chosen
                    }]
                }
            ],
            target = Some(TargetSpec::AnyOpponent)
        ),
    ],
);
