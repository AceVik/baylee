//! The shelf's two switches (owner, 15.12.2026): what "pass the turns" and
//! "pass the stack" answer, and every question they leave to the player.

use super::*;
use crate::prefs::AutoRules;
use baylee_core::ids::{Defender, ObjectId, PlayerId};
use baylee_engine::choice::{
    ArrangePile, ArrangePlace, ArrangePrompt, BlockOption, CastModeDesc, CastModeKind,
    ChoicePrompt, LegalActions, NumberPrompt, TargetPrompt, YesNoPrompt,
};

/// Every rule off but the two switches, so what is passed is theirs.
const SWITCHES: AutoRules = AutoRules {
    pass_when_nothing_to_do: false,
    skip_opponent_turns: true,
    skip_empty_attacks: false,
    skip_empty_blocks: false,
    pass_stack: true,
};

const ME: PlayerId = PlayerId::new(0);

fn priority() -> Pending {
    Pending::Priority {
        player: ME,
        legal: Box::new(LegalActions {
            lands: vec![ObjectId::new(9, 0)],
            ..LegalActions::default()
        }),
    }
}

/// Another seat's turn with another seat's spell on the stack: the window
/// where both switches would pass, if a question were a window.
fn theirs_with_a_stack() -> Situation {
    Situation {
        mine: true,
        active_is_mine: false,
        phase: Phase::FirstMain,
        step: Step::Main,
        opposing_stack: true,
        stack: true,
        item_stack: false,
        offering: false,
        owing: false,
    }
}

fn answer(pending: &Pending, at: Situation, rules: AutoRules) -> AutoAnswer {
    auto_answer(
        pending,
        at,
        &PhaseOrders::of(RailPreset::EveryStep),
        &rules,
        None,
    )
}

/// Whether the switches may answer a question of this kind: a plain
/// priority window and nothing else. Written as a match with no wildcard,
/// so a question the engine learns to ask does not compile here until
/// somebody has said which side of the line it is on.
fn a_switch_may_answer(pending: &Pending) -> bool {
    match pending {
        Pending::Priority { .. } => true,
        Pending::ChooseManaAbility { .. }
        | Pending::ChooseDamageSource { .. }
        | Pending::ChooseDamageEffect { .. }
        | Pending::AllocatePrevention { .. }
        | Pending::Mulligan { .. }
        | Pending::MulliganBottom { .. }
        | Pending::ChooseAttackers { .. }
        | Pending::ChooseBlockers { .. }
        | Pending::DiscardChoice { .. }
        | Pending::LegendChoice { .. }
        | Pending::ChooseCards { .. }
        | Pending::ChooseTargets { .. }
        | Pending::ChooseSubtype { .. }
        | Pending::ChooseCardName { .. }
        | Pending::ChooseCardType { .. }
        | Pending::ChooseColor { .. }
        | Pending::YesNo { .. }
        | Pending::ChooseCastMode { .. }
        | Pending::ChooseNumber { .. }
        | Pending::ChoosePlayer { .. }
        | Pending::Arrange { .. }
        | Pending::ChoosePile { .. }
        | Pending::GameOver(_)
        | Pending::ChooseCounterKind { .. } => false,
    }
}

