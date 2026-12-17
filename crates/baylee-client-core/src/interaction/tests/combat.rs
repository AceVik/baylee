//! `ChooseAttackers` and `ChooseBlockers`, the two choices that are a *pairing* rather than a selection: a declaration is a creature plus the thing it is pointed at, and the focus supplies the second half so that a tap on the table is enough. Pinned here: a tap declares rather than merely lighting a card up, re-declaring moves an attacker instead of duplicating it, a pairing the rules forbid is refused by the client instead of being sent and bounced, declaring nothing is a valid answer, and cancel forgets the declarations and the aim together. The generic selection list is not read in these two modes at all, so bounds, offers and `take_back` are in `bounds` and `picks`.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;

#[test]
fn declaring_attackers_checks_both_the_creature_and_the_defender() {
    let mut i = interaction(attack_choice(vec![obj(1), obj(2)], vec![seat(1)]));

    assert!(!i.declare_attacker(obj(9), seat(1)), "not a candidate");
    assert!(!i.declare_attacker(obj(1), seat(7)), "not a defender");
    assert!(i.declare_attacker(obj(1), seat(1)));

    assert_eq!(
        i.confirm(),
        Some(PlayerAction::DeclareAttackers {
            attackers: vec![(obj(1), seat(1))]
        })
    );
}

#[test]
fn re_declaring_an_attacker_replaces_its_defender_rather_than_duplicating() {
    let mut i = interaction(attack_choice(vec![obj(1)], vec![seat(1), seat(2)]));
    i.declare_attacker(obj(1), seat(1));
    i.declare_attacker(obj(1), seat(2));
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::DeclareAttackers {
            attackers: vec![(obj(1), seat(2))]
        })
    );
}

#[test]
fn declaring_no_attackers_is_a_valid_answer() {
    let i = interaction(attack_choice(vec![obj(1)], vec![seat(1)]));
    assert!(i.can_confirm());
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::DeclareAttackers { attackers: vec![] })
    );
}

#[test]
fn blockers_must_block_an_actual_attacker() {
    let mut i = interaction(Pending::ChooseBlockers {
        demands: Vec::new(),
        player: me(),
        attacker: PlayerId::new(1),
        blockers: vec![BlockOption {
            blocker: obj(10),
            attackers: vec![obj(1)],
        }],
        capacity: Vec::new(),
        obeying: Vec::new(),
        bounds: Vec::new(),
    });
    assert!(!i.declare_blocker(obj(10), obj(99)));
    assert!(i.declare_blocker(obj(10), obj(1)));
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::DeclareBlockers {
            blockers: vec![(obj(10), obj(1))]
        })
    );
}

/// The blocks a requirement asks for (CR 509.1c) start chosen, one blocker
/// on two attackers included, and confirming sends them as they are.
#[test]
fn the_blocks_a_requirement_asks_for_start_chosen() {
    let obeying = vec![(obj(10), obj(1)), (obj(10), obj(2))];
    let i = interaction(Pending::ChooseBlockers {
        demands: Vec::new(),
        player: me(),
        attacker: PlayerId::new(1),
        blockers: vec![BlockOption {
            blocker: obj(10),
            attackers: vec![obj(1), obj(2)],
        }],
        capacity: vec![baylee_engine::choice::BlockCapacity {
            blocker: obj(10),
            most: None,
        }],
        obeying: obeying.clone(),
        bounds: Vec::new(),
    });
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::DeclareBlockers { blockers: obeying })
    );
}

// The bug this whole pairing model exists to close: tapping a creature in
// combat pushed it onto the generic selection list, which `confirm` never
// reads for these two modes. A player could light up their entire board
// and still declare no attackers — the client looked like it had combat
// and did not.
#[test]
fn tapping_a_creature_in_combat_actually_declares_it() {
    let mut i = interaction(attack_choice(vec![obj(1), obj(2)], vec![seat(1)]));
    assert_eq!(i.toggle(obj(1)), SelectionOutcome::Added);
    assert!(i.is_selected(obj(1)), "a declared attacker reads as chosen");
    assert_eq!(i.declared(), 1);
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::DeclareAttackers {
            attackers: vec![(obj(1), seat(1))]
        })
    );
}

