//! Otepec Huntmaster before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::DINOSAUR),
]);

card!(
    index = index::OTEPEC_HUNTMASTER,
    oracle_id = "41623eab-38b5-4058-8de2-e6b8706de7a2",
    scryfall_id = "00a87f71-8dbe-44e1-b69b-a03f6ab62055",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Otepec Huntmaster",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SHAMAN],
        power = Some(1),
        toughness = Some(2),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::HasSubtype(subtypes::creature::DINOSAUR),
                Filter::ControlledByYou
            ]),
            Modifier::SpellsCostLess(1)
        ),
        activated!(
            Cost::TAP,
            &[Effect::PumpTarget {
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::HASTE,
                duration: Duration::UntilEndOfTurn
            }],
            target = Some(TargetSpec::Object(&TARGET1))
        ),
    ],
);
