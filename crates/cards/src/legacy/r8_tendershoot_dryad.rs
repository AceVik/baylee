//! Tendershoot Dryad before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[Filter::InZone(ZoneRef::Battlefield), Filter::This]);

card!(
    index = index::TENDERSHOOT_DRYAD,
    oracle_id = "a336c10a-b5bd-47ff-ba2d-31e27af1e15a",
    scryfall_id = "def3571c-01dd-4eee-8f60-0ac4d1928d33",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    keywords = KeywordSet::ASCEND,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Tendershoot Dryad",
        mana_cost = mana!("{4}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DRYAD],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::EachPlayer
            },
            &[Effect::CreateToken {
                token: &generated_tokens::SAPROLING_1_1_GREEN
            }]
        ),
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::SAPROLING),
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(2, 2),
            condition = Some(Condition::All(&[
                Condition::CitysBlessing,
                Condition::SourceMatches(&CHECK1)
            ]))
        ),
    ],
);