#[test]
fn tapping_a_declared_attacker_again_calls_it_off() {
    let mut i = interaction(attack_choice(vec![obj(1)], vec![seat(1)]));
    i.toggle(obj(1));
    assert_eq!(i.toggle(obj(1)), SelectionOutcome::Removed);
    assert!(!i.is_selected(obj(1)));
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::DeclareAttackers { attackers: vec![] })
    );
}

#[test]
fn a_table_with_one_defender_needs_no_aiming_at_all() {
    // The two-player case has to cost nothing: one thing to attack, and
    // the focus already on it before the player touches anything.
    let i = interaction(attack_choice(vec![obj(1)], vec![seat(1)]));
    assert_eq!(i.combat_focus(), CombatFocus::Defender(seat(1)));
}

#[test]
fn attacks_go_where_the_focus_points_and_the_focus_can_be_moved() {
    let mut i = interaction(attack_choice(
        vec![obj(1), obj(2)],
        vec![seat(1), seat(2), Defender::Planeswalker(obj(50))],
    ));
    // Two players to attack: the first aim is the engine's order, not a
    // choice, until the player makes it one (`attack::Lead`).
    assert_eq!(i.toggle_player(PlayerId::new(1)), SelectionOutcome::Added);
    i.toggle(obj(1));
    assert_eq!(i.cycle_focus(1), Some(Pick::Seat(PlayerId::new(2))));
    i.toggle(obj(2));
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::DeclareAttackers {
            attackers: vec![(obj(1), seat(1)), (obj(2), seat(2))]
        }),
        "two attackers, two different seats"
    );
    // And it wraps in both directions, so one key is enough to reach
    // every defender at a four-player table.
    assert_eq!(i.cycle_focus(-1), Some(Pick::Seat(PlayerId::new(1))));
    assert_eq!(
        i.cycle_focus(-1),
        Some(Pick::Object(obj(50))),
        "stepping back past the start wraps round"
    );
}

#[test]
fn tapping_a_planeswalker_aims_at_it() {
    let walker = Defender::Planeswalker(obj(50));
    let mut i = interaction(attack_choice(vec![obj(1)], vec![seat(1), walker]));
    // A pointer should never have to find a cycle key: the thing being
    // attacked is on the table and can be tapped.
    assert_eq!(i.toggle(obj(50)), SelectionOutcome::Added);
    assert_eq!(i.combat_focus(), CombatFocus::Defender(walker));
    i.toggle(obj(1));
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::DeclareAttackers {
            attackers: vec![(obj(1), walker)]
        })
    );
    assert_eq!(i.assignment(obj(1)), Some(CombatFocus::Defender(walker)));
}

/// Report 24: a creature sent at one defender and pressed again with the aim
/// on another is sent where the aim is now, not withdrawn. Old code removed
/// the pairing on the second press whatever the aim, so `toggle` answered
/// `Removed`, `assignment` was `None` and `confirm` declared nothing.
#[test]
fn pressing_a_sent_creature_with_the_aim_elsewhere_sends_it_there() {
    let walker = Defender::Planeswalker(obj(50));
    let mut i = interaction(attack_choice(vec![obj(1)], vec![seat(1), walker]));
    assert_eq!(i.toggle(obj(1)), SelectionOutcome::Added);
    assert_eq!(i.assignment(obj(1)), Some(CombatFocus::Defender(seat(1))));

    // Aim at the planeswalker (tapping it sets the focus), press the
    // creature again.
    i.toggle(obj(50));
    assert_eq!(i.combat_focus(), CombatFocus::Defender(walker));
    assert_eq!(i.toggle(obj(1)), SelectionOutcome::Added);
    assert_eq!(i.assignment(obj(1)), Some(CombatFocus::Defender(walker)));
    assert_eq!(i.declared(), 1, "moved, not duplicated");
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::DeclareAttackers {
            attackers: vec![(obj(1), walker)]
        })
    );
}

