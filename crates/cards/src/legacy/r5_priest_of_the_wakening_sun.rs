//! Priest of the Wakening Sun as rules revision 5 holds it: its "you may" was
//! asked twice, one question inside the other. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COST1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::DINOSAUR),
]);

static SEARCH2: Filter = Filter::HasSubtype(subtypes::creature::DINOSAUR);

card!(
    index = index::PRIEST_OF_THE_WAKENING_SUN,
    oracle_id = "cc11efa2-27ca-4745-8178-31576539512a",
    scryfall_id = "051dc73e-f04a-4901-b0ed-3b33c33ac72f",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Priest of the Wakening Sun",
        mana_cost = mana!("{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::CLERIC],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::MayDo {
                effects: &[Effect::PlayerMayPayCostThen {
                    player: PlayerRel::You,
                    cost: &CostPart::RevealFromHand(&COST1),
                    effect: &Effect::gain_life(2)
                }]
            }]
        ),
        activated!(
            cost!("{3}{W}{W}", SacrificeSelf),
            &[Effect::SearchLibrary {
                filter: &SEARCH2,
                finds: &[Find::HAND],
                optional: false
            }]
        ),
    ],
);
