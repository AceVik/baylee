//! Mishra, Eminent One before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::ARTIFACT,
    Filter::NONCREATURE,
    Filter::ControlledByYou,
]);

card!(
    index = index::MISHRA_EMINENT_ONE,
    oracle_id = "d3438037-3efd-4ce0-88ec-6d48ab521992",
    scryfall_id = "7f5b1daa-ec45-48de-9496-6ca5b491a0dc",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Mishra, Eminent One",
        mana_cost = mana!("{2}{U}{B}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ARTIFICER],
        power = Some(5),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::CombatBegin,
            whose: PlayerRel::You
        },
        &[Effect::CreateTokenCopy {
            target: TargetSpec::Object(&TARGET1),
            controller: PlayerRel::You,
            amount: Amount::Fixed(1),
            mods: &[
                CopyMod::AddSubtype(subtypes::creature::CONSTRUCT),
                CopyMod::AddType(TypeSet::CREATURE),
                CopyMod::SetPT(4, 4),
                CopyMod::SetName("Mishra's Warform")
            ],
            tapped: false,
            attacking: false,
            haste_until_eot: true,
            cleanup: CopyCleanup::SacrificeAtNextEndStep
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
    ),],
);