/// Pressed once more with the aim unchanged, the creature comes back out
/// (the other half of report 24's rule: only one aimed where it already
/// goes is withdrawn).
#[test]
fn pressing_a_sent_creature_with_the_aim_where_it_goes_withdraws_it() {
    let walker = Defender::Planeswalker(obj(50));
    let mut i = interaction(attack_choice(vec![obj(1)], vec![seat(1), walker]));
    i.toggle(obj(50));
    assert_eq!(i.toggle(obj(1)), SelectionOutcome::Added);
    assert_eq!(i.toggle(obj(1)), SelectionOutcome::Removed);
    assert_eq!(i.assignment(obj(1)), None);
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::DeclareAttackers { attackers: vec![] })
    );
}

#[test]
fn blocks_are_paired_with_the_attacker_in_focus() {
    let mut i = interaction(block_choice(vec![
        BlockOption {
            blocker: obj(10),
            attackers: vec![obj(1), obj(2)],
        },
        BlockOption {
            blocker: obj(11),
            attackers: vec![obj(2)],
        },
    ]));
    assert_eq!(i.combat_focus(), CombatFocus::Attacker(obj(1)));
    i.toggle(obj(10));
    // Tap the second attacker to aim at it, then the blocker for it.
    assert_eq!(i.toggle(obj(2)), SelectionOutcome::Added);
    assert_eq!(i.combat_focus(), CombatFocus::Attacker(obj(2)));
    i.toggle(obj(11));
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::DeclareBlockers {
            blockers: vec![(obj(10), obj(1)), (obj(11), obj(2))]
        })
    );
}

#[test]
fn a_block_the_rules_forbid_is_refused_rather_than_sent() {
    // Evasion is a pairing question — a flier is a legal blocker and
    // still not a legal block — so the client must not send it and wait
    // for the engine to bounce it.
    let mut i = interaction(block_choice(vec![
        BlockOption {
            blocker: obj(10),
            attackers: vec![obj(1)],
        },
        BlockOption {
            blocker: obj(11),
            attackers: vec![obj(2)],
        },
    ]));
    assert_eq!(i.combat_focus(), CombatFocus::Attacker(obj(1)));
    assert_eq!(
        i.toggle(obj(11)),
        SelectionOutcome::Rejected,
        "obj(11) may only block obj(2)"
    );
    assert_eq!(i.declared(), 0);
    // The same creature against the attacker it *can* block goes through.
    i.cycle_focus(1);
    assert_eq!(i.toggle(obj(11)), SelectionOutcome::Added);
}

#[test]
fn calling_off_combat_forgets_the_declarations_and_the_aim() {
    let mut i = interaction(attack_choice(vec![obj(1)], vec![seat(1), seat(2)]));
    i.cycle_focus(1);
    i.toggle(obj(1));
    i.cancel();
    assert_eq!(i.declared(), 0);
    assert_eq!(i.combat_focus(), CombatFocus::Defender(seat(1)));
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::DeclareAttackers { attackers: vec![] })
    );
}

#[test]
fn a_creature_that_cannot_attack_is_refused() {
    let mut i = interaction(attack_choice(vec![obj(1)], vec![seat(1)]));
    assert_eq!(i.toggle(obj(99)), SelectionOutcome::Rejected);
    assert_eq!(i.declared(), 0);
}

#[test]
fn cancelling_clears_a_selection_and_any_declarations() {
    let mut i = interaction(attack_choice(vec![obj(1)], vec![seat(1)]));
    i.declare_attacker(obj(1), seat(1));
    i.cancel();
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::DeclareAttackers { attackers: vec![] })
    );
}

