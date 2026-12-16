//! A creature pressed before its defender (`attack::Lead`). At a table of
//! several opponents a declaration starts aimed at the first of them in
//! seat order, which nobody chose: a creature pressed first went there, and
//! the planeswalker or player pressed next only moved the aim. Each test
//! sits the attacker in the second chair of five, so the unchosen aim is
//! the first chair's, as it was for every attacker but that one.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;

const ATTACKER: PlayerId = PlayerId::new(1);

fn walker(id: u32) -> Defender {
    Defender::Planeswalker(obj(id))
}

/// Five seats, the attacker second: the four others in seat order, then a
/// planeswalker of the third seat's and one of the fifth's, as the engine
/// lists them (`combat::defender_options`).
fn five_seats(attackers: Vec<ObjectId>) -> Interaction {
    Interaction::new(
        Pending::ChooseAttackers {
            alone: Vec::new(),
            minimum_required: None,
            player: ATTACKER,
            attackers,
            defenders: vec![seat(0), seat(2), seat(3), seat(4), walker(350), walker(450)],
            required: Vec::new(),
            limits: Vec::new(),
        },
        ATTACKER,
    )
}

/// What confirming sends now; a declaration always has an answer, if only
/// the empty one.
fn declared(i: &Interaction) -> PlayerAction {
    i.confirm().expect("an attack declaration always confirms")
}

fn attacks(pairs: &[(ObjectId, Defender)]) -> PlayerAction {
    PlayerAction::DeclareAttackers {
        attackers: pairs.to_vec(),
    }
}

#[test]
fn a_creature_pressed_before_a_planeswalker_attacks_the_planeswalker() {
    let mut i = five_seats(vec![obj(110)]);
    assert_eq!(i.combat_focus(), CombatFocus::Defender(seat(0)));
    assert_eq!(i.toggle(obj(110)), SelectionOutcome::Added);
    assert_eq!(i.toggle(obj(350)), SelectionOutcome::Added);
    assert_eq!(
        i.assignment(obj(110)),
        Some(CombatFocus::Defender(walker(350))),
        "the planeswalker pressed after the creature is what it attacks"
    );
    assert_eq!(declared(&i), attacks(&[(obj(110), walker(350))]));
}

/// Each creature pressed, then its defender: none of them one defender late.
#[test]
fn each_creature_goes_to_the_defender_pressed_after_it() {
    let mut i = five_seats(vec![obj(110), obj(111)]);
    i.toggle(obj(110));
    assert_eq!(i.toggle_player(PlayerId::new(3)), SelectionOutcome::Added);
    i.toggle(obj(111));
    assert_eq!(i.toggle_player(PlayerId::new(0)), SelectionOutcome::Added);
    assert_eq!(
        declared(&i),
        attacks(&[(obj(110), seat(3)), (obj(111), seat(0))])
    );
}

/// Several creatures, then one defender: all of them go there, a stack
/// sent whole or the list's "all" alike.
#[test]
fn creatures_pressed_together_follow_one_defender() {
    let mut i = five_seats(vec![obj(110), obj(111), obj(112)]);
    i.toggle_all(&[obj(110), obj(111)]);
    i.edit_attack(AttackOption::Aim(walker(450)));
    assert!(i.edit_attack(AttackOption::AddRemaining));
    i.toggle_player(PlayerId::new(2));
    assert_eq!(
        declared(&i),
        attacks(&[
            (obj(111), walker(450)),
            (obj(110), walker(450)),
            (obj(112), seat(2)),
        ])
    );
}

/// Aiming first stays what it was: a defender chosen with nothing waiting
/// is the aim, and creatures sent at it do not move with the next one.
#[test]
fn aiming_first_still_splits_an_attack() {
    let mut i = five_seats(vec![obj(110), obj(111), obj(112)]);
    i.toggle(obj(350));
    i.toggle(obj(110));
    i.toggle(obj(111));
    i.toggle_player(PlayerId::new(4));
    i.toggle(obj(112));
    assert_eq!(
        declared(&i),
        attacks(&[
            (obj(110), walker(350)),
            (obj(111), walker(350)),
            (obj(112), seat(4)),
        ])
    );
}

