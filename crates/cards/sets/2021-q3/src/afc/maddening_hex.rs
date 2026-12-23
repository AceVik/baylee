//! Maddening Hex — {1}{R}{R} — Enchantment — Aura Curse
//! Oracle: Enchant player
//! Oracle: Whenever enchanted player casts a noncreature spell, roll a d6. This Aura deals damage to that player equal to the result. Then attach this Aura to another one of your opponents chosen at random.
//! Set: AFC #32 — Forgotten Realms Commander | Scryfall ID: c8dd3a8d-5434-4405-8d17-e419a20f074a | Oracle ID: 5d96170f-14dd-496e-a485-bd3b9eedfe02
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static THEIR_SPELL: Filter =
    Filter::And(&[Filter::NONCREATURE, Filter::ControlledByEnchantedPlayer]);

card!(
    index = index::MADDENING_HEX,
    oracle_id = "5d96170f-14dd-496e-a485-bd3b9eedfe02",
    scryfall_id = "c8dd3a8d-5434-4405-8d17-e419a20f074a",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Maddening Hex",
        mana_cost = mana!("{1}{R}{R}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA, subtypes::enchantment::CURSE],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::AnyPlayer
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
        ),
        triggered!(
            Trigger::SpellCast(&THEIR_SPELL),
            &[
                Effect::RollDice {
                    count: Amount::Fixed(1),
                    sides: 6,
                    modifier: 0
                },
                Effect::DealDamage {
                    amount: Amount::LastDieRoll,
                    target: TargetSpec::Player(PlayerRel::EventPlayer)
                },
                Effect::ChoosePlayerAtRandom {
                    among: PlayerRel::OtherOpponents
                },
                Effect::AttachObject {
                    object: TargetSpec::ThisObject,
                    to: TargetSpec::Player(PlayerRel::Chosen),
                    optional: false
                }
            ]
        ),
    ],
);
