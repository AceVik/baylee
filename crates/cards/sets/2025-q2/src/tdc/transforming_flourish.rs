//! Transforming Flourish — {2}{R} — Instant
//! Oracle: Demonstrate (When you cast this spell, you may copy it. If you do, choose an opponent to also copy it. Players may choose new targets for their copies.)
//! Oracle: Destroy target artifact or creature you don't control. If that permanent is destroyed this way, its controller exiles cards from the top of their library until they exile a nonland card, then they may cast that card without paying its mana cost.
//! Set: TDC #39 — Tarkir: Dragonstorm Commander | Scryfall ID: 914fdddb-cf66-4631-94e7-ce682a99fcf8 | Oracle ID: 9fb7e7ca-ad2f-4677-859c-7a9adf8fb5fd
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static NOT_YOURS: Filter = Filter::And(&[
    Filter::ARTIFACT_OR_CREATURE,
    Filter::Not(&Filter::ControlledByYou),
]);

card!(
    index = index::TRANSFORMING_FLOURISH,
    oracle_id = "9fb7e7ca-ad2f-4677-859c-7a9adf8fb5fd",
    scryfall_id = "914fdddb-cf66-4631-94e7-ce682a99fcf8",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::DEMONSTRATE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Transforming Flourish",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::destroy(TargetSpec::Object(&NOT_YOURS)),
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::ThisWay(ThisWay::Destroyed(&Filter::Any)),
                    1
                ),
                then: &[Effect::RevealUntilThen {
                    library: PlayerRel::ControllerOfTarget,
                    filter: &Filter::NONLAND,
                    count: Amount::Fixed(1),
                    max_revealed: None,
                    exile_while_revealing: true,
                    found: RevealUntilFound::Exile,
                    rest: RevealUntilRest::Exile,
                    then: &[Effect::Play {
                        source: PlaySource::Subject(TargetSpec::EventObject),
                        filter: &Filter::Any,
                        controller: PlayerRel::ControllerOfTarget,
                        count: PlayCount::One,
                        cost: PlayCostMode::WithoutPayingManaCost,
                        cast_only: true,
                        copy: false,
                        exile_instead_of_graveyard: false,
                        optional: true
                    }]
                }],
                otherwise: &[]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&NOT_YOURS)))
    ),],
);
