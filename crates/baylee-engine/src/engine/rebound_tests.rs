//! Rebound's cast is a "may" (CR 702.88a): "at the beginning of your next
//! upkeep, you may cast this card from exile without paying its mana cost."
//! The delayed trigger is not optional, the cast is. From rules revision 2
//! the owner is asked (`YesNoPrompt::CastWithoutPaying`, the question
//! cascade's cast asks); a no, or a card that cannot be cast, leaves it in
//! exile. Below revision 2 the cast began at once with nobody asked, as every
//! record from before the fix played it (report 01a27b0ee69b: an Ephemerate
//! asked its target at its owner's upkeep with no way to decline).

use super::testkit::{
    Duel, card_index, cast_from_hand, keep_mulligans, on_battlefield, pass_until, quiet_creature,
    stack_is_empty,
};
use super::*;
use crate::choice::YesNoPrompt;
use crate::zone::{Zone, ZoneLocation, ZonePosition};
use baylee_core::ids::{CardIndex, ObjectId};
use baylee_core::preset::HouseRules;

const SEED: u64 = 0x02e8_0b0d;
const P0: PlayerId = PlayerId::new(0);

type Game = Engine<super::testkit::RegistryLookup>;

/// Ephemerate: "Exile target creature you control, then return it to the
/// battlefield under its owner's control. Rebound".
fn ephemerate() -> CardIndex {
    card_index("0fd57894-b917-41c8-a394-360d1d31b236")
}

fn plains() -> CardIndex {
    card_index("bc71ebf6-2056-41f7-be35-b2e5c34afa99")
}

/// Seat 0's Ephemerate, cast from hand on its one creature in its first
/// main phase and resolved at `revision`: the card is in exile with its
/// rebound waiting for seat 0's next upkeep.
fn rebounding(revision: u16) -> (Game, ObjectId) {
    let mut engine = Duel::new(SEED, plains())
        .house_rules(HouseRules {
            rules_revision: revision,
            ..HouseRules::default()
        })
        .battlefield(0, &[plains(), quiet_creature()])
        .hand(0, &[ephemerate()])
        .start();
    keep_mulligans(&mut engine);
    pass_until(&mut engine, |e| {
        e.state().turn.active == P0
            && matches!(e.state().turn.phase, crate::turn::Phase::FirstMain)
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    let creature = on_battlefield(&engine, P0, quiet_creature()).expect("seat 0's creature");
    cast_from_hand(&mut engine, P0, ephemerate());
    engine
        .apply(
            P0,
            PlayerAction::ChooseTargets {
                objects: vec![creature],
                players: vec![],
            },
        )
        .expect("the creature is targeted");
    pass_until(&mut engine, stack_is_empty);
    let card = exiled_ephemerate(&engine).expect("Ephemerate is exiled with rebound");
    (engine, card)
}

fn exiled_ephemerate(engine: &Game) -> Option<ObjectId> {
    engine
        .state()
        .zones
        .list(ZoneLocation::Exile(P0))
        .iter()
        .copied()
        .find(|id| {
            engine
                .state()
                .object(*id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index == ephemerate()))
        })
}

/// Passes, attacking and blocking with nothing, until a question other
/// than those is out, and returns it.
fn next_question(engine: &mut Game) -> Pending {
    for _ in 0..200 {
        match engine.pending().clone() {
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                    .unwrap();
            }
            Pending::ChooseBlockers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareBlockers { blockers: vec![] })
                    .unwrap();
            }
            other => return other,
        }
    }
    panic!("no question but priority in 200 passes")
}

