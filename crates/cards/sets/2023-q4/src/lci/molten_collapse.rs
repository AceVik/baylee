//! Molten Collapse — {B}{R} — Sorcery
//! Oracle: Choose one. If you descended this turn, you may choose both instead. (You descended if a permanent card was put into your graveyard from anywhere.)
//! Oracle: • Destroy target creature or planeswalker.
//! Oracle: • Destroy target noncreature, nonland permanent with mana value 1 or less.
//! Set: LCI #234 — The Lost Caverns of Ixalan | Scryfall ID: 2487d124-210b-4808-888c-cd0a78aebd90 | Oracle ID: f0d1636e-6f80-44fe-869a-1749ab249815
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static SMALL_PERMANENT: Filter =
    Filter::And(&[Filter::NONCREATURE, Filter::NONLAND, Filter::CmcAtMost(1)]);

card!(
    index = index::MOLTEN_COLLAPSE,
    oracle_id = "f0d1636e-6f80-44fe-869a-1749ab249815",
    scryfall_id = "2487d124-210b-4808-888c-cd0a78aebd90",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Molten Collapse",
        mana_cost = mana!("{B}{R}"),
        types = TypeSet::SORCERY,
        modes_instead = Some(ModesInstead {
            condition: Condition::DescendedThisTurn,
            choose: ModeCount { min: 1, max: 2 }
        }),
    ),],
    abilities = &[AbilityDef::ModalSpell {
        modes: &[
            mode!(
                &[Effect::destroy(TargetSpec::Object(
                    &Filter::CREATURE_OR_PLANESWALKER
                ))],
                targets = Some(TargetReq::one(TargetSpec::Object(
                    &Filter::CREATURE_OR_PLANESWALKER
                )))
            ),
            mode!(
                &[Effect::destroy(TargetSpec::Object(&SMALL_PERMANENT))],
                targets = Some(TargetReq::one(TargetSpec::Object(&SMALL_PERMANENT)))
            )
        ],
        choose: ModeCount::ONE
    },],
);
