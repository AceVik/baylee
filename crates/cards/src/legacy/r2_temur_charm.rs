//! Temur Charm as rules revision 2 holds it: the definition the reader wrote
//! before reader rules this file had not been regenerated through, until the
//! full run of 17.12.2026. Fixed in revision 3 (`COMPAT(rules_revision 3)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

static TARGET1: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::ControlledByYou)]);

static EFFECT2: Filter = Filter::And(&[Filter::CREATURE, Filter::PowerAtMost(3)]);

card!(
    index = index::TEMUR_CHARM,
    oracle_id = "418bc6c8-972b-4f07-aac0-8d003b9c1b17",
    scryfall_id = "009c5aac-194f-4b95-8f69-cc74aa15c3a5",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Red, Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Temur Charm",
        mana_cost = mana!("{G}{U}{R}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[AbilityDef::ModalSpell {
        choose: ModeCount::ONE,
        modes: &[
            mode!(
                &[
                    Effect::PumpTarget {
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(1),
                        keywords: KeywordSet::EMPTY,
                        duration: Duration::UntilEndOfTurn
                    },
                    Effect::Fight {
                        fighter: TargetSlot::First,
                        foe: TargetSlot::Second
                    }
                ],
                targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE))),
                second_targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
            ),
            mode!(
                &[Effect::PlayerMayPayOr {
                    player: PlayerRel::ControllerOfTarget,
                    mana: Amount::Fixed(3),
                    effect: &Effect::CounterTargetSpell
                }],
                targets = Some(TargetReq::one(TargetSpec::Spell(&Filter::Any)))
            ),
            mode!(&[Effect::continuous(
                &EFFECT2,
                Modifier::AddKeyword(KeywordSet::CANT_BLOCK),
                Duration::UntilEndOfTurn
            )])
        ]
    },],
);