/// At revision 2 the owner's next upkeep asks whether to cast the card, and
/// a no leaves it in exile for good: the next upkeep after that asks nothing.
#[test]
fn rebound_asks_its_owner_and_a_no_leaves_the_card_in_exile() {
    let (mut engine, card) = rebounding(2);
    let turn = engine.state().turn.number;

    let asked = next_question(&mut engine);
    let Pending::YesNo {
        player,
        prompt: YesNoPrompt::CastWithoutPaying { card: offered },
        ..
    } = asked
    else {
        panic!("rebound asks whether to cast the card, got {asked:?}")
    };
    assert_eq!((player, offered), (P0, card), "its owner, about that card");
    assert_eq!(engine.state().turn.active, P0);
    assert_eq!(engine.state().turn.number, turn + 2, "seat 0's next turn");
    assert!(
        matches!(engine.state().turn.step, crate::turn::Step::Upkeep),
        "at the beginning of the upkeep"
    );

    engine
        .apply(P0, PlayerAction::YesNo(false))
        .expect("no is an answer");
    assert_eq!(
        engine.state().object(card).map(|o| o.zone),
        Some(Zone::Exile),
        "a card not cast stays in exile"
    );
    for later in 3..=5 {
        pass_until(&mut engine, |e| e.state().turn.number == turn + later);
    }
    assert_eq!(
        exiled_ephemerate(&engine),
        Some(card),
        "still in exile, the same object, and never asked about again"
    );
}

/// A yes casts it without paying its mana cost: its target is asked, and
/// the spell, cast from exile rather than a hand, goes to the graveyard as
/// it resolves (its rebound only applies to a cast from hand).
#[test]
fn a_yes_casts_the_rebounding_card_for_free() {
    let (mut engine, card) = rebounding(2);
    let Pending::YesNo { player, .. } = next_question(&mut engine) else {
        panic!("rebound asks first")
    };
    engine.apply(player, PlayerAction::YesNo(true)).unwrap();
    let Pending::ChooseTargets {
        player, options, ..
    } = engine.pending().clone()
    else {
        panic!("the cast asks its target: {:?}", engine.pending())
    };
    assert_eq!(player, P0);
    let creature = on_battlefield(&engine, P0, quiet_creature()).expect("the creature is back");
    assert_eq!(options, vec![creature]);
    engine
        .apply(
            P0,
            PlayerAction::ChooseTargets {
                objects: vec![creature],
                players: vec![],
            },
        )
        .unwrap();
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Stack)
            .contains(&card),
        "cast, and nothing paid for it"
    );
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().object(card).map(|o| o.zone),
        Some(Zone::Graveyard)
    );
}

/// A card that cannot be cast is not offered: with no creature left to
/// target (CR 601.2c) the upkeep asks nothing and the card stays in exile.
#[test]
fn a_rebounding_card_with_no_legal_target_is_not_offered() {
    let (mut engine, card) = rebounding(2);
    let creature = on_battlefield(&engine, P0, quiet_creature()).expect("the creature is back");
    engine
        .dev_state_mut(P0)
        .expect("the harness may set boards up")
        .move_object(
            creature,
            ZoneLocation::Graveyard(P0),
            ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .expect("the creature leaves");
    engine.refresh_offer();
    let turn = engine.state().turn.number;
    pass_until(&mut engine, |e| e.state().turn.number == turn + 1);
    pass_until(&mut engine, |e| {
        e.state().turn.number == turn + 2
            && matches!(e.state().turn.phase, crate::turn::Phase::FirstMain)
    });
    assert_eq!(exiled_ephemerate(&engine), Some(card));
}

/// `COMPAT(rules_revision 2)`: below the revision the cast begins at the
/// upkeep with nobody asked, its target the first question.
#[test]
fn below_revision_2_rebound_casts_without_asking() {
    let (mut engine, card) = rebounding(1);
    let asked = next_question(&mut engine);
    let Pending::ChooseTargets { player, .. } = asked else {
        panic!("revision 1 goes straight to the target, got {asked:?}")
    };
    assert_eq!(player, P0);
    assert!(
        matches!(engine.state().turn.step, crate::turn::Step::Upkeep),
        "at the upkeep"
    );
    let _ = card;
}
