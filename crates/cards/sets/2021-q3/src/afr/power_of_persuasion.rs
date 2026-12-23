//! Power of Persuasion — {2}{U} — Sorcery
//! Oracle: Choose target creature an opponent controls, then roll a d20.
//! Oracle: 1—9 | Return it to its owner's hand.
//! Oracle: 10—19 | Its owner puts it on their choice of the top or bottom of their library.
//! Oracle: 20 | Gain control of it until the end of your next turn.
//! Set: AFR #67 — Adventures in the Forgotten Realms | Scryfall ID: 8d84cb72-d0a0-4af0-aded-47e5fb7addef | Oracle ID: 5c615c99-77b7-4bea-9286-1e8d257153fb
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::POWER_OF_PERSUASION,
    oracle_id = "5c615c99-77b7-4bea-9286-1e8d257153fb",
    scryfall_id = "8d84cb72-d0a0-4af0-aded-47e5fb7addef",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Power of Persuasion",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::RollDice {
                count: Amount::Fixed(1),
                sides: 20,
                modifier: 0
            },
            Effect::IfDieRollInRange {
                min: 1,
                max: 9,
                then: &[Effect::bounce(TargetSpec::Object(
                    &Filter::OPPONENT_CREATURE
                ))],
                otherwise: &[Effect::IfDieRollInRange {
                    min: 10,
                    max: 19,
                    then: &[Effect::OwnerPutsOnTopOrBottom {
                        target: TargetSpec::Object(&Filter::OPPONENT_CREATURE)
                    }],
                    otherwise: &[Effect::GainControlEx {
                        target: TargetSpec::Object(&Filter::OPPONENT_CREATURE),
                        to: PlayerRel::You,
                        duration: Duration::UntilEndOfYourNextTurn,
                        untap: false,
                        haste_until_eot: false
                    }]
                }]
            },
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(
            &Filter::OPPONENT_CREATURE
        )))
    ),],
);
