//! Dwarven Armorer before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DWARVEN_ARMORER,
    oracle_id = "5bbd27b1-0afd-4d98-a73c-c348c8f08625",
    scryfall_id = "1d50bf06-97ab-4874-a484-9289f41dc98e",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Dwarven Armorer",
        mana_cost = mana!("{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DWARF],
        power = Some(0),
        toughness = Some(2),
    ),],
    abilities = &[
        activated!(
            cost!("{R}", TapSelf, Discard(&Filter::Any)),
            &[Effect::AddCounter {
                kind: CounterKind::Plus {
                    power: 1,
                    toughness: 0
                },
                amount: Amount::Fixed(1)
            }],
            target = Some(TargetSpec::Object(&Filter::CREATURE))
        ),
        activated!(
            cost!("{R}", TapSelf, Discard(&Filter::Any)),
            &[Effect::AddCounter {
                kind: CounterKind::Plus {
                    power: 0,
                    toughness: 1
                },
                amount: Amount::Fixed(1)
            }],
            target = Some(TargetSpec::Object(&Filter::CREATURE))
        ),
    ],
);
