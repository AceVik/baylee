//! Saheeli Rai as rules revision 5 holds it: a gain or a change without a
//! printed end ends with the turn. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::Or(&[
    Filter::And(&[Filter::CREATURE, Filter::ControlledByYou]),
    Filter::And(&[Filter::ARTIFACT, Filter::ControlledByYou]),
]);

card!(
    index = index::SAHEELI_RAI,
    oracle_id = "5f3fe679-aff1-41b3-8d75-c78c2c0636f0",
    scryfall_id = "94b38464-39cd-4ee6-b9bf-a0bc1e128d9a",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Saheeli Rai",
        mana_cost = mana!("{1}{U}{R}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::SAHEELI],
        loyalty = Some(3),
    ),],
    abilities = &[
        loyalty!(
            1,
            &[
                Effect::scry(1),
                Effect::DealDamage {
                    amount: Amount::Fixed(1),
                    target: TargetSpec::Player(PlayerRel::Opponent)
                }
            ]
        ),
        loyalty!(
            -2,
            &[Effect::CreateTokenCopy {
                target: TargetSpec::Object(&TARGET1),
                controller: PlayerRel::You,
                amount: Amount::Fixed(1),
                mods: &[CopyMod::AddType(TypeSet::ARTIFACT)],
                tapped: false,
                attacking: false,
                haste_until_eot: true,
                cleanup: CopyCleanup::ExileAtNextEndStep
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
        ),
        loyalty!(
            -7,
            &[Effect::SearchLibraryDistinctNames {
                filter: &Filter::ARTIFACT,
                count: Amount::Fixed(3),
                find: &Find::BATTLEFIELD
            }]
        ),
    ],
);
