//! Student of Elements // Tobita, Master of Winds as rules revision 2 holds it:
//! the definition the reader wrote before reader rules this file had not been
//! regenerated through, until the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[
    Filter::InZone(ZoneRef::Battlefield),
    Filter::This,
    Filter::HasKeyword(KeywordSet::FLYING),
]);

static STATE2: Condition = Condition::SourceMatches(&CHECK1);

card!(
    index = index::STUDENT_OF_ELEMENTS,
    oracle_id = "59eab251-af80-4091-98de-9ed413c14cdc",
    scryfall_id = "9de1eebf-5725-438c-bcf0-f3a4d8a89fb0",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[
        face!(
            name = "Student of Elements",
            mana_cost = mana!("{1}{U}"),
            types = TypeSet::CREATURE,
            subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
            power = Some(1),
            toughness = Some(1),
            abilities = &[triggered!(
                Trigger::State(&STATE2),
                &[Effect::SetState {
                    subject: StateSubject::Source,
                    transition: StateTransition::Flip,
                    if_cant: &[]
                }]
            ),],
        ),
        face!(
            name = "Tobita, Master of Winds",
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
            power = Some(3),
            toughness = Some(3),
            abilities = &[static_ability!(
                Filter::YOUR_CREATURE,
                Modifier::AddKeyword(KeywordSet::FLYING)
            ),],
            flip = true,
            castable_from_hand = false,
        ),
    ],
);
