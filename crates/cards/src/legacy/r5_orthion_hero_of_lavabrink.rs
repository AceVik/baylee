//! Orthion, Hero of Lavabrink as rules revision 5 holds it: a gain or a change
//! without a printed end ends with the turn. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[Filter::CREATURE, Filter::Another, Filter::ControlledByYou]);

card!(
    index = index::ORTHION_HERO_OF_LAVABRINK,
    oracle_id = "31895957-5fa8-46dc-a76e-37bbdc6072ad",
    scryfall_id = "71dadbb3-7b8a-4656-973f-65a3284afe07",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Orthion, Hero of Lavabrink",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SOLDIER],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        activated!(
            cost!("{1}{R}", TapSelf),
            &[Effect::CreateTokenCopy {
                target: TargetSpec::Object(&TARGET1),
                controller: PlayerRel::You,
                amount: Amount::Fixed(1),
                mods: &[],
                tapped: false,
                attacking: false,
                haste_until_eot: true,
                cleanup: CopyCleanup::SacrificeAtNextEndStep
            }],
            timing = ActivationTiming::SorcerySpeed,
            target = Some(TargetSpec::Object(&TARGET1))
        ),
        activated!(
            cost!("{6}{R}{R}{R}", TapSelf),
            &[Effect::CreateTokenCopy {
                target: TargetSpec::Object(&TARGET1),
                controller: PlayerRel::You,
                amount: Amount::Fixed(5),
                mods: &[],
                tapped: false,
                attacking: false,
                haste_until_eot: true,
                cleanup: CopyCleanup::SacrificeAtNextEndStep
            }],
            timing = ActivationTiming::SorcerySpeed,
            target = Some(TargetSpec::Object(&TARGET1))
        ),
    ],
);
