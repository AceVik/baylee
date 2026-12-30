//! Epic Fight as rules revision 7 holds it: its target had to be the player's
//! own, though the card does not say whose. Fixed in revision 8
//! (`COMPAT(rules_revision 8)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::EPIC_FIGHT,
    oracle_id = "4bdfc580-de51-445b-b170-8c6832e44704",
    scryfall_id = "d521b80b-4b0b-4d69-bd95-4c83feaf2145",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Epic Fight",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[AbilityDef::ModalSpell {
        choose: ModeCount { min: 1, max: 2 },
        modes: &[
            mode!(
                &[Effect::PumpTarget {
                    power: Amount::TargetPower,
                    toughness: Amount::TargetToughness,
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                }],
                targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
            ),
            mode!(
                &[Effect::Fight {
                    fighter: TargetSlot::First,
                    foe: TargetSlot::Second
                }],
                targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE))),
                second_targets = Some(TargetReq::one(TargetSpec::Object(
                    &Filter::OPPONENT_CREATURE
                )))
            )
        ]
    },],
);
