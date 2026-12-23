//! Outmuscle — {3}{G} — Sorcery
//! Oracle: Put a +1/+1 counter on target creature you control, then it fights target creature you don't control. (Each deals damage equal to its power to the other.)
//! Oracle: Adamant — If at least three green mana was spent to cast this spell, the creature you control gains indestructible until end of turn.
//! Set: ELD #170 — Throne of Eldraine | Scryfall ID: 40d0ddcc-e6df-4fe1-9ac9-f895885ccc84 | Oracle ID: 185d84f4-6095-46ef-917f-3d662a86aa81
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static NOT_YOURS: Filter = f!(not_yours CREATURE);

card!(
    index = index::OUTMUSCLE,
    oracle_id = "185d84f4-6095-46ef-917f-3d662a86aa81",
    scryfall_id = "40d0ddcc-e6df-4fe1-9ac9-f895885ccc84",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Outmuscle",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            },
            Effect::Fight {
                fighter: TargetSlot::First,
                foe: TargetSlot::Second
            },
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::ManaColorSpentToCast(ManaColor::Green),
                    3
                ),
                then: &[Effect::PumpTargetSlot {
                    slot: TargetSlot::First,
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::INDESTRUCTIBLE,
                    duration: Duration::UntilEndOfTurn
                }],
                otherwise: &[]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE))),
        second_targets = Some(TargetReq::one(TargetSpec::Object(&NOT_YOURS)))
    ),],
);
