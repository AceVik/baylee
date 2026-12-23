//! Minion Reflector as rules revision 5 holds it: the token had no ability of
//! its own to sacrifice it; whoever made it did that, if they still controlled
//! it. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the
//! definition from before the fix, so a record from before it replays with the
//! hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

static TRIGGER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::IsToken),
    Filter::ControlledByYou,
]);

card!(
    index = index::MINION_REFLECTOR,
    oracle_id = "0124977f-06e6-430a-a874-f7d05883a97c",
    scryfall_id = "5d2a48f9-4f14-4d19-b3dc-3bf3fafac32d",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Minion Reflector",
        mana_cost = mana!("{5}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[triggered!(
        Trigger::EntersBattlefield(&TRIGGER1),
        &[Effect::PlayerMayPayThen {
            player: PlayerRel::You,
            mana: Amount::Fixed(2),
            effects: &[Effect::CreateTokenCopy {
                target: TargetSpec::EventObject,
                controller: PlayerRel::You,
                amount: Amount::Fixed(1),
                mods: &[CopyMod::AddKeyword(KeywordSet::HASTE)],
                tapped: false,
                attacking: false,
                haste_until_eot: false,
                cleanup: CopyCleanup::SacrificeAtNextEndStep
            }]
        }]
    ),],
);
