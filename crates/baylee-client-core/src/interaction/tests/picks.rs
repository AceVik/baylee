//! One ordered list of picks and the two ways a player builds it: a click on a candidate, and the aim keys that walk the offer and tick where they stopped. A seat is a pick like a permanent is (CR 115.4), so the offer, the aim and `take_back` run across objects and seats without a seam, and a counted stack of identical tokens takes one click per member instead of asking which one. Refusing a candidate the engine never offered is here; how many picks the question wants is in `bounds`, and an aim that points at a defender or an attacker is in `combat`.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;

#[test]
fn only_offered_targets_can_be_selected() {
    let mut i = interaction(Pending::ChooseTargets {
        player: me(),
        options: vec![obj(1), obj(2)],
        player_options: vec![],
        min: 1,
        max: 1,
        reason: TargetPrompt::Targets,
    });
    assert_eq!(i.toggle(obj(1)), SelectionOutcome::Added);
    // Not in the offered set: the client refuses to even express it.
    assert_eq!(i.toggle(obj(99)), SelectionOutcome::Rejected);
    assert_eq!(i.selected().collect::<Vec<_>>(), vec![obj(1)]);
}

/// "Target player" offers no card, and a question that offers none is not
/// one that takes any: a permanent clicked there was counted as the target
/// ("Selected: 1/1"), took the player's place, and was refused by the engine.
#[test]
fn a_target_player_question_takes_no_card() {
    let mut i = interaction(Pending::ChooseTargets {
        player: me(),
        options: vec![],
        player_options: vec![me(), PlayerId::new(1)],
        min: 1,
        max: 1,
        reason: TargetPrompt::Targets,
    });
    assert!(!i.is_selectable(obj(9)));
    assert_eq!(i.toggle(obj(9)), SelectionOutcome::Rejected);
    assert_eq!(i.toggle_player(PlayerId::new(1)), SelectionOutcome::Added);
    assert_eq!(i.toggle(obj(9)), SelectionOutcome::Rejected);
    assert_eq!(i.picks(), [Pick::Seat(PlayerId::new(1))]);

    // A search that found nothing offers nothing either.
    let mut i = interaction(Pending::ChooseCards {
        player: me(),
        options: vec![],
        min: 0,
        max: 1,
        prompt: ChoicePrompt::Generic,
        total: None,
    });
    assert_eq!(i.toggle(obj(9)), SelectionOutcome::Rejected);

    // The own hand is the one list the engine leaves unsaid.
    let mut i = interaction(Pending::DiscardChoice {
        player: me(),
        count: 1,
    });
    assert_eq!(i.toggle(obj(9)), SelectionOutcome::Added);
}

/// The keyboard's half of a list of cards: one key walks the offer, the
/// other acts where it stopped. Without the second there is no way to
/// answer a search from the keyboard at all — which is how the confirm
/// key came to be doing it, and how a `min: 0` search came to be
/// answered with "nothing" by a player who was passing priority.
#[test]
fn the_focus_keys_can_build_a_whole_answer_on_their_own() {
    let mut i = interaction(Pending::ChooseCards {
        player: me(),
        options: vec![obj(1), obj(2), obj(3)],
        min: 0,
        max: 2,
        prompt: ChoicePrompt::Generic,
        total: None,
    });
    // The focus starts on the first option, so this needs no walk.
    assert_eq!(i.aim(), Some(Pick::Object(obj(1))));
    assert_eq!(i.toggle_focused(), SelectionOutcome::Added);
    assert_eq!(i.selected().collect::<Vec<_>>(), vec![obj(1)]);
    // And it takes back where it ticked, which is what makes a stray
    // press harmless: the same key on the same row undoes it.
    assert_eq!(i.toggle_focused(), SelectionOutcome::Removed);
    assert!(i.selected().next().is_none());
    // Walk, then tick: the pair reaches any row in the list.
    i.cycle_focus(2);
    assert_eq!(i.aim(), Some(Pick::Object(obj(3))));
    assert_eq!(i.toggle_focused(), SelectionOutcome::Added);
    assert_eq!(i.selected().collect::<Vec<_>>(), vec![obj(3)]);
}

