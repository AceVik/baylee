//! Faith's Shield — {W} — Instant
//! Oracle: Target permanent you control gains protection from the color of your choice until end of turn.
//! Oracle: Fateful hour — If you have 5 or less life, instead you and each permanent you control gain protection from the color of your choice until end of turn.
//! Set: DKA #7 — Dark Ascension | Scryfall ID: 65eb5920-3b03-4300-bc77-0fba5e6abe69 | Oracle ID: dd3cc9e5-b99a-429c-baeb-663a7af70081
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static WHITE: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::White]));
static BLUE: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::Blue]));
static BLACK: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::Black]));
static RED: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::Red]));
static GREEN: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::Green]));

// "You and each permanent you control gain protection from" that color "until end
// of turn", one list for each color.
static FROM_WHITE: &[Effect] = &[
    Effect::ModifyFilter {
        filter: &Filter::ControlledByYou,
        controlled_by: None,
        modifier: Modifier::ProtectionFrom(&WHITE),
        duration: Duration::UntilEndOfTurn,
    },
    Effect::continuous(
        &Filter::Any,
        Modifier::PlayerProtectionFrom {
            who: PlayerRel::You,
            from: &WHITE,
        },
        Duration::UntilEndOfTurn,
    ),
];
static FROM_BLUE: &[Effect] = &[
    Effect::ModifyFilter {
        filter: &Filter::ControlledByYou,
        controlled_by: None,
        modifier: Modifier::ProtectionFrom(&BLUE),
        duration: Duration::UntilEndOfTurn,
    },
    Effect::continuous(
        &Filter::Any,
        Modifier::PlayerProtectionFrom {
            who: PlayerRel::You,
            from: &BLUE,
        },
        Duration::UntilEndOfTurn,
    ),
];
static FROM_BLACK: &[Effect] = &[
    Effect::ModifyFilter {
        filter: &Filter::ControlledByYou,
        controlled_by: None,
        modifier: Modifier::ProtectionFrom(&BLACK),
        duration: Duration::UntilEndOfTurn,
    },
    Effect::continuous(
        &Filter::Any,
        Modifier::PlayerProtectionFrom {
            who: PlayerRel::You,
            from: &BLACK,
        },
        Duration::UntilEndOfTurn,
    ),
];
static FROM_RED: &[Effect] = &[
    Effect::ModifyFilter {
        filter: &Filter::ControlledByYou,
        controlled_by: None,
        modifier: Modifier::ProtectionFrom(&RED),
        duration: Duration::UntilEndOfTurn,
    },
    Effect::continuous(
        &Filter::Any,
        Modifier::PlayerProtectionFrom {
            who: PlayerRel::You,
            from: &RED,
        },
        Duration::UntilEndOfTurn,
    ),
];
static FROM_GREEN: &[Effect] = &[
    Effect::ModifyFilter {
        filter: &Filter::ControlledByYou,
        controlled_by: None,
        modifier: Modifier::ProtectionFrom(&GREEN),
        duration: Duration::UntilEndOfTurn,
    },
    Effect::continuous(
        &Filter::Any,
        Modifier::PlayerProtectionFrom {
            who: PlayerRel::You,
            from: &GREEN,
        },
        Duration::UntilEndOfTurn,
    ),
];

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
            then: &[Effect::ChooseOne {
                choices: &[
                    Effect::Sequence(FROM_WHITE),
                    Effect::Sequence(FROM_BLUE),
                    Effect::Sequence(FROM_BLACK),
                    Effect::Sequence(FROM_RED),
                    Effect::Sequence(FROM_GREEN)
                ]
            }],
            otherwise: &[Effect::ProtectionFromChosenColor {
                duration: Duration::UntilEndOfTurn
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::ControlledByYou)))
    ),],
);
