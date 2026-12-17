//! Yuna's Decision as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3 (`COMPAT(rules_revision
//! 3)`). A verbatim copy of the definition from before the fix, so a record
//! from before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

static TARGET1: Filter = Filter::HasType(
    TypeSet::ARTIFACT
        .union(TypeSet::BATTLE)
        .union(TypeSet::CREATURE)
        .union(TypeSet::ENCHANTMENT)
        .union(TypeSet::LAND)
        .union(TypeSet::PLANESWALKER),
);

card!(
    index = index::YUNA_S_DECISION,
    oracle_id = "77dd6ce0-91fc-4e71-99ff-47cdf3359067",
    scryfall_id = "5044eedb-f7d9-4b65-aa5b-fb494d00facd",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Yuna's Decision",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[AbilityDef::ModalSpell {
        choose: ModeCount::ONE,
        modes: &[
            mode!(&[Effect::CaptureAffected {
                first: &[Effect::SacrificeFilter {
                    who: PlayerRel::You,
                    filter: &Filter::CREATURE
                }],
                then: &[
                    Effect::IfCondition {
                        condition: Condition::AmountCompare {
                            left: &Amount::RememberedCount,
                            op: AmountCmp::AtLeast,
                            right: &Amount::Fixed(1)
                        },
                        then: &[Effect::draw(1)],
                        otherwise: &[]
                    },
                    Effect::IfCondition {
                        condition: Condition::AmountCompare {
                            left: &Amount::RememberedCount,
                            op: AmountCmp::AtLeast,
                            right: &Amount::Fixed(1)
                        },
                        then: &[
                            Effect::ChooseCard {
                                chooser: PlayerRel::You,
                                zone: ChooseZone::Hand(PlayerRel::You),
                                filter: &Filter::CREATURE,
                                min: 0,
                                max: Amount::Fixed(1),
                                movement: ChooseMove::Battlefield { tapped: false },
                                then: &[]
                            },
                            Effect::ChooseCard {
                                chooser: PlayerRel::You,
                                zone: ChooseZone::Hand(PlayerRel::You),
                                filter: &Filter::LAND,
                                min: 0,
                                max: Amount::Fixed(1),
                                movement: ChooseMove::Battlefield { tapped: false },
                                then: &[]
                            }
                        ],
                        otherwise: &[]
                    }
                ]
            }]),
            mode!(
                &[Effect::GraveyardToHand {
                    target: TargetSpec::CardInGraveyard(&TARGET1, PlayerRel::You)
                }],
                targets = Some(TargetReq {
                    min: 1,
                    ..TargetReq::up_to(TargetSpec::CardInGraveyard(&TARGET1, PlayerRel::You), 2)
                })
            )
        ]
    },],
);
