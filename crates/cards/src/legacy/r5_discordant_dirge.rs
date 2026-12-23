//! Discordant Dirge as rules revision 5 holds it: played in part, with a
//! printed sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`).
//! A verbatim copy of the definition from before the fix, so a record from
//! before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::DISCORDANT_DIRGE,
    oracle_id = "edd4741b-3ee6-421a-8bac-d60736755356",
    scryfall_id = "d48e753c-ba11-4aa3-9a73-584f8a7538f5",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Partial(
        "Choosing up to the verse-counter count of cards from the privately inspected hand to discard is unsupported; only the optional verse counters and private hand inspection are implemented.",
    ),
    faces = &[face!(
        name = "Discordant Dirge",
        mana_cost = mana!("{3}{B}{B}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You,
            },
            &[Effect::MayDo {
                effects: &[Effect::AddCounter {
                    kind: counters::VERSE,
                    amount: Amount::Fixed(1),
                }],
            }],
        ),
        activated!(
            cost!("{B}", SacrificeSelf),
            &[
                // NOT SUPPORTED: choose up to X privately inspected cards to discard.
                Effect::LookAtChosenHand,
            ],
            target = Some(TargetSpec::AnyOpponent),
        ),
    ],
);
