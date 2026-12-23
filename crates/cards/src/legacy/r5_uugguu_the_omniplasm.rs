//! Uugguu, the Omniplasm as rules revision 5 holds it: it takes in objects with
//! the type that are no creatures, or creatures of a teammate. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::OOZE),
    Filter::Another,
    Filter::Not(&Filter::IsToken),
    Filter::ControlledByYou,
]);

card!(
    index = index::UUGGUU_THE_OMNIPLASM,
    oracle_id = "df9bb1fc-135d-4efb-b143-81950fc95a27",
    scryfall_id = "caa3e9e4-e1d9-4896-9a66-493e7446aca0",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Uugguu, the Omniplasm",
        mana_cost = mana!("{B}{G}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::OOZE],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::Dies(&TRIGGER1),
        &[Effect::CreateTokenCopy {
            target: TargetSpec::EventObject,
            controller: PlayerRel::You,
            amount: Amount::Fixed(2),
            mods: &[
                CopyMod::RemoveSupertype(SupertypeSet::LEGENDARY),
                CopyMod::SetPT(2, 2)
            ],
            tapped: false,
            attacking: false,
            haste_until_eot: false,
            cleanup: CopyCleanup::None
        }]
    ),],
);
