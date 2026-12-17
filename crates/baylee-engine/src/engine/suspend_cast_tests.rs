//! Suspend's cast is a "may" (CR 702.62a): "When the last time counter is
//! removed from this card, if it's exiled, you may play it without paying
//! its mana cost if able. If you don't, it remains exiled." From rules
//! revision 2 the owner is asked (`YesNoPrompt::CastWithoutPaying`, the
//! question rebound and cascade ask); a no, or a card that cannot be cast,
//! leaves it in exile. Below revision 2 the cast began at once with nobody
//! asked, as every record from before the fix played it.

use super::testkit::{
    Duel, basic_forest, card_index, in_hand, keep_mulligans, on_battlefield, pass_until,
    stack_is_empty,
};
use super::*;
use crate::choice::YesNoPrompt;
use crate::zone::{Zone, ZoneLocation, ZonePosition};
use baylee_cards_dsl::CounterKind;
use baylee_core::ids::{CardIndex, ObjectId};
use baylee_core::preset::HouseRules;

const SEED: u64 = 0x5005_0e2d;
const P0: PlayerId = PlayerId::new(0);

type Game = Engine<super::testkit::RegistryLookup>;

/// Lotus Bloom: "Suspend 3—{0}"; an artifact with no target and no cost to
/// pay, so the countdown is the whole story.
fn lotus_bloom() -> CardIndex {
    card_index("04cf02dc-f053-414e-87d8-1537f25bcbf4")
}

/// Phthisis: "Destroy target creature. … Suspend 5—{1}{B}".
fn phthisis() -> CardIndex {
    card_index("530f088d-bfa1-4410-b1aa-ade8abdb2b7a")
}

fn table(revision: u16, hand: &[CardIndex]) -> Game {
    let mut engine = Duel::new(SEED, basic_forest())
        .house_rules(HouseRules {
            rules_revision: revision,
            ..HouseRules::default()
        })
        .hand(0, hand)
        .start();
    keep_mulligans(&mut engine);
    pass_until(&mut engine, |e| {
        e.state().turn.active == P0
            && matches!(e.state().turn.phase, crate::turn::Phase::FirstMain)
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    engine
}

/// Seat 0's Lotus Bloom, suspended in its first main phase at `revision`.
fn suspended_bloom(revision: u16) -> (Game, ObjectId) {
    let mut engine = table(revision, &[lotus_bloom()]);
    let card = in_hand(&engine, P0, lotus_bloom()).expect("Lotus Bloom in hand");
    engine
        .apply(P0, PlayerAction::Suspend { card })
        .expect("Suspend 3—{0} is paid with nothing");
    assert_eq!(
        engine.state().object(card).map(|o| o.zone),
        Some(Zone::Exile)
    );
    (engine, card)
}

/// Passes, attacking and blocking with nothing, until a question other
/// than those is out, and returns it.
fn next_question(engine: &mut Game) -> Pending {
    for _ in 0..400 {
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
    panic!("no question but priority in 400 passes")
}

fn time_counters(engine: &Game, card: ObjectId) -> u16 {
    engine
        .state()
        .object(card)
        .map_or(0, |o| o.counters.get(CounterKind::Time))
}

/// At revision 2 the upkeep that removes the last time counter asks whether
/// to cast the card, and a no leaves it in exile with no counter left: it is
/// no longer suspended (CR 702.62b), so no later upkeep asks again.
#[test]
fn suspend_asks_its_owner_and_a_no_leaves_the_card_in_exile() {
    let (mut engine, card) = suspended_bloom(2);
    let asked = next_question(&mut engine);
    let Pending::YesNo {
        player,
        prompt: YesNoPrompt::CastWithoutPaying { card: offered },
        ..
    } = asked
    else {
        panic!("suspend asks whether to cast the card, got {asked:?}")
    };
    assert_eq!((player, offered), (P0, card), "its owner, about that card");
    assert_eq!(
        engine.state().turn.number,
        7,
        "seat 0's third upkeep after the suspend"
    );
    assert_eq!(time_counters(&engine, card), 0, "the last counter is off");

    engine
        .apply(P0, PlayerAction::YesNo(false))
        .expect("no is an answer");
    assert_eq!(
        engine.state().object(card).map(|o| o.zone),
        Some(Zone::Exile),
        "\"If you don't, it remains exiled\""
    );
    for turn in [8, 9, 10, 11] {
        pass_until(&mut engine, |e| e.state().turn.number == turn);
    }
    assert_eq!(
        engine.state().object(card).map(|o| o.zone),
        Some(Zone::Exile)
    );
    assert!(on_battlefield(&engine, P0, lotus_bloom()).is_none());
}

/// A yes casts it without paying its mana cost, and it resolves onto the
/// battlefield.
#[test]
fn a_yes_casts_the_suspended_card_for_free() {
    let (mut engine, card) = suspended_bloom(2);
    let Pending::YesNo { player, .. } = next_question(&mut engine) else {
        panic!("suspend asks first")
    };
    engine.apply(player, PlayerAction::YesNo(true)).unwrap();
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Stack)
            .contains(&card),
        "cast, and nothing paid for it"
    );
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, P0, lotus_bloom()).is_some());
}

/// A card that cannot be cast is not offered: Phthisis with no creature on
/// the battlefield to target (CR 601.2c) loses its last time counter, nobody
/// is asked anything, and it remains exiled.
#[test]
fn a_suspended_card_with_no_legal_target_is_not_offered() {
    let mut engine = table(2, &[phthisis()]);
    let card = in_hand(&engine, P0, phthisis()).expect("Phthisis in hand");
    {
        let state = engine
            .dev_state_mut(P0)
            .expect("the harness may set boards up");
        state
            .move_object(
                card,
                ZoneLocation::Exile(P0),
                ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .expect("Phthisis goes to exile");
        state
            .object_mut(card)
            .expect("still there")
            .counters
            .set(CounterKind::Time, 1);
    }
    engine.refresh_offer();
    pass_until(&mut engine, |e| e.state().turn.number == 2);
    pass_until(&mut engine, |e| {
        e.state().turn.number == 3 && matches!(e.state().turn.phase, crate::turn::Phase::FirstMain)
    });
    assert_eq!(
        engine.state().object(card).map(|o| o.zone),
        Some(Zone::Exile)
    );
    assert_eq!(time_counters(&engine, card), 0, "its last counter came off");
}

/// `COMPAT(rules_revision 2)`: below the revision the cast begins as the
/// last counter comes off, with nobody asked (`pass_until` stops at any
/// question it does not know, so it would stop at the offer).
#[test]
fn below_revision_2_suspend_casts_without_asking() {
    let (mut engine, _card) = suspended_bloom(1);
    for turn in [3, 5, 7] {
        pass_until(&mut engine, |e| e.state().turn.number >= turn);
    }
    pass_until(&mut engine, |e| {
        on_battlefield(e, P0, lotus_bloom()).is_some() && stack_is_empty(e)
    });
    assert_eq!(engine.state().turn.number, 7);
}
