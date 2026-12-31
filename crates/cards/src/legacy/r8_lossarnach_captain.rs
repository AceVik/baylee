//! Lossarnach Captain before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::Or(&[
    Filter::This,
    Filter::And(&[
        Filter::CREATURE,
        Filter::ControlledByYou,
        Filter::Another,
        Filter::HasSubtype(subtypes::creature::HUMAN),
    ]),
]);

card!(
    index = index::LOSSARNACH_CAPTAIN,
    oracle_id = "1251691e-3c4c-4e45-9f59-f156852f2268",
    scryfall_id = "08b78cd2-7c52-4dcd-b063-1ac5e96420d4",
    color_identity = ColorSet::from_slice(&[Color::White]),
    keywords = KeywordSet::FIRST_STRIKE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Lossarnach Captain",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SOLDIER],
        power = Some(3),
        toughness = Some(1),
    ),],
    abilities = &[
        triggered!(
            Trigger::EntersBattlefield(&TRIGGER1),
            &[Effect::TapTarget],
            targets = Some(TargetReq::one(TargetSpec::Object(
                &Filter::OPPONENT_CREATURE
            )))
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::CreateToken {
                token: &generated_tokens::HUMAN_SOLDIER_1_1_WHITE
            }]
        ),
    ],
);
