//! Jace's Mindseeker as rules revision 9 holds it: one chooses a card and not
//! the spell that is cast. Fixed in revision 10 (`COMPAT(rules_revision 10)`).
//! A verbatim copy of the definition from before the fix, so a record from
//! before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static PLAY_REM1: Filter = Filter::And(&[
    Filter::Or(&[
        Filter::InZone(ZoneRef::Graveyard),
        Filter::InZone(ZoneRef::Exile),
    ]),
    Filter::INSTANT_OR_SORCERY,
]);

card!(
    index = index::JACE_S_MINDSEEKER,
    oracle_id = "8ebf337d-eac0-40de-978c-3a8fc3bbe03c",
    scryfall_id = "aeec1661-43e9-4e64-8798-c9aebad421e6",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Jace's Mindseeker",
        mana_cost = mana!("{4}{U}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::FISH, subtypes::creature::ILLUSION],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::CaptureAffected {
            first: &[Effect::Mill {
                amount: Amount::Fixed(5),
                target: PlayerRel::Chosen
            }],
            then: &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Remembered,
                filter: &PLAY_REM1,
                min: 0,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then: &[Effect::Play {
                    source: PlaySource::Subject(TargetSpec::EventObject),
                    filter: &Filter::Any,
                    controller: PlayerRel::You,
                    count: PlayCount::One,
                    cost: PlayCostMode::WithoutPayingManaCost,
                    cast_only: true,
                    copy: false,
                    exile_instead_of_graveyard: false,
                    optional: false
                }],
                for_unchosen: &[]
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    ),],
);
