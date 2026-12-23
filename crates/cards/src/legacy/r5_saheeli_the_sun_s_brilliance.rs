//! Saheeli, the Sun's Brilliance as rules revision 5 holds it: a gain or a
//! change without a printed end ends with the turn. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::Or(&[
    Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Another]),
    Filter::And(&[Filter::ARTIFACT, Filter::ControlledByYou, Filter::Another]),
]);

card!(
    index = index::SAHEELI_THE_SUN_S_BRILLIANCE,
    oracle_id = "5aa76c5d-8046-42ce-b61d-cc9b4806c11a",
    scryfall_id = "0ba99b60-c7d0-4041-a065-f2c510745223",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Saheeli, the Sun's Brilliance",
        mana_cost = mana!("{U}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ARTIFICER],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[activated!(
        cost!("{U}{R}", TapSelf),
        &[Effect::CreateTokenCopy {
            target: TargetSpec::Object(&TARGET1),
            controller: PlayerRel::You,
            amount: Amount::Fixed(1),
            mods: &[CopyMod::AddType(TypeSet::ARTIFACT)],
            tapped: false,
            attacking: false,
            haste_until_eot: true,
            cleanup: CopyCleanup::SacrificeAtNextEndStep
        }],
        target = Some(TargetSpec::Object(&TARGET1))
    ),],
);
