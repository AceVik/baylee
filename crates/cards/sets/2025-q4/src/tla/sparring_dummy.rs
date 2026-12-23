//! Sparring Dummy — {1}{G} — Artifact Creature — Scarecrow
//! Oracle: Defender
//! Oracle: {T}: Mill a card. You may put a land card milled this way into your hand. You gain 2 life if a Lesson card is milled this way. (To mill a card, put the top card of your library into your graveyard.)
//! Set: TLA #197 — Avatar: The Last Airbender | Scryfall ID: 520f5a03-ff5a-43ed-8f15-cf24596d60cd | Oracle ID: 036b7b89-e49a-4560-9de9-1d4d71f3f666
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SPARRING_DUMMY,
    oracle_id = "036b7b89-e49a-4560-9de9-1d4d71f3f666",
    scryfall_id = "520f5a03-ff5a-43ed-8f15-cf24596d60cd",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    keywords = KeywordSet::DEFENDER,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sparring Dummy",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::SCARECROW],
        power = Some(1),
        toughness = Some(3)
    )],
    abilities = &[activated!(
        Cost::TAP,
        &[
            Effect::MillMayTakeOne {
                amount: Amount::Fixed(1),
                filter: &Filter::LAND
            },
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::ThisWay(ThisWay::Milled(&Filter::HasSubtype(
                        subtypes::spell::LESSON
                    ))),
                    1
                ),
                then: &[Effect::gain_life(2)],
                otherwise: &[]
            }
        ]
    )],
);