/// Every mode that has no focus has nothing to tick, and says so rather
/// than reaching for whatever happens to be first.
#[test]
fn a_question_with_no_focus_ticks_nothing() {
    let mut i = interaction(Pending::Mulligan {
        player: me(),
        taken: 0,
        next_is_free: true,
        can_take: true,
    });
    assert_eq!(i.aim(), None);
    assert_eq!(i.toggle_focused(), SelectionOutcome::Rejected);
}

#[test]
fn a_face_is_a_target_like_any_other() {
    // "Any target" (CR 115.4) spans objects and players, so one prompt
    // has to be answerable with either — or with both, when it takes two.
    let mut i = interaction(Pending::ChooseTargets {
        player: me(),
        options: vec![obj(1)],
        player_options: vec![PlayerId::new(0), PlayerId::new(1)],
        min: 2,
        max: 2,
        reason: TargetPrompt::Targets,
    });
    assert_eq!(i.toggle(obj(1)), SelectionOutcome::Added);
    assert!(!i.can_confirm());
    assert_eq!(i.toggle_player(PlayerId::new(1)), SelectionOutcome::Added);
    assert_eq!(
        i.selected_players().collect::<Vec<_>>(),
        vec![PlayerId::new(1)]
    );
    assert!(i.can_confirm());
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::ChooseTargets {
            objects: vec![obj(1)],
            players: vec![PlayerId::new(1)],
        })
    );
}

/// "Any number of target players": no permanent is on offer, nobody is a
/// legal answer, and the aim keys walk the seats and tick several.
#[test]
fn several_seats_are_ticked_with_the_aim_keys() {
    let seats = [PlayerId::new(0), PlayerId::new(1), PlayerId::new(2)];
    let mut i = interaction(target_choice(vec![], seats.to_vec(), 0, 3));
    let answer = |i: &Interaction| match i.confirm() {
        Some(PlayerAction::ChooseTargets { objects, players }) if objects.is_empty() => players,
        Some(PlayerAction::ChooseObjects { objects }) if objects.is_empty() => Vec::new(),
        other => panic!("not an answer with players: {other:?}"),
    };
    assert_eq!(answer(&i), vec![], "any number may be none");
    assert_eq!(i.aim(), Some(Pick::Seat(seats[0])));
    i.cycle_focus(1);
    assert_eq!(i.toggle_focused(), SelectionOutcome::Added);
    i.cycle_focus(1);
    assert_eq!(i.toggle_focused(), SelectionOutcome::Added);
    assert_eq!(answer(&i), vec![seats[1], seats[2]]);
    // A second tick takes one back; the other stays.
    assert_eq!(i.toggle_focused(), SelectionOutcome::Removed);
    assert_eq!(answer(&i), vec![seats[1]]);
    // "Two target players" holds at two, and one is not enough.
    let mut i = interaction(target_choice(vec![], seats.to_vec(), 2, 2));
    assert_eq!(i.toggle_player(seats[0]), SelectionOutcome::Added);
    assert!(!i.can_confirm());
    assert_eq!(i.toggle_player(seats[2]), SelectionOutcome::Added);
    assert_eq!(i.toggle_player(seats[1]), SelectionOutcome::Full);
    assert_eq!(answer(&i), vec![seats[0], seats[2]]);
}

#[test]
fn a_seat_the_spell_cannot_reach_is_refused() {
    // The tab is a camera control the rest of the time, so a rejection
    // here is what lets the click fall through to the camera.
    let mut i = interaction(Pending::ChooseTargets {
        player: me(),
        options: vec![obj(1)],
        player_options: vec![],
        min: 1,
        max: 1,
        reason: TargetPrompt::Targets,
    });
    assert_eq!(
        i.toggle_player(PlayerId::new(1)),
        SelectionOutcome::Rejected
    );
    i.toggle(obj(1));
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::ChooseObjects {
            objects: vec![obj(1)]
        })
    );
}

