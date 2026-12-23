//! Venser, Fervent Forger as rules revision 5 holds it: a gain or a change
//! without a printed end ends with the turn. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::Or(&[
    Filter::And(&[
        Filter::HasType(TypeSet::INSTANT),
        Filter::ControlledByOpponent,
    ]),
    Filter::And(&[
        Filter::HasType(TypeSet::SORCERY),
        Filter::ControlledByOpponent,
    ]),
]);

card!(
    index = index::VENSER_FERVENT_FORGER,
    oracle_id = "9b1ae6d8-0cf3-4a67-9241-37f4bc5ddbdd",
    scryfall_id = "0de6353b-5c19-40f7-951a-2b600db21846",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLASH,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Venser, Fervent Forger",
        mana_cost = mana!("{4}{R}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SORCERER],
        power = Some(5),
        toughness = Some(3),
    ),],
    abilities = &[modal_triggered!(
        Trigger::ETB,
        &[
            mode!(
                &[
                    Effect::CopyTargetSpell { mods: &[] },
                    Effect::CopyTargetSpell { mods: &[] }
                ],
                targets = Some(TargetReq::one(TargetSpec::Spell(&TARGET1)))
            ),
            mode!(
                &[Effect::CreateTokenCopy {
                    target: TargetSpec::Object(&Filter::ControlledByOpponent),
                    controller: PlayerRel::You,
                    amount: Amount::Fixed(2),
                    mods: &[],
                    tapped: false,
                    attacking: false,
                    haste_until_eot: true,
                    cleanup: CopyCleanup::SacrificeAtNextEndStep
                }],
                targets = Some(TargetReq::one(TargetSpec::Object(
                    &Filter::ControlledByOpponent
                )))
            )
        ]
    ),],
);
