//! Nazgûl before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COUNTERS1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::WRAITH),
    Filter::ControlledByYou,
]);

card!(
    index = index::NAZGUL,
    oracle_id = "48a62778-7c11-486f-a0e1-020c283a7ef9",
    scryfall_id = "833936c6-9381-4c0b-a81c-4a938be95040",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    keywords = KeywordSet::DEATHTOUCH,
    copies = CopyLimit::UpTo(9),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Nazgûl",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::WRAITH, subtypes::creature::KNIGHT],
        power = Some(1),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(Trigger::ETB, &[Effect::RingTemptsYou]),
        triggered!(
            Trigger::RingTemptsYou {
                who: PlayerRel::You
            },
            &[Effect::AddCounterFilter {
                filter: &COUNTERS1,
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }]
        ),
    ],
);
