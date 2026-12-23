//! Accursed Witch // Infectious Curse — {3}{B} — Creature — Human Shaman // Enchantment — Aura Curse
//! Oracle: Spells your opponents cast that target this creature cost {1} less to cast.
//! Oracle: When this creature dies, return it to the battlefield transformed under your control attached to target opponent.
//! Oracle: Enchant player
//! Oracle: Spells you cast that target enchanted player cost {1} less to cast.
//! Oracle: At the beginning of enchanted player's upkeep, that player loses 1 life and you gain 1 life.
//! Set: SOI #97 — Shadows over Innistrad | Scryfall ID: 8093f8b0-5d50-48ca-b616-e92535a47138 | Oracle ID: 80b07882-e144-4815-8b6f-04b3ab343d97
//! Face: Accursed Witch — {3}{B} — Creature — Human Shaman
//! Face: Infectious Curse —  — Enchantment — Aura Curse
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static AT_THIS: Filter =
    Filter::And(&[Filter::ControlledByOpponent, Filter::SpellTargetingAffected]);

card!(
    index = index::ACCURSED_WITCH,
    oracle_id = "80b07882-e144-4815-8b6f-04b3ab343d97",
    scryfall_id = "8093f8b0-5d50-48ca-b616-e92535a47138",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Accursed Witch",
            mana_cost = mana!("{3}{B}"),
            types = TypeSet::CREATURE,
            subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SHAMAN],
            power = Some(4),
            toughness = Some(2),
            abilities = &[
                static_ability!(AT_THIS, Modifier::SpellsCostLess(1)),
                triggered!(
                    Trigger::Dies(&Filter::This),
                    &[Effect::ReturnSourceAttachedAs {
                        face: 1,
                        host: TargetSpec::AnyOpponent
                    }],
                    targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
                ),
            ],
        ),
        face!(
            name = "Infectious Curse",
            types = TypeSet::ENCHANTMENT,
            subtypes = &[subtypes::enchantment::AURA, subtypes::enchantment::CURSE],
            abilities = &[
                spell!(
                    &[Effect::AttachSelf {
                        target: TargetSpec::AnyPlayer
                    }],
                    targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
                ),
                static_ability!(
                    Filter::Any,
                    Modifier::ReduceCostIfTargetsCheck {
                        who: PlayerRel::You,
                        spell_filter: &Filter::Any,
                        reduction: mana!("{1}"),
                        check: TargetCostCheck::TargetsPlayer(PlayerRel::EnchantedPlayer)
                    }
                ),
                triggered!(
                    Trigger::StepBegin {
                        step: StepKind::Upkeep,
                        whose: PlayerRel::EnchantedPlayer
                    },
                    &[
                        Effect::LoseLife {
                            amount: Amount::Fixed(1),
                            target: PlayerRel::EnchantedPlayer
                        },
                        Effect::GainLife {
                            amount: Amount::Fixed(1)
                        }
                    ]
                ),
            ],
            castable_from_hand = false,
        ),
    ],
);
