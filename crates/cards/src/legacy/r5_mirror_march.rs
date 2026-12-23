//! Mirror March as rules revision 5 holds it: a gain or a change without a
//! printed end ends with the turn. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static TRIGGER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::IsToken),
    Filter::ControlledByYou,
]);

card!(
    index = index::MIRROR_MARCH,
    oracle_id = "945eaa8b-0ba5-45a6-a02a-763e5bfe3af8",
    scryfall_id = "50a27943-f08c-4cbd-affb-8e59411b3d4f",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Mirror March",
        mana_cost = mana!("{5}{R}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[triggered!(
        Trigger::EntersBattlefield(&TRIGGER1),
        &[Effect::FlipUntilLose {
            max_flips: None,
            per_win: &[],
            after: &[Effect::CreateTokenCopy {
                target: TargetSpec::EventObject,
                controller: PlayerRel::You,
                amount: Amount::CoinsWonThisResolution,
                mods: &[],
                tapped: false,
                attacking: false,
                haste_until_eot: true,
                cleanup: CopyCleanup::ExileAtNextEndStep
            }]
        }]
    ),],
);
