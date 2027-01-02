//! "You may cast this card" of suspend's last ability and of rebound's, in a
//! copy of that ability: you are whoever controls the copy (CR 109.5,
//! 707.10), and the card is its owner's all the same.

use super::divided_triggers::{RIG, rig};
use super::*;
use crate::choice::YesNoPrompt;
use crate::turn::Step;
use crate::zone::{Zone, ZoneLocation};
use baylee_cards_dsl::prelude::spell;

const BEAST: u32 = 99_760;
const DRAUGHT: u32 = 99_761;

/// The card in my exile whose last suspend or rebound ability is on the
/// stack, and the other player with a copy of it above.
fn copied(suspend: bool) -> (Bench, ObjectId) {
    static SUSPENDS: &[AbilityDef] = &[AbilityDef::Suspend {
        counters: 1,
        cost: ManaCost::ZERO,
    }];
    static GAINS: &[AbilityDef] = &[spell!(&[Effect::gain_life(2)])];
    let index = if suspend { BEAST } else { DRAUGHT };
    let mut engine = bench_now(
        760,
        vec![
            card(
                BEAST,
                creature_face("Late Beast", "{9}", 3, 3),
                KeywordSet::EMPTY,
                SUSPENDS,
            ),
            card(
                DRAUGHT,
                face("Second Draught", "{0}", TypeSet::SORCERY),
                KeywordSet::REBOUND,
                GAINS,
            ),
            rig(),
        ],
        [Seat::default().holding(&[index]), Seat::with(&[RIG])],
    );
    to_main(&mut engine, me());
    let held = the(&engine, ZoneLocation::Hand(me()), index);
    let action = if suspend {
        PlayerAction::Suspend { card: held }
    } else {
        PlayerAction::CastSpell { card: held }
    };
    engine.apply(me(), action).expect("it is offered");
    settle(&mut engine, me());
    let turn = engine.state().turn.number;
    walk_until(&mut engine, |e| {
        e.state().turn.number > turn
            && e.state().turn.active == me()
            && e.state().turn.step == Step::Upkeep
            && !e.state().zones.stack_is_empty()
            && e.state()
                .object(held)
                .is_some_and(|o| o.counters.get(baylee_cards_dsl::CounterKind::Time) == 0)
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == them())
    });
    let ability = engine.state().zones.list(ZoneLocation::Stack)[0];
    let rig = the(&engine, ZoneLocation::Battlefield, RIG);
    activate(&mut engine, them(), rig, 2);
    engine
        .apply(
            them(),
            PlayerAction::ChooseTargets {
                objects: vec![ability],
                players: vec![],
            },
        )
        .expect("the ability is a target");
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    (engine, held)
}

/// Who is asked whether to cast `card` for nothing.
#[track_caller]
fn asked(engine: &Bench, card: ObjectId) -> PlayerId {
    let Pending::YesNo {
        player,
        prompt: YesNoPrompt::CastWithoutPaying { card: about },
        ..
    } = engine.pending().clone()
    else {
        panic!("a free cast is offered: {:?}", engine.pending())
    };
    assert_eq!(about, card);
    player
}

/// The copy's controller casts the card, and the original no longer finds it.
#[test]
fn the_controller_of_the_copy_casts_the_card() {
    for suspend in [true, false] {
        let (mut engine, card) = copied(suspend);
        assert_eq!(asked(&engine, card), them());
        engine.apply(them(), PlayerAction::YesNo(true)).unwrap();
        let spell = engine.state().object(card).unwrap();
        assert_eq!(
            (spell.zone, spell.controller, spell.owner),
            (Zone::Stack, them(), me())
        );
        // The original asks nobody: this walk answers no question.
        settle(&mut engine, me());
        let card = engine.state().object(card).unwrap();
        if suspend {
            assert_eq!(
                (card.zone, card.controller),
                (Zone::Battlefield, them()),
                "suspend"
            );
            assert!(card.characteristics().keywords.contains(KeywordSet::HASTE));
        } else {
            // Cast from exile, it does not rebound again (CR 702.88a).
            assert_eq!(card.zone, Zone::Graveyard, "rebound");
            assert!(
                engine
                    .state()
                    .zones
                    .contains(card.id, ZoneLocation::Graveyard(me()))
            );
            assert_eq!((life(&engine, me()), life(&engine, them())), (22, 22));
        }
    }
}

/// Declined, the card is still there for the original, whose controller is
/// asked in turn.
#[test]
fn a_declined_copy_leaves_the_card_to_the_original() {
    for suspend in [true, false] {
        let (mut engine, card) = copied(suspend);
        assert_eq!(asked(&engine, card), them());
        engine.apply(them(), PlayerAction::YesNo(false)).unwrap();
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::YesNo { .. })
        });
        assert_eq!(asked(&engine, card), me());
        engine.apply(me(), PlayerAction::YesNo(true)).unwrap();
        assert_eq!(engine.state().object(card).unwrap().controller, me());
    }
}
