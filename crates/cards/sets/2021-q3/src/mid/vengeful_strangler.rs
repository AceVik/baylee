//! Vengeful Strangler // Strangling Grasp — {1}{B} — Creature — Human Rogue // Enchantment — Aura
//! Oracle: This creature can't block.
//! Oracle: When this creature dies, return it to the battlefield transformed under your control attached to target creature or planeswalker an opponent controls.
//! Oracle: Enchant creature or planeswalker an opponent controls
//! Oracle: At the beginning of your upkeep, enchanted permanent's controller sacrifices a nonland permanent of their choice, then that player loses 1 life.
//! Set: MID #126 — Innistrad: Midnight Hunt | Scryfall ID: d4054ae6-0227-4d99-8cb5-72e8b5d0b726 | Oracle ID: ffc1fe11-0ecb-4497-a266-0817c79477e9
//! Face: Vengeful Strangler — {1}{B} — Creature — Human Rogue
//! Face: Strangling Grasp —  — Enchantment — Aura
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static THEIRS: Filter = Filter::And(&[
    Filter::CREATURE_OR_PLANESWALKER,
    Filter::ControlledByOpponent,
]);

card!(
    index = index::VENGEFUL_STRANGLER,
    oracle_id = "ffc1fe11-0ecb-4497-a266-0817c79477e9",
    scryfall_id = "d4054ae6-0227-4d99-8cb5-72e8b5d0b726",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Vengeful Strangler",
            mana_cost = mana!("{1}{B}"),
            types = TypeSet::CREATURE,
            subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ROGUE],
            power = Some(2),
            toughness = Some(1),
            keywords = KeywordSet::CANT_BLOCK,
            abilities = &[triggered!(
                Trigger::Dies(&Filter::This),
                &[Effect::ReturnSourceAttachedAs {
                    face: 1,
                    host: TargetSpec::Object(&THEIRS)
                }],
                targets = Some(TargetReq::one(TargetSpec::Object(&THEIRS)))
            ),],
        ),
        face!(
            name = "Strangling Grasp",
            types = TypeSet::ENCHANTMENT,
            subtypes = &[subtypes::enchantment::AURA],
            abilities = &[
                spell!(
                    &[Effect::AttachSelf {
                        target: TargetSpec::Object(&THEIRS)
                    }],
                    targets = Some(TargetReq::one(TargetSpec::Object(&THEIRS)))
                ),
                // "That player" is found before the permanent itself may be what goes.
                triggered!(
                    Trigger::StepBegin {
                        step: StepKind::Upkeep,
                        whose: PlayerRel::You
                    },
                    &[Effect::AsPlayer {
                        who: PlayerRel::ControllerOfAttached,
                        effects: &[
                            Effect::SacrificeFilter {
                                who: PlayerRel::You,
                                filter: &Filter::NONLAND
                            },
                            Effect::LoseLife {
                                amount: Amount::Fixed(1),
                                target: PlayerRel::You
                            }
                        ]
                    }]
                ),
            ],
            castable_from_hand = false,
        ),
    ],
);
