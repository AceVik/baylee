//! Tempestra, Dame of Games as rules revision 5 holds it: a gain or a change
//! without a printed end ends with the turn. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[Filter::CREATURE, Filter::Another, Filter::ControlledByYou]);

card!(
    index = index::TEMPESTRA_DAME_OF_GAMES,
    oracle_id = "12401ad1-b5c9-43dc-9389-04aaf5db8b26",
    scryfall_id = "4ccb74c9-046a-4d6b-b8c2-641e2a238d52",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Tempestra, Dame of Games",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ELEMENTAL, subtypes::creature::ILLUSION],
        power = Some(1),
        toughness = Some(3),
    ),],
    abilities = &[activated!(
        cost!("{2}{R}", TapSelf, Sacrifice(&Filter::YOUR_ARTIFACT)),
        &[Effect::CreateTokenCopy {
            target: TargetSpec::Object(&TARGET1),
            controller: PlayerRel::You,
            amount: Amount::Fixed(1),
            mods: &[CopyMod::RemoveSupertype(SupertypeSet::LEGENDARY)],
            tapped: false,
            attacking: false,
            haste_until_eot: true,
            cleanup: CopyCleanup::SacrificeAtNextEndStep
        }],
        target = Some(TargetSpec::Object(&TARGET1))
    ),],
);