/// A defender pressed after a creature was placed, before any new creature,
/// aims the next one and moves nothing already sent (review of 16.12.2026).
/// It used to carry the placed creature along: the player who sent A at the
/// second seat and then pressed the third to aim B there lost A's attack on
/// the second seat without a word. Pressing A again where the aim now is
/// still moves it, and once more withdraws it.
#[test]
fn a_defender_pressed_after_a_placed_creature_moves_nothing_already_sent() {
    let mut i = five_seats(vec![obj(110), obj(111)]);
    i.toggle(obj(110));
    assert_eq!(i.toggle_player(PlayerId::new(2)), SelectionOutcome::Added);
    assert_eq!(i.toggle_player(PlayerId::new(3)), SelectionOutcome::Added);
    assert_eq!(
        i.assignment(obj(110)),
        Some(CombatFocus::Defender(seat(2))),
        "the third seat pressed aims; it does not take the second seat's attack"
    );
    i.toggle(obj(111));
    assert_eq!(
        declared(&i),
        attacks(&[(obj(110), seat(2)), (obj(111), seat(3))])
    );
    // The way to change a placed creature's defender is to press it again.
    assert_eq!(i.toggle(obj(110)), SelectionOutcome::Added);
    assert_eq!(
        declared(&i),
        attacks(&[(obj(110), seat(3)), (obj(111), seat(3))])
    );
    assert_eq!(i.toggle(obj(110)), SelectionOutcome::Removed);
    assert_eq!(declared(&i), attacks(&[(obj(111), seat(3))]));
}

/// The aim keys are a defender choice like a press, but one that walks:
/// a run of steps carries the waiting creature to wherever it stops, and
/// Undo takes a carried creature back with its aim, step by step.
#[test]
fn the_aim_key_walks_a_waiting_creature_and_undo_takes_it_back() {
    let mut i = five_seats(vec![obj(110)]);
    i.toggle(obj(110));
    assert_eq!(i.cycle_focus(1), Some(Pick::Seat(PlayerId::new(2))));
    assert_eq!(i.cycle_focus(1), Some(Pick::Seat(PlayerId::new(3))));
    assert_eq!(i.assignment(obj(110)), Some(CombatFocus::Defender(seat(3))));
    assert!(i.undo_last_edit());
    assert_eq!(i.assignment(obj(110)), Some(CombatFocus::Defender(seat(2))));
    assert!(i.undo_last_edit());
    assert_eq!(i.assignment(obj(110)), Some(CombatFocus::Defender(seat(0))));
    // Back where it was before any defender was chosen: still waiting.
    i.toggle(obj(450));
    assert_eq!(declared(&i), attacks(&[(obj(110), walker(450))]));
}

/// Walked four steps to the third seat's planeswalker, the creature attacks
/// the planeswalker the aim names, not the seat its first step met. A press
/// ends the walk: the defender pressed next aims and moves it nowhere, and
/// a walk begun after that carries nothing.
#[test]
fn a_creature_walked_to_its_defender_attacks_where_the_walk_stops() {
    let mut i = five_seats(vec![obj(110), obj(111)]);
    i.toggle(obj(110));
    for _ in 0..4 {
        i.cycle_focus(1);
    }
    assert_eq!(i.combat_focus(), CombatFocus::Defender(walker(350)));
    assert_eq!(
        i.assignment(obj(110)),
        Some(CombatFocus::Defender(walker(350)))
    );
    i.toggle_player(PlayerId::new(2));
    i.cycle_focus(1);
    i.toggle(obj(111));
    assert_eq!(
        declared(&i),
        attacks(&[(obj(110), walker(350)), (obj(111), seat(3))])
    );
}

/// A creature the rules keep from the defender pressed stays where it was
/// and keeps waiting, so the next defender it may attack still takes it;
/// the one that defender took stays placed there.
#[test]
fn a_waiting_creature_the_rules_keep_from_a_defender_stays_waiting() {
    let mut i = Interaction::new(
        Pending::ChooseAttackers {
            alone: Vec::new(),
            minimum_required: None,
            player: ATTACKER,
            attackers: vec![obj(110), obj(111)],
            defenders: vec![seat(0), seat(2), walker(350)],
            required: Vec::new(),
            limits: vec![baylee_engine::choice::AttackLimit {
                creature: obj(111),
                defenders: vec![seat(0), seat(2)],
            }],
        },
        ATTACKER,
    );
    i.toggle(obj(110));
    i.toggle(obj(111));
    i.toggle(obj(350));
    assert_eq!(
        i.assignment(obj(110)),
        Some(CombatFocus::Defender(walker(350)))
    );
    assert_eq!(i.assignment(obj(111)), Some(CombatFocus::Defender(seat(0))));
    i.toggle_player(PlayerId::new(2));
    assert_eq!(
        declared(&i),
        attacks(&[(obj(110), walker(350)), (obj(111), seat(2))])
    );
}

