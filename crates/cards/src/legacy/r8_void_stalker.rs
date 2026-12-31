//! Void Stalker before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::VOID_STALKER,
    oracle_id = "2313eef6-5414-462c-bf2f-f3283786735f",
    scryfall_id = "7fc30e31-4796-4e98-992c-a56cd51ad3c9",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Void Stalker",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELEMENTAL],
        power = Some(2),
        toughness = Some(1),
    ),],
    abilities = &[activated!(
        cost!("{2}{U}", TapSelf),
        &[
            Effect::PutSourceOnTopOfLibrary,
            Effect::ShuffleLibrary {
                who: PlayerRel::OwnerOfSource
            },
            Effect::ShuffleTargetsIntoOwnersLibraries
        ],
        target = Some(TargetSpec::Object(&Filter::CREATURE))
    ),],
);
