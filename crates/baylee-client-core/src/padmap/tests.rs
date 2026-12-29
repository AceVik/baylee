use super::*;
use std::collections::BTreeMap;

/// Every button but the four directions opens one door, and no door is behind
/// two buttons, on either side of confirming.
#[test]
fn each_button_has_one_door() {
    for side in [Side::Lower, Side::Right] {
        for button in PadButton::ALL {
            let door = Door::of(button, side);
            assert_eq!(door.is_none(), button.way().is_some(), "{button:?}");
            if let Some(door) = door {
                assert_eq!(door.button(side), button);
            }
        }
    }
}

/// The right side changes the two face buttons and nothing else.
#[test]
fn the_side_changes_accept_and_back_only() {
    for door in Door::ALL {
        let same = door.button(Side::Lower) == door.button(Side::Right);
        assert_eq!(same, !matches!(door, Door::Accept | Door::Back), "{door:?}");
    }
    assert_eq!(Door::Accept.button(Side::Right), PadButton::East);
    assert_eq!(Side::of(PadFamily::LettersRight), Side::Right);
    for family in [PadFamily::Letters, PadFamily::Shapes, PadFamily::Neutral] {
        assert_eq!(Side::of(family), Side::Lower);
    }
}

fn questions() -> impl Iterator<Item = AtTable> {
    (0..12).map(|kind| AtTable {
        aims: kind & 1 != 0,
        sheet: kind & 2 != 0,
        counts: [Counts::Nothing, Counts::Number, Counts::Rows][kind / 4],
    })
}

/// Accept never sends what was built and never passes, whatever is asked and
/// whatever is held; only the send button does.
#[test]
fn accept_never_sends_and_never_passes() {
    for now in questions() {
        for shifted in [false, true] {
            for door in Door::ALL {
                let Some(action) = at_table(door, shifted, now) else {
                    continue;
                };
                let sends = matches!(
                    action,
                    Action::Confirm | Action::ConfirmTargetBatch | Action::Primary
                );
                assert_eq!(sends, door == Door::Send, "{door:?} {now:?}");
                assert!(
                    !matches!(
                        action,
                        Action::CombatNone
                            | Action::AnswerYes
                            | Action::AnswerNo
                            | Action::MulliganKeep
                            | Action::MulliganTake
                            | Action::NextPhase
                            | Action::NextTurn
                    ),
                    "{door:?} answers with {action:?} on one press"
                );
            }
        }
    }
}

/// In one state of the table no action is behind two buttons.
#[test]
fn no_two_buttons_mean_the_same_at_the_table() {
    for now in questions() {
        let mut seen = BTreeMap::new();
        for door in Door::ALL {
            if let Some(action) = at_table(door, false, now) {
                assert_eq!(seen.insert(format!("{action:?}"), door), None, "{now:?}");
            }
        }
    }
}

/// What a prompt draws for an action is the button that does it.
#[test]
fn a_prompt_names_the_button_that_does_it() {
    for action in Action::ALL {
        let Some((door, shifted)) = door_of(action) else {
            continue;
        };
        if door == Door::Skip {
            assert!(
                [Skipped::Phase, Skipped::Turn]
                    .map(Skipped::action)
                    .contains(&action)
            );
            continue;
        }
        let does = questions().any(|now| at_table(door, shifted, now) == Some(action));
        // The table's own "do the obvious thing" leads to sending too.
        assert!(does || action == Action::Primary, "{action:?} {door:?}");
    }
    for action in ShellAction::ALL {
        let Some(door) = shell_door_of(action) else {
            continue;
        };
        let screens = [
            Context::Play,
            Context::Room,
            Context::Decks,
            Context::Builder,
            Context::Settings,
        ];
        let does = screens.into_iter().any(|screen| {
            let at = InShell {
                screen: Some(screen),
                ..InShell::default()
            };
            matches!(in_shell(door, false, at),
                Some(Ask::Act(does) | Ask::Lead(Some(does))) if does == action)
        });
        assert!(does || action == ShellAction::Back, "{action:?} {door:?}");
    }
}

/// Every place of the shell can be left and pressed, and a sheet's lead is
/// what is drawn on it, never the screen's under it.
#[test]
fn back_and_accept_are_the_same_everywhere_in_the_shell() {
    let screens = [
        None,
        Some(Context::Front),
        Some(Context::Play),
        Some(Context::Room),
        Some(Context::Decks),
        Some(Context::Builder),
        Some(Context::Settings),
        Some(Context::Replays),
    ];
    for screen in screens {
        for modal in [false, true] {
            for cards in [false, true] {
                let at = InShell {
                    screen,
                    modal,
                    cards,
                    ..InShell::default()
                };
                assert_eq!(
                    in_shell(Door::Accept, false, at),
                    Some(Ask::Key(ShellKey::Enter))
                );
                assert_eq!(
                    in_shell(Door::Back, false, at),
                    Some(Ask::Key(ShellKey::Escape))
                );
                if modal {
                    assert_eq!(in_shell(Door::Send, false, at), Some(Ask::Lead(None)));
                }
            }
        }
    }
}

/// The deck builder and the settings are not left by `Escape`, so the button
/// that goes back takes their own way out once nothing is open there. The
/// settings have no key for it, and get none by this.
#[test]
fn back_leaves_what_escape_does_not() {
    let at = InShell {
        screen: Some(Context::Builder),
        bare: true,
        ..InShell::default()
    };
    assert_eq!(
        in_shell(Door::Back, false, at),
        Some(Ask::Act(ShellAction::Back))
    );
    let settings = InShell {
        screen: Some(Context::Settings),
        ..at
    };
    assert_eq!(in_shell(Door::Back, false, settings), Some(Ask::Leave));
    let sheet = InShell { modal: true, ..at };
    assert_eq!(
        in_shell(Door::Back, false, sheet),
        Some(Ask::Key(ShellKey::Escape))
    );
}

/// In the book the two buttons behind turn to the bookmarks beside, round and
/// round, and on the lobby's pages to the places of the header.
#[test]
fn the_buttons_behind_go_to_what_is_beside() {
    let book = |mark| InShell {
        screen: Some(Context::Decks),
        marks: Some((mark, 6)),
        ..InShell::default()
    };
    for (door, mark, digit) in [
        (Door::Next, 2, 4),
        (Door::Next, 5, 1),
        (Door::Previous, 0, 6),
    ] {
        assert_eq!(
            in_shell(door, false, book(mark)),
            Some(Ask::Key(ShellKey::Digit(digit)))
        );
    }
    let play = InShell {
        screen: Some(Context::Play),
        ..InShell::default()
    };
    assert_eq!(
        in_shell(Door::Next, false, play),
        Some(Ask::Act(ShellAction::GoDecks))
    );
}

/// The names dev-control takes are one for each button.
#[test]
fn every_button_has_a_name_of_its_own() {
    for button in PadButton::ALL {
        assert_eq!(PadButton::of_name(button.name()), Some(button));
    }
}
