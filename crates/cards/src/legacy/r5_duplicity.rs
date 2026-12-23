//! Duplicity as rules revision 5 holds it: played in part. Fixed in revision
//! 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::DUPLICITY,
    oracle_id = "01072a45-ab1c-4d19-b493-76cf4aae351e",
    scryfall_id = "d529cb33-292d-40e3-8cfe-db5eeb0d711e",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Partial(
        "Exiles the top five cards of your library face down when it enters and makes you discard a card at the beginning of your end step; the upkeep hand/linked-exile swap trigger and the control-loss trigger putting exiled cards into their owner's graveyard are not yet modeled."
    ),
    faces = &[face!(
        name = "Duplicity",
        mana_cost = mana!("{3}{U}{U}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[
                Effect::ExileTopFaceDownLinked,
                Effect::ExileTopFaceDownLinked,
                Effect::ExileTopFaceDownLinked,
                Effect::ExileTopFaceDownLinked,
                Effect::ExileTopFaceDownLinked,
            ],
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::You,
            },
            &[Effect::DiscardForPlayers {
                who: PlayerRel::You,
                count: 1,
            }],
        ),
    ],
);
