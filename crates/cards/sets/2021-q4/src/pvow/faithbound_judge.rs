//! Faithbound Judge // Sinner's Judgment — {1}{W}{W} — Creature — Spirit Soldier // Enchantment — Aura Curse
//! Oracle: Defender, flying, vigilance
//! Oracle: At the beginning of your upkeep, if this creature has two or fewer judgment counters on it, put a judgment counter on it.
//! Oracle: As long as this creature has three or more judgment counters on it, it can attack as though it didn't have defender.
//! Oracle: Disturb {5}{W}{W}
//! Oracle: Enchant player
//! Oracle: At the beginning of your upkeep, put a judgment counter on this Aura. Then if there are three or more judgment counters on it, enchanted player loses the game.
//! Oracle: If Sinner's Judgment would be put into a graveyard from anywhere, exile it instead.
//! Set: VOW #12 — Innistrad: Crimson Vow | Scryfall ID: db791fb6-b0ff-4ded-bd3d-9447cf398312 | Oracle ID: 830e3e37-a80c-4b0e-b9af-393ad4ca01d7
//! Face: Faithbound Judge — {1}{W}{W} — Creature — Spirit Soldier
//! Face: Sinner's Judgment — Enchantment — Aura Curse
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::FAITHBOUND_JUDGE,
    oracle_id = "830e3e37-a80c-4b0e-b9af-393ad4ca01d7",
    scryfall_id = "db791fb6-b0ff-4ded-bd3d-9447cf398312",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Faithbound Judge",
            mana_cost = mana!("{1}{W}{W}"),
            types = TypeSet::CREATURE,
            subtypes = &[subtypes::creature::SPIRIT, subtypes::creature::SOLDIER],
            power = Some(4),
            toughness = Some(4),
            keywords = KeywordSet::DEFENDER
                .union(KeywordSet::FLYING)
                .union(KeywordSet::VIGILANCE),
            abilities = &[
                triggered!(
                    Trigger::StepBegin {
                        step: StepKind::Upkeep,
                        whose: PlayerRel::You
                    },
                    &[Effect::AddCounter {
                        kind: counters::JUDGMENT,
                        amount: Amount::Fixed(1)
                    }],
                    condition = Some(Condition::CountersOnSelfBetween(counters::JUDGMENT, 0, 2))
                ),
                static_ability!(
                    Filter::This,
                    Modifier::AttacksDespiteDefender,
                    condition = Some(Condition::CountersOnSelf(counters::JUDGMENT, 3))
                ),
            ],
        ),
        face!(
            name = "Sinner's Judgment",
            types = TypeSet::ENCHANTMENT,
            subtypes = &[subtypes::enchantment::AURA, subtypes::enchantment::CURSE],
            abilities = &[
                spell!(
                    &[Effect::AttachSelf {
                        target: TargetSpec::AnyPlayer
                    }],
                    targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
                ),
                triggered!(
                    Trigger::StepBegin {
                        step: StepKind::Upkeep,
                        whose: PlayerRel::You
                    },
                    &[
                        Effect::AddCounter {
                            kind: counters::JUDGMENT,
                            amount: Amount::Fixed(1)
                        },
                        Effect::IfCondition {
                            condition: Condition::CountersOnSelf(counters::JUDGMENT, 3),
                            then: &[Effect::AsPlayer {
                                who: PlayerRel::EnchantedPlayer,
                                effects: &[Effect::LoseGame]
                            }],
                            otherwise: &[]
                        }
                    ]
                ),
                AbilityDef::Replacement(ReplacementRule::ExileSelfInsteadOfGraveyard),
            ],
            disturb = true,
            color_indicator = ColorSet::from_slice(&[Color::White]),
            castable_from_hand = false,
        ),
    ],
);
