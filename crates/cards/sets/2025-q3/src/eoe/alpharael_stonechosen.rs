//! Alpharael, Stonechosen — {3}{B}{B} — Legendary Creature — Human Cleric
//! Oracle: Ward—Discard a card at random.
//! Oracle: Void — Whenever Alpharael attacks, if a nonland permanent left the battlefield this turn or a spell was warped this turn, defending player loses half their life, rounded up.
//! Set: EOE #87 — Edge of Eternities | Scryfall ID: 33063d26-37f7-4e35-8da2-5770dfabdc41 | Oracle ID: ed43f1f9-ef96-47bc-8a54-e59154319f9d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ALPHARAEL_STONECHOSEN,
    oracle_id = "ed43f1f9-ef96-47bc-8a54-e59154319f9d",
    scryfall_id = "33063d26-37f7-4e35-8da2-5770dfabdc41",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Alpharael, Stonechosen",
        mana_cost = mana!("{3}{B}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::CLERIC],
        power = Some(3),
        toughness = Some(3)
    )],
    abilities = &[
        triggered!(
            Trigger::Ward,
            &[Effect::PlayerMayPayCostOr {
                player: PlayerRel::ControllerOfTarget,
                cost: &CostPart::DiscardRandom,
                effect: &Effect::CounterTargetSpellOrAbility
            }]
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::LoseLife {
                amount: Amount::Half {
                    base: &Amount::LifeTotal(PlayerRel::DefendingPlayer),
                    round_up: true
                },
                target: PlayerRel::DefendingPlayer
            }],
            condition = Some(Condition::Any(&[
                Condition::AmountAtLeast(
                    Amount::LeftZoneThisTurn {
                        filter: &Filter::NONLAND,
                        from: ZoneRef::Battlefield,
                        owner_or_ctrl: PlayerRel::EachPlayer
                    },
                    1
                ),
                Condition::SpellWarpedThisTurn(None)
            ]))
        )
    ],
);
