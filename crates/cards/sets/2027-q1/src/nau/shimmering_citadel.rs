//! Shimmering Citadel — (no cost) — Land
//! Oracle: This land enters tapped.
//! Oracle: {T}: Add {W} or {U}.
//! Oracle: Exhaust — {3}{W}{U}, {T}: You draw two cards and gain 1 life. Put a depletion counter on this land. (Activate each exhaust ability only once.)
//! Set: NAU #260 — Nauctis: The Sunken Realm | Scryfall ID: 5d24978d-05e2-4417-8d4b-3ffd688b1f24 | Oracle ID: e6a4df4b-9670-4b20-b7df-120ded6206e3
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SHIMMERING_CITADEL,
    oracle_id = "e6a4df4b-9670-4b20-b7df-120ded6206e3",
    scryfall_id = "5d24978d-05e2-4417-8d4b-3ffd688b1f24",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Shimmering Citadel",
        types = TypeSet::LAND,
        enter_modifiers = &[EnterModifier::Tapped],
    ),],
    abilities = &[
        mana_ability!(&[Effect::mana_choice(&[ManaColor::White, ManaColor::Blue])]),
        activated!(
            cost!("{3}{W}{U}", TapSelf),
            &[
                Effect::draw(2),
                Effect::gain_life(1),
                Effect::AddCounter {
                    kind: counters::DEPLETION,
                    amount: Amount::Fixed(1)
                }
            ],
            limit = ActivationLimit::Exhaust
        ),
    ],
);
