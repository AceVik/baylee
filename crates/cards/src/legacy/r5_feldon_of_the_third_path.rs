//! Feldon of the Third Path as rules revision 5 holds it: a gain or a change
//! without a printed end ends with the turn. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::FELDON_OF_THE_THIRD_PATH,
    oracle_id = "be094704-5232-4b10-beeb-aa9bbfae063d",
    scryfall_id = "0360f1ff-15c9-48e3-89eb-fbc4bf140c55",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Feldon of the Third Path",
        mana_cost = mana!("{1}{R}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ARTIFICER],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[activated!(
        cost!("{2}{R}", TapSelf),
        &[Effect::CreateTokenCopy {
            target: TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You),
            controller: PlayerRel::You,
            amount: Amount::Fixed(1),
            mods: &[CopyMod::AddType(TypeSet::ARTIFACT)],
            tapped: false,
            attacking: false,
            haste_until_eot: true,
            cleanup: CopyCleanup::SacrificeAtNextEndStep
        }],
        target = Some(TargetSpec::CardInGraveyard(
            &Filter::CREATURE,
            PlayerRel::You
        ))
    ),],
);