#[test]
fn a_creature_that_cannot_block_the_aimed_attacker_is_not_offered() {
    // The one place aiming changes what is *offered*: `BlockOption` is
    // per blocker, so a flier in the focus leaves the ground with nothing
    // to answer. Lighting it anyway invites a click `toggle` then refuses.
    let mut i = interaction(block_choice(vec![
        BlockOption {
            blocker: obj(10),
            attackers: vec![obj(1)],
        },
        BlockOption {
            blocker: obj(11),
            attackers: vec![obj(2)],
        },
    ]));
    assert_eq!(i.combat_focus(), CombatFocus::Attacker(obj(1)));
    assert!(i.is_selectable(obj(10)));
    assert!(
        !i.is_selectable(obj(11)),
        "obj(11) may only block obj(2), which is not what is aimed at"
    );
    assert!(i.is_selectable(obj(2)), "an attacker is always aimable");
    i.cycle_focus(1);
    assert!(i.is_selectable(obj(11)));
    assert!(!i.is_selectable(obj(10)));
}

// Twelve Soldiers are one card until some of them are declared, and a
// declaration is what splits them (`board::Proposal`). So a click on the
// undeclared card sends one more, a click on the declared card takes one
// back, and neither is ever the same Soldier twice.
#[test]
fn a_stack_of_attackers_is_a_pool_a_click_draws_from() {
    let soldiers: Vec<ObjectId> = (1..=5).map(obj).collect();
    let mut i = interaction(attack_choice(soldiers.clone(), vec![seat(1)]));

    assert_eq!(i.toggle_group(&soldiers), SelectionOutcome::Added);
    assert_eq!(i.toggle_group(&soldiers), SelectionOutcome::Added);
    assert_eq!(
        i.assignments(),
        vec![
            (obj(2), CombatFocus::Defender(seat(1))),
            (obj(3), CombatFocus::Defender(seat(1))),
        ],
        "two clicks, two Soldiers, and the card drawn for the stack stays home"
    );

    // The declared two are a card of their own now, drawn as the first of
    // them; a click there takes the newest back and leaves that one.
    let declared = [obj(2), obj(3)];
    assert_eq!(i.toggle_group(&declared), SelectionOutcome::Removed);
    assert!(i.is_selected(obj(2)) && !i.is_selected(obj(3)));

    // And the whole card in one gesture, each paired with the focus.
    let home = [obj(1), obj(3), obj(4), obj(5)];
    assert_eq!(i.toggle_all(&home), SelectionOutcome::Added);
    assert_eq!(i.declared(), 5);
    assert_eq!(i.toggle_all(&soldiers), SelectionOutcome::Removed);
    assert_eq!(i.declared(), 0);
}

// Blocking draws from a stack the same way, and stops where the rules do: a
// whole card of blockers put in front of an attacker only some of them may
// block is cut at the first that may not, not sent for the engine to bounce.
#[test]
fn a_stack_of_blockers_fills_in_front_of_the_focus_as_far_as_it_may() {
    let wall = |blocker: u32, attackers: Vec<ObjectId>| BlockOption {
        blocker: obj(blocker),
        attackers,
    };
    // Eleven can block only the other attacker — a flier in the focus, say.
    let mut i = interaction(block_choice(vec![
        wall(12, vec![obj(1)]),
        wall(13, vec![obj(1)]),
        wall(11, vec![obj(2)]),
    ]));
    assert_eq!(i.combat_focus(), CombatFocus::Attacker(obj(1)));
    let blockers = [obj(11), obj(12), obj(13)];
    assert_eq!(i.toggle_group(&blockers), SelectionOutcome::Added);
    assert_eq!(
        i.assignments(),
        vec![(obj(12), CombatFocus::Attacker(obj(1)))]
    );
    assert_eq!(i.toggle_all(&blockers), SelectionOutcome::Added);
    assert_eq!(
        i.assignments(),
        vec![
            (obj(12), CombatFocus::Attacker(obj(1))),
            (obj(13), CombatFocus::Attacker(obj(1))),
        ],
        "the one that may not block the focus was left out, not sent"
    );
}

