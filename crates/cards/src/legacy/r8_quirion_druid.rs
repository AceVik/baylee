//! Quirion Druid before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::QUIRION_DRUID,
    oracle_id = "cdc0621a-5a88-46a0-90fa-87ba1e7e1eb2",
    scryfall_id = "8ca5319a-5c26-487f-ba87-d317633122ba",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Quirion Druid",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELF, subtypes::creature::DRUID],
        power = Some(1),
        toughness = Some(2),
    ),],
    abilities = &[activated!(
        cost!("{G}", TapSelf),
        &[
            Effect::continuous(
                &Filter::This,
                Modifier::AddType(TypeSet::CREATURE),
                Duration::Indefinitely
            ),
            Effect::continuous(
                &Filter::This,
                Modifier::AddColor(ColorSet::from_slice(&[Color::Green])),
                Duration::Indefinitely
            ),
            Effect::continuous(&Filter::This, Modifier::SetPT(2, 2), Duration::Indefinitely)
        ],
        target = Some(TargetSpec::Object(&Filter::LAND))
    ),],
);
