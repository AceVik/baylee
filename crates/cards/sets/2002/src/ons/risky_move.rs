//! Risky Move — {3}{R}{R}{R} — Enchantment
//! Oracle: At the beginning of each player's upkeep, that player gains control of this enchantment.
//! Oracle: When you gain control of this enchantment from another player, choose a creature you control and an opponent. Flip a coin. If you lose the flip, that opponent gains control of that creature.
//! Set: ONS #223 — Onslaught | Scryfall ID: 0b09315c-d6ff-4fdb-8774-c6402b45e959 | Oracle ID: 1a4c03ab-519a-4840-893a-769dfc5cf161
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::RISKY_MOVE,
    oracle_id = "1a4c03ab-519a-4840-893a-769dfc5cf161",
    scryfall_id = "0b09315c-d6ff-4fdb-8774-c6402b45e959",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Risky Move",
        mana_cost = mana!("{3}{R}{R}{R}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::EachPlayer
            },
            &[Effect::ChangeController {
                new_controller: PlayerRel::ActivePlayer
            }]
        ),
        triggered!(
            Trigger::GainsControl {
                who: PlayerRel::You,
                filter: &Filter::This
            },
            &[Effect::CaptureAffected {
                first: &[Effect::ChooseCard {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Battlefield,
                    filter: &Filter::YOUR_CREATURE,
                    min: 1,
                    max: Amount::Fixed(1),
                    movement: ChooseMove::None,
                    then: &[]
                }],
                then: &[
                    Effect::ChoosePlayerFrom {
                        among: PlayerRel::EachOpponent
                    },
                    Effect::FlipCoin {
                        won: &[],
                        lost: &[Effect::GainControlAllEx {
                            filter: &Filter::IsRemembered,
                            to: PlayerRel::Chosen,
                            duration: Duration::Indefinitely,
                            untap: false,
                            haste_until_eot: false
                        }]
                    },
                ]
            }]
        ),
    ],
);