#[test]
fn explicit_attack_controls_preserve_split_attacks_and_withdraw_individually() {
    let walker = Defender::Planeswalker(obj(80));
    let mut i = interaction(attack_choice(
        (1..=50).map(obj).collect(),
        vec![seat(1), seat(2), walker],
    ));
    let original_options = i.attack_options();
    assert!(i.edit_attack(AttackOption::Aim(seat(1))));
    assert!(i.edit_attack(AttackOption::Toggle(obj(1))));
    assert!(i.edit_attack(AttackOption::Aim(seat(2))));
    assert!(i.edit_attack(AttackOption::AddRemaining));
    assert_eq!(i.declared(), 50);
    assert_eq!(i.assignment(obj(1)), Some(CombatFocus::Defender(seat(1))));
    assert_eq!(i.assignment(obj(50)), Some(CombatFocus::Defender(seat(2))));
    i.edit_attack(AttackOption::AddRemaining);
    assert_eq!(
        i.declared(),
        50,
        "bulk addition never duplicates or withdraws"
    );
    i.edit_attack(AttackOption::Toggle(obj(1)));
    i.edit_attack(AttackOption::Aim(walker));
    i.edit_attack(AttackOption::Toggle(obj(1)));
    assert_eq!(i.assignment(obj(1)), Some(CombatFocus::Defender(walker)));
    assert_eq!(
        i.attack_options(),
        original_options,
        "row identities stay stable"
    );
    i.edit_attack(AttackOption::WithdrawAll);
    assert_eq!(i.declared(), 0);
    assert_eq!(i.combat_focus(), CombatFocus::Defender(walker));
    assert!(!i.edit_attack(AttackOption::Aim(seat(9))));
    assert!(!i.edit_attack(AttackOption::Toggle(obj(99))));
}

#[test]
fn attack_controls_work_in_a_duel_but_never_for_another_seat_or_prompt() {
    let pending = attack_choice(vec![obj(1)], vec![seat(1)]);
    let mut other = Interaction::new(pending.clone(), PlayerId::new(1));
    assert!(other.attack_options().is_empty());
    assert!(!other.edit_attack(AttackOption::AddRemaining));
    let mut mine = interaction(pending);
    mine.edit_attack(AttackOption::AddRemaining);
    assert_eq!(
        mine.confirm(),
        Some(PlayerAction::DeclareAttackers {
            attackers: vec![(obj(1), seat(1))]
        })
    );
    mine.edit_attack(AttackOption::WithdrawAll);
    assert!(mine.can_confirm());
    let mut blockers = interaction(block_choice(vec![]));
    assert!(blockers.attack_options().is_empty());
    assert!(!blockers.edit_attack(AttackOption::WithdrawAll));
}

// ------------------------------------------------- the block list (report 31)

/// Attackers 1 (on the ground) and 2 (a flier); blocker 10 blocks only the
/// first, 11 (reach) either, 12 only the flier.
fn two_attackers_three_blockers() -> Interaction {
    interaction(block_choice(vec![
        BlockOption {
            blocker: obj(10),
            attackers: vec![obj(1)],
        },
        BlockOption {
            blocker: obj(11),
            attackers: vec![obj(1), obj(2)],
        },
        BlockOption {
            blocker: obj(12),
            attackers: vec![obj(2)],
        },
    ]))
}

/// The list is what the table would light: a creature that cannot block the
/// attacker in aim has no row, and moving the aim changes the rows.
#[test]
fn block_rows_list_every_attacker_then_only_the_blockers_that_may_block_the_aimed_one() {
    let mut i = two_attackers_three_blockers();
    assert_eq!(
        i.block_rows(),
        vec![
            BlockRow::Aim(obj(1)),
            BlockRow::Aim(obj(2)),
            BlockRow::Toggle(obj(10)),
            BlockRow::Toggle(obj(11)),
        ],
        "aiming at the ground attacker: 12 may only block the flier and has no row"
    );
    assert_eq!(i.block_aim(), Some(obj(1)));

    assert!(i.edit_block(BlockRow::Aim(obj(2))));
    assert_eq!(i.block_aim(), Some(obj(2)), "the Aim row moved the aim");
    assert_eq!(
        i.block_rows(),
        vec![
            BlockRow::Aim(obj(1)),
            BlockRow::Aim(obj(2)),
            BlockRow::Toggle(obj(11)),
            BlockRow::Toggle(obj(12)),
        ],
        "aiming at the flier: 10 cannot block it and lost its row"
    );
}

