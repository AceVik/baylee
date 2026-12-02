//! Saheeli, Filigree Master — {2}{U}{R} — Legendary Planeswalker — Saheeli
//! Oracle: +1: Scry 1. You may tap an untapped artifact you control. If you do, draw a card.
//! Oracle: −2: Create two 1/1 colorless Thopter artifact creature tokens with flying. They gain haste until end of turn.
//! Oracle: −4: You get an emblem with "Artifact creatures you control get +1/+1" and "Artifact spells you cast cost {1} less to cast."
//! Set: BRO #219 — The Brothers' War | Scryfall ID: a3657562-323c-40d0-a261-d029ed549695 | Oracle ID: 68cf7415-b434-4284-89b4-c7d44a003eb8
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SAHEELI_FILIGREE_MASTER,
    oracle_id = "68cf7415-b434-4284-89b4-c7d44a003eb8",
    scryfall_id = "a3657562-323c-40d0-a261-d029ed549695",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Saheeli, Filigree Master",
        mana_cost = mana!("{2}{U}{R}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::SAHEELI],
        loyalty = Some(3),
    ),],
    abilities = &[
        loyalty!(
            1,
            &[
                Effect::scry(1),
                Effect::PlayerMayPayCostThen {
                    player: PlayerRel::You,
                    cost: &CostPart::TapOther(&Filter::YOUR_ARTIFACT),
                    effect: &Effect::draw(1)
                }
            ]
        ),
        loyalty!(
            -2,
            &[Effect::CreateTokenModified {
                token: &generated_tokens::THOPTER_ARTIFACT_1_1_FLYING,
                amount: Amount::Fixed(2),
                tapped: false,
                haste: true
            }]
        ),
        loyalty!(
            -4,
            &[Effect::CreateEmblem {
                abilities: &[
                    static_ability!(
                        Filter::And(&[Filter::CREATURE, Filter::YOUR_ARTIFACT]),
                        Modifier::ModifyPT(1, 1)
                    ),
                    static_ability!(Filter::YOUR_ARTIFACT, Modifier::SpellsCostLess(1))
                ]
            }]
        ),
    ],
);