/// One of each decision the owner named and the engine asks: attackers,
/// blockers, targets, modes, a "may", the mulligan and its bottom, a
/// discard, trigger order, a number, and the rest of the choosers.
#[allow(clippy::too_many_lines)] // one literal per kind of question, read as a list
fn decisions() -> Vec<(&'static str, Pending)> {
    let creature = ObjectId::new(1, 0);
    let other = PlayerId::new(1);
    let yes_no = |prompt| Pending::YesNo {
        player: ME,
        prompt,
        source: None,
    };
    vec![
        (
            "mulligan",
            Pending::Mulligan {
                player: ME,
                taken: 0,
                next_is_free: true,
                can_take: true,
            },
        ),
        (
            "mulligan bottom",
            Pending::MulliganBottom {
                player: ME,
                count: 1,
            },
        ),
        (
            "attackers, one able",
            Pending::ChooseAttackers {
                alone: Vec::new(),
                minimum_required: None,
                player: ME,
                attackers: vec![creature],
                defenders: vec![Defender::Player(other)],
                required: Vec::new(),
                limits: Vec::new(),
            },
        ),
        (
            "attackers, none able",
            Pending::ChooseAttackers {
                alone: Vec::new(),
                minimum_required: None,
                player: ME,
                attackers: Vec::new(),
                defenders: vec![Defender::Player(other)],
                required: Vec::new(),
                limits: Vec::new(),
            },
        ),
        (
            "blockers",
            Pending::ChooseBlockers {
                demands: Vec::new(),
                player: ME,
                attacker: other,
                blockers: vec![BlockOption {
                    blocker: creature,
                    attackers: vec![ObjectId::new(2, 0)],
                }],
                capacity: Vec::new(),
                obeying: Vec::new(),
                bounds: Vec::new(),
            },
        ),
        (
            "targets",
            Pending::ChooseTargets {
                player: ME,
                options: vec![creature],
                player_options: vec![other],
                min: 1,
                max: 1,
                reason: TargetPrompt::Targets,
            },
        ),
        (
            "mode",
            Pending::ChooseCastMode {
                player: ME,
                object: creature,
                options: vec![CastModeDesc {
                    index: 0,
                    kind: CastModeKind::Normal,
                    cost: baylee_core::mana::ManaCost::parse("{1}"),
                }],
            },
        ),
        ("may", yes_no(YesNoPrompt::MayDo)),
        ("kicker", yes_no(YesNoPrompt::Kicker)),
        (
            "discard",
            Pending::DiscardChoice {
                player: ME,
                count: 1,
            },
        ),
        (
            "trigger order",
            Pending::Arrange {
                player: ME,
                cards: vec![ObjectId::queued_trigger(0), ObjectId::queued_trigger(1)],
                piles: vec![ArrangePile::all_of(ArrangePlace::Stack, 2)],
                prompt: ArrangePrompt::TriggerOrder,
            },
        ),
        (
            "number",
            Pending::ChooseNumber {
                player: ME,
                min: 0,
                max: 3,
                reason: NumberPrompt::default(),
            },
        ),
        (
            "cards",
            Pending::ChooseCards {
                player: ME,
                options: vec![creature],
                min: 0,
                max: 1,
                prompt: ChoicePrompt::Generic,
                total: None,
            },
        ),
        (
            "legend rule",
            Pending::LegendChoice {
                player: ME,
                options: vec![creature, ObjectId::new(3, 0)],
            },
        ),
        (
            "player",
            Pending::ChoosePlayer {
                player: ME,
                options: vec![ME, other],
            },
        ),
        (
            "colour",
            Pending::ChooseColor {
                player: ME,
                options: vec![baylee_core::mana::ManaColor::Red],
            },
        ),
        (
            "pile",
            Pending::ChoosePile {
                player: ME,
                piles: vec![vec![creature], Vec::new()],
                label: None,
            },
        ),
    ]
}

/// The owner's promise, the reason the switches are safe to leave on: with
/// both on, on another seat's turn with its spell on the stack, every
/// decision is still asked. Only the priority window is passed.
#[test]
fn the_switches_answer_priority_and_never_a_decision() {
    assert_eq!(
        answer(&priority(), theirs_with_a_stack(), SWITCHES),
        AutoAnswer::Pass
    );
    assert!(a_switch_may_answer(&priority()));
    for (what, pending) in decisions() {
        assert!(!a_switch_may_answer(&pending), "{what}");
        for active_is_mine in [false, true] {
            for stack in [false, true] {
                let at = Situation {
                    active_is_mine,
                    stack,
                    opposing_stack: stack,
                    ..theirs_with_a_stack()
                };
                assert_eq!(
                    answer(&pending, at, SWITCHES),
                    AutoAnswer::None,
                    "{what}, my turn {active_is_mine}, stack {stack}"
                );
            }
        }
    }
}

