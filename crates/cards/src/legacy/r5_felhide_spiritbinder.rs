//! Felhide Spiritbinder as rules revision 5 holds it: a gain or a change
//! without a printed end ends with the turn. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::FELHIDE_SPIRITBINDER,
    oracle_id = "91e3f057-c24f-42b5-8525-74b44bdefc83",
    scryfall_id = "bbbbe4ce-d6a6-428d-aeee-1c316f358777",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Felhide Spiritbinder",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::MINOTAUR, subtypes::creature::SHAMAN],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::BecomesUntapped(&Filter::This),
        &[Effect::PlayerMayPayManaThen {
            player: PlayerRel::You,
            cost: mana!("{1}{R}"),
            effects: &[Effect::CreateTokenCopy {
                target: TargetSpec::Object(&Filter::ANOTHER_CREATURE),
                controller: PlayerRel::You,
                amount: Amount::Fixed(1),
                mods: &[CopyMod::AddType(TypeSet::ENCHANTMENT)],
                tapped: false,
                attacking: false,
                haste_until_eot: true,
                cleanup: CopyCleanup::ExileAtNextEndStep
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(
            &Filter::ANOTHER_CREATURE
        )))
    ),],
);
