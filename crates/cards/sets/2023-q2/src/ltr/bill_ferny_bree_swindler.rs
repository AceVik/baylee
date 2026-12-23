//! Bill Ferny, Bree Swindler — {1}{U} — Legendary Creature — Human Rogue
//! Oracle: Whenever Bill Ferny becomes blocked, choose one —
//! Oracle: • Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
//! Oracle: • Target opponent gains control of target Horse you control. If they do, remove Bill Ferny from combat and create three Treasure tokens.
//! Set: LTR #42 — The Lord of the Rings: Tales of Middle-earth | Scryfall ID: 20ac63cb-fa4d-4340-8062-1029c8bd5ec8 | Oracle ID: ebbe5d82-a7a4-4f4b-b038-095021d9a6a8
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_HORSE: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::HORSE),
    Filter::ControlledByYou,
]);

card!(
    index = index::BILL_FERNY_BREE_SWINDLER,
    oracle_id = "ebbe5d82-a7a4-4f4b-b038-095021d9a6a8",
    scryfall_id = "20ac63cb-fa4d-4340-8062-1029c8bd5ec8",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Bill Ferny, Bree Swindler",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ROGUE],
        power = Some(2),
        toughness = Some(1)
    )],
    abilities = &[modal_triggered!(
        Trigger::BecomesBlocked,
        &[
            mode!(&[Effect::CreateToken {
                token: &generated_tokens::TREASURE
            }]),
            mode!(
                &[Effect::WithSecondTarget(&[
                    Effect::GainControlEx {
                        target: TargetSpec::Object(&YOUR_HORSE),
                        to: PlayerRel::FirstTargetPlayerOrController,
                        duration: Duration::Permanent,
                        untap: false,
                        haste_until_eot: false
                    },
                    Effect::IfCondition {
                        condition: Condition::ObjectMatches {
                            what: &TargetSpec::Object(&Filter::Any),
                            filter: &Filter::Not(&Filter::ControlledByYou)
                        },
                        then: &[
                            Effect::RemoveSourceFromCombat,
                            Effect::CreateTokenN {
                                token: &generated_tokens::TREASURE,
                                amount: Amount::Fixed(3)
                            }
                        ],
                        otherwise: &[]
                    }
                ])],
                targets = Some(TargetReq::one(TargetSpec::AnyOpponent)),
                second_targets = Some(TargetReq::one(TargetSpec::Object(&YOUR_HORSE)))
            )
        ]
    )],
);