// Forty Soldiers are one card on the table, and the question "which four
// of them" has no answer a player could mean differently: they are
// identical. So the stack takes clicks the way a card takes one.
#[test]
fn a_counted_stack_takes_one_click_per_member() {
    let members = [obj(1), obj(2), obj(3), obj(4)];
    let mut i = interaction(target_choice(members.to_vec(), vec![], 1, 2));
    assert_eq!(i.toggle_group(&members), SelectionOutcome::Added);
    assert_eq!(i.toggle_group(&members), SelectionOutcome::Added);
    assert_eq!(i.pick_count(), 2);
    // Past the first, so the first member — the card drawn for the stack —
    // stays with the ones not picked (`pool_order`).
    assert_eq!(
        i.picks(),
        [Pick::Object(obj(2)), Pick::Object(obj(3))],
        "two clicks pick two different Soldiers, not the same one twice"
    );
    assert_eq!(
        i.toggle_group(&members),
        SelectionOutcome::Full,
        "a third pick past `max` is refused, not silently swapped in"
    );
    assert_eq!(i.pick_count(), 2);
}

#[test]
fn a_stack_with_nothing_left_to_pick_takes_the_last_one_back() {
    let members = [obj(1), obj(2)];
    let mut i = interaction(target_choice(members.to_vec(), vec![], 0, 4));
    i.toggle_group(&members);
    i.toggle_group(&members);
    assert_eq!(i.pick_count(), 2);
    // Every member is picked and `max` is not reached, so the click can
    // only mean "one fewer" — which on a stack of one is the toggle it
    // has always been.
    assert_eq!(i.toggle_group(&members), SelectionOutcome::Removed);
    assert_eq!(i.picks(), [Pick::Object(obj(2))], "the newest pick went");
}

// One gesture for the whole card. It fills what the choice still takes and
// stops there, and once nothing more can go in it empties the card again.
#[test]
fn a_whole_stack_is_taken_to_the_choice_s_limit_and_given_back_whole() {
    let members = [obj(1), obj(2), obj(3), obj(4)];
    let mut i = interaction(target_choice(members.to_vec(), vec![], 0, 3));
    assert_eq!(i.toggle_all(&members), SelectionOutcome::Added);
    assert_eq!(i.pick_count(), 3, "stopped at `max`, not past it");
    assert!(
        !i.is_selected(obj(1)),
        "the card drawn for the stack stayed"
    );

    // Nothing more can be added — the answer is full — so the same gesture
    // is the way back, and it is all the way back.
    assert_eq!(i.toggle_all(&members[..3]), SelectionOutcome::Full);
    assert_eq!(i.toggle_all(&members[1..]), SelectionOutcome::Removed);
    assert_eq!(i.pick_count(), 0);
}

#[test]
fn the_aim_walks_the_offer_and_reaches_a_seat() {
    let mut i = interaction(target_choice(
        vec![obj(1), obj(2)],
        vec![PlayerId::new(1)],
        1,
        1,
    ));
    assert_eq!(i.aim(), Some(Pick::Object(obj(1))));
    assert_eq!(i.focus_position(), Some((0, 3)));
    assert_eq!(i.cycle_focus(1), Some(Pick::Object(obj(2))));
    assert_eq!(
        i.cycle_focus(1),
        Some(Pick::Seat(PlayerId::new(1))),
        "a face is a target like a permanent is (CR 115.4), so the aim \
         reaches it without a second key"
    );
    assert_eq!(
        i.cycle_focus(1),
        Some(Pick::Object(obj(1))),
        "and it wraps, so one key covers the whole offer"
    );
}

#[test]
fn a_pick_is_taken_back_one_at_a_time() {
    let mut i = interaction(target_choice(
        vec![obj(1), obj(2)],
        vec![PlayerId::new(1)],
        0,
        3,
    ));
    i.toggle(obj(1));
    i.toggle_player(PlayerId::new(1));
    i.toggle(obj(2));
    assert_eq!(i.take_back(), Some(Pick::Object(obj(2))));
    assert_eq!(
        i.take_back(),
        Some(Pick::Seat(PlayerId::new(1))),
        "objects and seats are one order, or `the last pick` means nothing"
    );
    assert_eq!(i.picks(), [Pick::Object(obj(1))]);
    assert_eq!(i.take_back(), Some(Pick::Object(obj(1))));
    assert_eq!(i.take_back(), None, "and it stops at empty");
}
