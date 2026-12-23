//! Will of the Sultai — {4}{G} — Sorcery
//! Oracle: Choose one. If you control a commander as you cast this spell, you may choose both instead.
//! Oracle: • Target player mills three cards. Return all land cards from your graveyard to the battlefield tapped.
//! Oracle: • Put X +1/+1 counters on target creature, where X is the number of lands you control. It gains trample until end of turn.
//! Set: TDC #49 — Tarkir: Dragonstorm Commander | Scryfall ID: 37155f69-1d72-4fcb-80b3-548b7d78f9ec | Oracle ID: 951a0e34-e610-477f-b441-6680df55a29b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::WILL_OF_THE_SULTAI,
    oracle_id = "951a0e34-e610-477f-b441-6680df55a29b",
    scryfall_id = "37155f69-1d72-4fcb-80b3-548b7d78f9ec",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Will of the Sultai",
        mana_cost = mana!("{4}{G}"),
        types = TypeSet::SORCERY,
        modes_instead = Some(ModesInstead {
            condition: Condition::ControlCount(&Filter::COMMANDER_YOU_CONTROL, 1),
            choose: ModeCount { min: 1, max: 2 }
        }),
    ),],
    abilities = &[AbilityDef::ModalSpell {
        modes: &[
            mode!(
                &[
                    Effect::Mill {
                        amount: Amount::Fixed(3),
                        target: PlayerRel::Chosen
                    },
                    Effect::YourGraveyardToBattlefield {
                        filter: &Filter::LAND,
                        tapped: true
                    }
                ],
                targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
            ),
            mode!(
                &[
                    Effect::AddCounter {
                        kind: CounterKind::P1P1,
                        amount: Amount::CountOf {
                            filter: &Filter::YOUR_LAND,
                            zone: ZoneSel::Battlefield
                        }
                    },
                    Effect::PumpTarget {
                        power: Amount::Fixed(0),
                        toughness: Amount::Fixed(0),
                        keywords: KeywordSet::TRAMPLE,
                        duration: Duration::UntilEndOfTurn
                    }
                ],
                targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
            )
        ],
        choose: ModeCount::ONE
    },],
);