/// A row is the table's own click: the first adds the block in front of the
/// aimed attacker, the second takes it back.
#[test]
fn a_toggle_row_blocks_the_aimed_attacker_and_a_second_one_takes_it_back() {
    let mut i = two_attackers_three_blockers();
    assert_eq!(i.blocking(obj(10)), None);

    assert!(i.edit_block(BlockRow::Toggle(obj(10))));
    assert_eq!(
        i.blocking(obj(10)),
        Some(obj(1)),
        "the block is in front of the attacker in aim"
    );
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::DeclareBlockers {
            blockers: vec![(obj(10), obj(1))]
        })
    );

    assert!(i.edit_block(BlockRow::Toggle(obj(10))));
    assert_eq!(i.blocking(obj(10)), None, "the same row took it back");
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::DeclareBlockers { blockers: vec![] })
    );
}

/// Once a creature blocks, aiming elsewhere must not hide it: its row stays,
/// or the block could not be taken back without re-aiming.
#[test]
fn a_creature_already_blocking_keeps_its_row_while_another_attacker_is_aimed() {
    let mut i = two_attackers_three_blockers();
    assert!(i.edit_block(BlockRow::Toggle(obj(10))));
    assert!(i.edit_block(BlockRow::Aim(obj(2))));

    assert_eq!(i.block_aim(), Some(obj(2)));
    assert!(
        i.block_rows().contains(&BlockRow::Toggle(obj(10))),
        "10 blocks attacker 1 and cannot block 2, yet its take-back row must stay: {:?}",
        i.block_rows()
    );
    assert!(i.edit_block(BlockRow::Toggle(obj(10))));
    assert_eq!(
        i.blocking(obj(10)),
        None,
        "the row took back the block on attacker 1, not a new one on 2"
    );
    assert!(
        !i.block_rows().contains(&BlockRow::Toggle(obj(10))),
        "with the block gone and the aim on the flier, 10 has no row again"
    );
}

/// A row the list does not offer is refused, and the draft stays as it was.
#[test]
fn a_block_row_that_is_not_offered_is_refused_and_changes_nothing() {
    let mut i = two_attackers_three_blockers();
    let before = i.block_rows();

    assert!(
        !i.edit_block(BlockRow::Toggle(obj(12))),
        "12 may only block the flier, which is not in aim"
    );
    assert!(!i.edit_block(BlockRow::Toggle(obj(99))), "not a creature");
    assert!(!i.edit_block(BlockRow::Aim(obj(99))), "not an attacker");
    assert!(
        !i.edit_block(BlockRow::Aim(obj(10))),
        "a blocker is no attacker to aim at"
    );

    assert_eq!(i.block_aim(), Some(obj(1)), "the aim did not move");
    assert_eq!(i.blocking(obj(12)), None);
    assert_eq!(i.block_rows(), before);
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::DeclareBlockers { blockers: vec![] }),
        "nothing was declared"
    );
}

/// Another seat's question is not this seat's list, and neither is any other
/// question.
#[test]
fn block_rows_are_empty_for_another_seat_and_for_any_other_question() {
    let others = Interaction::new(
        block_choice(vec![BlockOption {
            blocker: obj(10),
            attackers: vec![obj(1)],
        }]),
        PlayerId::new(1),
    );
    assert!(
        others.block_rows().is_empty(),
        "the question is player 0's, this seat is player 1"
    );
    let mut others = others;
    assert!(
        !others.edit_block(BlockRow::Toggle(obj(10))),
        "no row, so no edit"
    );
    assert_eq!(others.blocking(obj(10)), None);

    let attacking = interaction(attack_choice(vec![obj(1)], vec![seat(1)]));
    assert!(
        attacking.block_rows().is_empty(),
        "declaring attackers has no block list"
    );
}

