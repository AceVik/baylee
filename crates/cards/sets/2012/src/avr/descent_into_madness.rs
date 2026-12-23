//! Descent into Madness — {3}{B}{B} — Enchantment
//! Oracle: At the beginning of your upkeep, put a despair counter on this enchantment, then each player exiles X permanents they control and/or cards from their hand, where X is the number of despair counters on this enchantment.
//! Set: AVR #97 — Avacyn Restored | Scryfall ID: fa016bb7-ad8b-40d5-90db-412a9cf19e4e | Oracle ID: 88d42e0e-3921-4873-a53b-146220341f76
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// As many as there are despair counters, off the battlefield or out of the hand.
static EXILED: GroupChoice = GroupChoice {
    players: PlayerRel::EachPlayer,
    you_choose: false,
    from_you: false,
    picks: &[GroupPick {
        filter: &Filter::Any,
        count: Amount::CountersOnSource(counters::DESPAIR),
        up_to: false,
        or_hand: true,
    }],
    falls_on: FallsOn::Chosen,
    fate: Fate::Exile,
};

card!(
    index = index::DESCENT_INTO_MADNESS,
    oracle_id = "88d42e0e-3921-4873-a53b-146220341f76",
    scryfall_id = "fa016bb7-ad8b-40d5-90db-412a9cf19e4e",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Descent into Madness",
        mana_cost = mana!("{3}{B}{B}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::You
        },
        &[
            Effect::AddCounterSource {
                kind: counters::DESPAIR,
                amount: Amount::Fixed(1)
            },
            Effect::ChooseThenAllAtOnce(&EXILED)
        ]
    ),],
);
