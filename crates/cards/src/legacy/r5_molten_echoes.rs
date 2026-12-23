//! Molten Echoes as rules revision 5 holds it: a gain or a change without a
//! printed end ends with the turn. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static TRIGGER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::IsToken),
    Filter::MatchesChosenTypeOfSource,
    Filter::ControlledByYou,
]);

card!(
    index = index::MOLTEN_ECHOES,
    oracle_id = "26486a42-4dc6-472b-9a9b-3c3ca78cc3b5",
    scryfall_id = "461d9f1c-53a4-48a6-bafb-0e70099f276c",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Molten Echoes",
        mana_cost = mana!("{2}{R}{R}"),
        types = TypeSet::ENCHANTMENT,
        enter_modifiers = &[EnterModifier::ChooseSubtype],
    ),],
    abilities = &[triggered!(
        Trigger::EntersBattlefield(&TRIGGER1),
        &[Effect::CreateTokenCopy {
            target: TargetSpec::EventObject,
            controller: PlayerRel::You,
            amount: Amount::Fixed(1),
            mods: &[],
            tapped: false,
            attacking: false,
            haste_until_eot: true,
            cleanup: CopyCleanup::ExileAtNextEndStep
        }]
    ),],
);
