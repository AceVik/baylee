//! Ooze Flux — {3}{G} — Enchantment
//! Oracle: {1}{G}, Remove one or more +1/+1 counters from among creatures you control: Create an X/X green Ooze creature token, where X is the number of +1/+1 counters removed this way.
//! Set: GTC #128 — Gatecrash | Scryfall ID: e9554369-7961-4cea-9da0-a1235805a26a | Oracle ID: 631d0de7-4810-4bc3-b86b-8e2505ed91f4
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

card!(
    index = index::OOZE_FLUX,
    oracle_id = "631d0de7-4810-4bc3-b86b-8e2505ed91f4",
    scryfall_id = "e9554369-7961-4cea-9da0-a1235805a26a",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Ooze Flux",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[activated!(
        cost!(
            "{1}{G}",
            RemoveAnyCounterX {
                kind: Some(CounterKind::P1P1),
                filter: &Filter::CREATURE
            }
        ),
        &[Effect::CreateTokenSized {
            token: &generated_tokens::OOZE_X_X_GREEN,
            amount: Amount::Fixed(1),
            power: Amount::X,
            toughness: Amount::X,
            who: PlayerRel::You,
            tapped: false,
            attacking: false,
            haste_until_eot: false,
            cleanup: CopyCleanup::None
        }],
        x_value = ActivationX::AtLeast(1)
    ),],
);