/// A seat is aimed at only where the engine offers it: the attacker's own
/// chair is no defender, and pressing it changes nothing.
#[test]
fn only_an_offered_seat_is_aimed_at() {
    let mut i = five_seats(vec![obj(110)]);
    i.toggle(obj(110));
    assert_eq!(i.toggle_player(ATTACKER), SelectionOutcome::Rejected);
    assert_eq!(
        i.toggle_player(PlayerId::new(7)),
        SelectionOutcome::Rejected
    );
    assert_eq!(i.combat_focus(), CombatFocus::Defender(seat(0)));
    assert_eq!(i.toggle_player(PlayerId::new(4)), SelectionOutcome::Added);
    assert_eq!(declared(&i), attacks(&[(obj(110), seat(4))]));
}

/// One player to attack is a choice already made: a duel with a
/// planeswalker keeps the aim model, so a creature sent at the player stays
/// there when the planeswalker is aimed at for the next one.
#[test]
fn a_duel_aims_as_it_always_did() {
    let mut i = interaction(attack_choice(
        vec![obj(1), obj(2)],
        vec![seat(1), walker(50)],
    ));
    i.toggle(obj(1));
    i.toggle(obj(50));
    i.toggle(obj(2));
    assert_eq!(
        declared(&i),
        attacks(&[(obj(1), seat(1)), (obj(2), walker(50))])
    );
}

/// Withdrawing every attacker leaves nothing waiting, and calling the
/// declaration off puts the aim back where nobody chose it.
#[test]
fn withdrawing_and_calling_off_forget_what_was_waiting() {
    let mut i = five_seats(vec![obj(110), obj(111)]);
    i.toggle(obj(110));
    i.edit_attack(AttackOption::WithdrawAll);
    i.toggle(obj(350));
    i.toggle(obj(111));
    i.toggle_player(PlayerId::new(2));
    assert_eq!(declared(&i), attacks(&[(obj(111), walker(350))]));
    i.cancel();
    i.toggle(obj(110));
    i.toggle(obj(450));
    assert_eq!(declared(&i), attacks(&[(obj(110), walker(450))]));
}

/// The same question asked again (a view re-sent whole) keeps the draft,
/// its aim and what waits; a different question starts over.
#[test]
fn an_attack_asked_again_keeps_its_draft() {
    let mut i = five_seats(vec![obj(110), obj(111)]);
    i.toggle(obj(350));
    i.toggle(obj(110));
    i.toggle(obj(111));
    i.toggle(obj(111));
    let again = Interaction::new_keeping(i.pending().clone(), ATTACKER, Some(&i));
    assert_eq!(again.assignments(), i.assignments());
    assert_eq!(again.combat_focus(), CombatFocus::Defender(walker(350)));

    let mut waiting = five_seats(vec![obj(110)]);
    waiting.toggle(obj(110));
    let mut again = Interaction::new_keeping(waiting.pending().clone(), ATTACKER, Some(&waiting));
    again.toggle(obj(450));
    assert_eq!(declared(&again), attacks(&[(obj(110), walker(450))]));

    let fewer = Interaction::new_keeping(
        five_seats(vec![obj(111)]).pending().clone(),
        ATTACKER,
        Some(&i),
    );
    assert_eq!(fewer.declared(), 0, "other creatures, another question");
    assert_eq!(fewer.combat_focus(), CombatFocus::Defender(seat(0)));

    // Once sent it is an answer: the same question after it (a refusal, a
    // second combat with the same creatures) starts with nothing declared.
    i.mark_sent();
    let anew = Interaction::new_keeping(i.pending().clone(), ATTACKER, Some(&i));
    assert_eq!(
        anew.declared(),
        0,
        "a sent declaration is never offered again"
    );
    assert_eq!(anew.combat_focus(), CombatFocus::Defender(seat(0)));
}
