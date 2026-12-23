//! Rustler Rampage — {W} — Instant
//! Oracle: Spree (Choose one or more additional costs.)
//! Oracle: + {1} — Untap all creatures target player controls.
//! Oracle: + {1} — Target creature gains double strike until end of turn.
//! Set: OTJ #27 — Outlaws of Thunder Junction | Scryfall ID: 33ed7ca3-894b-45f4-a15f-51b6bcd3f474 | Oracle ID: ef0c0f28-e1ee-42a1-9878-95a0ceb0a9fa
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static CREATURE_THEY_CONTROL: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledBy(PlayerRel::Chosen)]);

card!(
    index = index::RUSTLER_RAMPAGE,
    oracle_id = "ef0c0f28-e1ee-42a1-9878-95a0ceb0a9fa",
    scryfall_id = "33ed7ca3-894b-45f4-a15f-51b6bcd3f474",
    color_identity = ColorSet::from_slice(&[Color::White]),
    keywords = KeywordSet::SPREE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Rustler Rampage",
        mana_cost = mana!("{W}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[AbilityDef::ModalSpell {
        choose: ModeCount { min: 1, max: 2 },
        modes: &[
            mode!(
                &[Effect::UntapAll {
                    filter: &CREATURE_THEY_CONTROL
                }],
                targets = Some(TargetReq::one(TargetSpec::AnyPlayer)),
                additional_cost = Some(mana!("{1}"))
            ),
            mode!(
                &[Effect::PumpTarget {
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::DOUBLE_STRIKE,
                    duration: Duration::UntilEndOfTurn
                }],
                targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
                additional_cost = Some(mana!("{1}"))
            )
        ]
    },],
);
