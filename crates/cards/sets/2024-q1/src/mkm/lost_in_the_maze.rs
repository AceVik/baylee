//! Lost in the Maze — {X}{U}{U} — Enchantment
//! Oracle: Flash
//! Oracle: When this enchantment enters, tap X target creatures. Put a stun counter on each of those creatures you don't control. (If a permanent with a stun counter would become untapped, remove one from it instead.)
//! Oracle: Tapped creatures you control have hexproof.
//! Set: MKM #64 — Murders at Karlov Manor | Scryfall ID: 6308dc62-d945-4761-aa4c-ef8e9271e901 | Oracle ID: 3a024389-91a1-460c-b4e8-3f212d2b8400
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static ONE_OF_THEM_NOT_YOURS: Filter =
    Filter::And(&[Filter::IsRemembered, Filter::Not(&Filter::ControlledByYou)]);

card!(
    index = index::LOST_IN_THE_MAZE,
    oracle_id = "3a024389-91a1-460c-b4e8-3f212d2b8400",
    scryfall_id = "6308dc62-d945-4761-aa4c-ef8e9271e901",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::FLASH,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Lost in the Maze",
        mana_cost = mana!("{X}{U}{U}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[
                Effect::TapTarget,
                Effect::RememberTargetsThen {
                    then: &[Effect::AddCounterFilter {
                        filter: &ONE_OF_THEM_NOT_YOURS,
                        kind: CounterKind::Stun,
                        amount: Amount::Fixed(1)
                    }]
                }
            ],
            targets = Some(TargetReq::x_targets(TargetSpec::Object(&Filter::CREATURE)))
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::Tapped, Filter::ControlledByYou]),
            Modifier::AddKeyword(KeywordSet::HEXPROOF)
        ),
    ],
);
