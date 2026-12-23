//! Auntie Ool, Cursewretch — {1}{B}{R}{G} — Legendary Creature — Goblin Warlock
//! Oracle: Ward—Blight 2. (To blight 2, a player puts two -1/-1 counters on a creature they control.)
//! Oracle: Whenever one or more -1/-1 counters are put on a creature, draw a card if you control that creature. If you don't control it, its controller loses 1 life.
//! Set: ECC #2 — Lorwyn Eclipsed Commander | Scryfall ID: 9a2e4252-9fbc-4d43-8935-db2cafaa7b5f | Oracle ID: e3cd53c1-86bd-4177-adb0-a1fa693b44c6
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::AUNTIE_OOL_CURSEWRETCH,
    oracle_id = "e3cd53c1-86bd-4177-adb0-a1fa693b44c6",
    scryfall_id = "9a2e4252-9fbc-4d43-8935-db2cafaa7b5f",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Auntie Ool, Cursewretch",
        mana_cost = mana!("{1}{B}{R}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::GOBLIN, subtypes::creature::WARLOCK],
        power = Some(4),
        toughness = Some(4)
    )],
    abilities = &[
        triggered!(
            Trigger::Ward,
            &[Effect::PlayerMayPayCostOr {
                player: PlayerRel::ControllerOfTarget,
                cost: &CostPart::PutCounterOnOther {
                    filter: &Filter::YOUR_CREATURE,
                    kind: CounterKind::M1M1,
                    n: 2
                },
                effect: &Effect::CounterTargetSpellOrAbility
            }]
        ),
        triggered!(
            Trigger::CountersPlaced {
                filter: &Filter::CREATURE,
                kind: CounterKind::M1M1,
                by: PlayerRel::EachPlayer,
                first_this_turn: false
            },
            &[Effect::IfCondition {
                condition: Condition::ObjectMatches {
                    what: &TargetSpec::EventObject,
                    filter: &Filter::ControlledByYou
                },
                then: &[Effect::draw(1)],
                otherwise: &[Effect::LoseLife {
                    amount: Amount::Fixed(1),
                    target: PlayerRel::ControllerOfEvent
                }]
            }]
        )
    ],
);
