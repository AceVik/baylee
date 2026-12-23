//! Faith's Shield — {W} — Instant
//! Oracle: Target permanent you control gains protection from the color of your choice until end of turn.
//! Oracle: Fateful hour — If you have 5 or less life, instead you and each permanent you control gain protection from the color of your choice until end of turn.
//! Set: DKA #7 — Dark Ascension | Scryfall ID: 65eb5920-3b03-4300-bc77-0fba5e6abe69 | Oracle ID: dd3cc9e5-b99a-429c-baeb-663a7af70081
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::FAITH_S_SHIELD,
    oracle_id = "dd3cc9e5-b99a-429c-baeb-663a7af70081",
    scryfall_id = "65eb5920-3b03-4300-bc77-0fba5e6abe69",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Faith's Shield",
        mana_cost = mana!("{W}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::IfCondition {
            condition: Condition::LifeAtMost(5),
            then: &[
                Effect::ChooseColor,
                Effect::GrantProtectionFromChosenColorUntilEot {
                    filter: &Filter::ControlledByYou
                },
                Effect::continuous(
                    &Filter::Any,
                    Modifier::PlayerProtectionFrom {
                        who: PlayerRel::You,
                        from: &Filter::ChosenColor
                    },
                    Duration::UntilEndOfTurn
                )
            ],
            otherwise: &[Effect::ProtectionFromChosenColor {
                duration: Duration::UntilEndOfTurn
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::ControlledByYou)))
    ),],
);