/// "Pass the stack": any stack, any turn, whoever's it is; nothing without
/// one.
#[test]
fn the_stack_switch_passes_every_stack_and_nothing_else() {
    let stack = AutoRules {
        skip_opponent_turns: false,
        ..SWITCHES
    };
    for active_is_mine in [false, true] {
        for opposing_stack in [false, true] {
            let at = Situation {
                active_is_mine,
                opposing_stack,
                ..theirs_with_a_stack()
            };
            assert_eq!(
                answer(&priority(), at, stack),
                AutoAnswer::Pass,
                "my turn {active_is_mine}, theirs on it {opposing_stack}"
            );
            assert_eq!(
                answer(
                    &priority(),
                    Situation {
                        stack: false,
                        opposing_stack: false,
                        ..at
                    },
                    stack
                ),
                AutoAnswer::None,
                "an empty stack, my turn {active_is_mine}"
            );
        }
    }
    // Off, the same window is the player's.
    let off = AutoRules {
        pass_stack: false,
        ..stack
    };
    assert_eq!(
        answer(&priority(), theirs_with_a_stack(), off),
        AutoAnswer::None
    );
    // A cleanup window with a trigger on the stack is a stack like any.
    let cleanup = Situation {
        phase: Phase::Ending,
        step: Step::Cleanup,
        ..theirs_with_a_stack()
    };
    assert_eq!(answer(&priority(), cleanup, stack), AutoAnswer::Pass);
}

/// Two windows that are not a stack to let go: a payment (the pass would
/// settle the cost unpaid) and a run's equipment resolving.
#[test]
fn the_stack_switch_never_passes_a_payment_or_a_run_item() {
    for at in [
        Situation {
            owing: true,
            ..theirs_with_a_stack()
        },
        Situation {
            item_stack: true,
            ..theirs_with_a_stack()
        },
    ] {
        assert_eq!(
            answer(&priority(), at, SWITCHES),
            AutoAnswer::None,
            "{at:?}"
        );
    }
}

/// A red stop names a step. The turns switch stops there as the old "pass
/// through opponents' turns" did; the stack switch still lets a stack go,
/// and the step's empty window after it asks.
#[test]
fn a_red_stop_holds_the_turns_switch_and_not_the_stack_switch() {
    let mut orders = PhaseOrders::of(RailPreset::EveryStep);
    orders.set(RailSide::Theirs, RailRow::Main1, RailStop::Hard);
    let empty = Situation {
        stack: false,
        opposing_stack: false,
        ..theirs_with_a_stack()
    };
    let turns = AutoRules {
        pass_stack: false,
        ..SWITCHES
    };
    let ask = |at, rules: &AutoRules| auto_answer(&priority(), at, &orders, rules, None);
    assert_eq!(ask(empty, &turns), AutoAnswer::None);
    assert_eq!(ask(empty, &SWITCHES), AutoAnswer::None);
    assert_eq!(ask(theirs_with_a_stack(), &SWITCHES), AutoAnswer::Pass);
    // Without the red stop the turns switch passes that same empty window.
    assert_eq!(answer(&priority(), empty, turns), AutoAnswer::Pass);
}

/// "Pass the turns" is the old pass through opponents' turns: another
/// seat's turn only, and another seat's spell on the stack still asks
/// unless the stack switch is on too.
#[test]
fn the_turns_switch_passes_other_turns_and_asks_about_their_stack() {
    let turns = AutoRules {
        pass_stack: false,
        ..SWITCHES
    };
    let empty = Situation {
        stack: false,
        opposing_stack: false,
        ..theirs_with_a_stack()
    };
    assert_eq!(answer(&priority(), empty, turns), AutoAnswer::Pass);
    let mine = Situation {
        active_is_mine: true,
        ..empty
    };
    assert_eq!(answer(&priority(), mine, turns), AutoAnswer::None);
    assert_eq!(
        answer(&priority(), theirs_with_a_stack(), turns),
        AutoAnswer::None
    );
    // My own spell on their turn is mine to let go.
    let own = Situation {
        opposing_stack: false,
        ..theirs_with_a_stack()
    };
    assert_eq!(answer(&priority(), own, turns), AutoAnswer::Pass);
}
