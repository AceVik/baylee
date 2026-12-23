//! Blastoneuron as rules revision 5 holds it: a gain or a change without a
//! printed end ends with the turn. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[Filter::CREATURE, Filter::CmcAtMost(3)]);

card!(
    index = index::BLASTONEURON,
    oracle_id = "87bcc935-e7e7-4e98-a23c-01c5a9b7cfcd",
    scryfall_id = "c1855a4c-c7d1-407c-b134-4c43968cbdd3",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Blastoneuron",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::JELLYFISH, subtypes::creature::LEECH],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[
                Effect::exile(TargetSpec::CardInGraveyard(&TARGET1, PlayerRel::You)),
                Effect::IfCondition {
                    condition: Condition::AmountAtLeast(
                        Amount::ThisWay(ThisWay::ExiledFromGraveyard(&Filter::Any)),
                        1
                    ),
                    then: &[Effect::CreateTokenCopy {
                        target: TargetSpec::CardInGraveyard(&TARGET1, PlayerRel::You),
                        controller: PlayerRel::You,
                        amount: Amount::Fixed(1),
                        mods: &[],
                        tapped: false,
                        attacking: false,
                        haste_until_eot: true,
                        cleanup: CopyCleanup::SacrificeAtNextEndStep
                    }],
                    otherwise: &[]
                }
            ],
            targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
                &TARGET1,
                PlayerRel::You
            )))
        ),
        triggered!(
            Trigger::ChangesZoneAll {
                origin: Some(ZoneRef::Graveyard),
                destination: None,
                filter: &Filter::OwnedByYou,
                exclude_self: false
            },
            &[
                Effect::LoseLife {
                    amount: Amount::Fixed(1),
                    target: PlayerRel::Opponent
                },
                Effect::gain_life(1)
            ]
        ),
    ],
);