#[test]
fn single_capacity_blocker_reaims_between_attackers_and_enforces_must_block_on_confirm() {
    let mut i = interaction(Pending::ChooseBlockers {
        player: me(),
        attacker: PlayerId::new(1),
        blockers: vec![BlockOption {
            blocker: obj(10),
            attackers: vec![obj(1), obj(2)],
        }],
        capacity: Vec::new(),
        obeying: vec![(obj(10), obj(1))],
        demands: vec![
            baylee_engine::choice::BlockDemand {
                blocker: obj(10),
                attacker: obj(1),
                count: 1,
            },
            baylee_engine::choice::BlockDemand {
                blocker: obj(10),
                attacker: obj(2),
                count: 1,
            },
        ],
        bounds: Vec::new(),
    });
    assert!(i.can_confirm());
    // Aim at attacker 2 and press blocker 10 once: re-aims onto attacker 2!
    assert_eq!(i.toggle(obj(2)), SelectionOutcome::Added);
    assert_eq!(i.toggle(obj(10)), SelectionOutcome::Added);
    assert_eq!(i.blocking(obj(10)), Some(obj(2)));
    assert!(
        i.can_confirm(),
        "blocking attacker 2 also satisfies 1 demand"
    );
    // Press blocker 10 again while still aimed at attacker 2: withdraws block,
    // which now violates `AnswerFault::MustBlock` so `can_confirm()` is false!
    assert_eq!(i.toggle(obj(10)), SelectionOutcome::Removed);
    assert!(!i.can_confirm());
    assert_eq!(i.confirm(), None);
}

#[test]
fn multi_capacity_blocker_adds_up_to_its_limit_before_reporting_full() {
    let mut i = interaction(Pending::ChooseBlockers {
        player: me(),
        attacker: PlayerId::new(1),
        blockers: vec![BlockOption {
            blocker: obj(10),
            attackers: vec![obj(1), obj(2), obj(3)],
        }],
        capacity: vec![baylee_engine::choice::BlockCapacity {
            blocker: obj(10),
            most: Some(2),
        }],
        obeying: Vec::new(),
        demands: Vec::new(),
        bounds: Vec::new(),
    });
    assert_eq!(i.toggle(obj(10)), SelectionOutcome::Added);
    assert_eq!(i.toggle(obj(2)), SelectionOutcome::Added);
    assert_eq!(i.toggle(obj(10)), SelectionOutcome::Added);
    assert_eq!(i.toggle(obj(3)), SelectionOutcome::Added);
    assert_eq!(i.toggle(obj(10)), SelectionOutcome::Full);
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::DeclareBlockers {
            blockers: vec![(obj(10), obj(1)), (obj(10), obj(2))]
        })
    );
}

#[test]
fn attacker_limits_restrict_selectability_toggle_and_bulk_addition() {
    let mut i = interaction(Pending::ChooseAttackers {
        player: me(),
        attackers: vec![obj(1), obj(2)],
        defenders: vec![seat(1), seat(2)],
        required: vec![obj(1)],
        alone: Vec::new(),
        minimum_required: Some(1),
        limits: vec![baylee_engine::choice::AttackLimit {
            creature: obj(1),
            defenders: vec![seat(2)],
        }],
    });
    assert_eq!(i.combat_focus(), CombatFocus::Defender(seat(1)));
    assert!(!i.is_selectable(obj(1)), "goaded away from seat(1)");
    assert!(i.is_selectable(obj(2)));
    assert_eq!(i.toggle(obj(1)), SelectionOutcome::Rejected);
    assert!(!i.declare_attacker(obj(1), seat(1)));
    assert!(
        i.edit_attack(AttackOption::Aim(seat(1))),
        "chosen, not the default"
    );
    assert!(i.edit_attack(AttackOption::AddRemaining));
    assert_eq!(i.assignment(obj(1)), None);
    assert_eq!(i.assignment(obj(2)), Some(CombatFocus::Defender(seat(1))));

    i.cycle_focus(1);
    assert_eq!(i.combat_focus(), CombatFocus::Defender(seat(2)));
    assert!(i.is_selectable(obj(1)));
    assert_eq!(i.toggle(obj(1)), SelectionOutcome::Added);
    assert_eq!(
        i.confirm(),
        Some(PlayerAction::DeclareAttackers {
            attackers: vec![(obj(2), seat(1)), (obj(1), seat(2))]
        })
    );
}
