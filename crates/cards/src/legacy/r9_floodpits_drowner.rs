//! Floodpits Drowner as rules revision 9 holds it: it goes on top of the
//! library before both are shuffled in. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::CountersAtLeast(CounterKind::Stun, 1),
]);

card!(
    index = index::FLOODPITS_DROWNER,
    oracle_id = "43c69d19-c06c-470a-bdba-a0335ff2d655",
    scryfall_id = "a6a62aa3-8edb-4000-8ebd-15ec4b00eed7",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::FLASH.union(KeywordSet::VIGILANCE),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Floodpits Drowner",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::MERFOLK],
        power = Some(2),
        toughness = Some(1),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[
                Effect::TapTarget,
                Effect::AddCounter {
                    kind: CounterKind::Stun,
                    amount: Amount::Fixed(1)
                }
            ],
            targets = Some(TargetReq::one(TargetSpec::Object(
                &Filter::OPPONENT_CREATURE
            )))
        ),
        activated!(
            cost!("{1}{U}", TapSelf),
            &[
                Effect::PutSourceOnTopOfLibrary,
                Effect::ShuffleLibrary {
                    who: PlayerRel::OwnerOfSource
                },
                Effect::ShuffleTargetsIntoOwnersLibraries
            ],
            target = Some(TargetSpec::Object(&TARGET1))
        ),
    ],
);
