//! Struggle for Project Purity — {3}{U} — Enchantment
//! Oracle: As this enchantment enters, choose Brotherhood or Enclave.
//! Oracle: • Brotherhood — At the beginning of your upkeep, each opponent draws a card. You draw a card for each card drawn this way.
//! Oracle: • Enclave — Whenever a player attacks you with one or more creatures, that player gets twice that many rad counters.
//! Set: PIP #39 — Fallout | Scryfall ID: 04c60155-9337-4ea2-b9a2-5b72d96743ff | Oracle ID: 5958e9e3-9457-48e1-afc1-a5c89e3b0ed0
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::STRUGGLE_FOR_PROJECT_PURITY,
    oracle_id = "5958e9e3-9457-48e1-afc1-a5c89e3b0ed0",
    scryfall_id = "04c60155-9337-4ea2-b9a2-5b72d96743ff",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Struggle for Project Purity",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::ENCHANTMENT,
        enter_modifiers = &[EnterModifier::ChooseMode(&["Brotherhood", "Enclave"])],
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[
                Effect::DrawCardsFor {
                    amount: Amount::Fixed(1),
                    who: PlayerRel::EachOpponent
                },
                Effect::DrawCards {
                    amount: Amount::ThisWay(ThisWay::Drawn)
                }
            ],
            condition = Some(Condition::ChosenMode(0))
        ),
        triggered!(
            Trigger::PlayerAttacked(PlayerRel::You),
            &[Effect::Rad {
                who: PlayerRel::EventPlayer,
                amount: Amount::Times {
                    base: &Amount::EventAmount,
                    factor: 2
                }
            }],
            condition = Some(Condition::ChosenMode(1))
        ),
    ],
);
