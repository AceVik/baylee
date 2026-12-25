//! What a new line does, by kind, mute, ignore, do-not-disturb, focus, mention and the table's state (§10.6).

use crate::notices::{Kind, Level, Levels};
use crate::social::ChatPrefs;
use crate::social::convs::ConvKind;
use crate::social::notify::{ChatCue, Notify, NotifyContext, notice_of, on_line};

const KINDS: [ConvKind; 4] = [
    ConvKind::Whisper,
    ConvKind::Group,
    ConvKind::Table,
    ConvKind::Team,
];

/// Every kind shown and heard.
fn loud() -> Levels {
    let mut levels = Levels::default();
    for kind in Kind::ALL {
        levels.set(kind, Level::Sound);
    }
    levels
}

/// The same, but for `kind`.
fn with(kind: Kind, level: Level) -> Levels {
    let mut levels = loud();
    levels.set(kind, level);
    levels
}

/// An unfocused window, away from the panel.
fn ctx() -> NotifyContext {
    NotifyContext::default()
}

fn line(kind: ConvKind, ctx: NotifyContext) -> Notify {
    on_line(kind, false, false, &loud(), ctx)
}

const NOTHING: Notify = Notify {
    badge: false,
    toast: false,
    sound: None,
};

#[test]
fn a_whisper_gets_a_toast_a_sound_and_a_badge() {
    let n = line(ConvKind::Whisper, ctx());
    assert_eq!(
        n,
        Notify {
            badge: true,
            toast: true,
            sound: Some(ChatCue::Whisper),
        }
    );
    // The same with the window focused but the panel on another tab.
    let n = line(
        ConvKind::Whisper,
        NotifyContext {
            focused: true,
            ..ctx()
        },
    );
    assert!(n.badge && n.toast && n.sound == Some(ChatCue::Whisper));
}

#[test]
fn a_mention_gets_a_toast_a_sound_and_a_badge_in_every_kind() {
    for kind in KINDS {
        let n = line(
            kind,
            NotifyContext {
                mention: true,
                focused: true,
                ..ctx()
            },
        );
        assert!(n.badge, "{kind:?}");
        assert!(n.toast, "{kind:?}");
        assert_eq!(n.sound, Some(ChatCue::Mention), "{kind:?}");
    }
}

#[test]
fn a_group_line_badges_and_sounds_only_while_the_window_has_no_focus() {
    let unfocused = line(ConvKind::Group, ctx());
    assert_eq!(
        unfocused,
        Notify {
            badge: true,
            toast: true,
            sound: Some(ChatCue::GroupLine),
        }
    );
    let focused = line(
        ConvKind::Group,
        NotifyContext {
            focused: true,
            ..ctx()
        },
    );
    assert_eq!(
        focused,
        Notify {
            badge: true,
            toast: true,
            ..NOTHING
        }
    );
}

#[test]
fn a_table_or_team_line_is_shown_and_makes_no_sound_until_the_player_asks_for_one() {
    for kind in [ConvKind::Table, ConvKind::Team] {
        let n = on_line(kind, false, false, &Levels::default(), ctx());
        assert_eq!(
            n,
            Notify {
                badge: true,
                toast: true,
                sound: None,
            },
            "{kind:?}"
        );
        assert_eq!(line(kind, ctx()).sound, Some(ChatCue::GroupLine));
    }
}

#[test]
fn a_kind_switched_off_only_counts_and_leaves_the_others() {
    for (kind, notice) in [
        (ConvKind::Whisper, Kind::Personal),
        (ConvKind::Group, Kind::Groups),
        (ConvKind::Table, Kind::TableChat),
    ] {
        let only = Notify {
            badge: true,
            ..NOTHING
        };
        let off = with(notice, Level::Off);
        assert_eq!(on_line(kind, false, false, &off, ctx()), only, "{kind:?}");
        let silent = with(notice, Level::Silent);
        let n = on_line(kind, false, false, &silent, ctx());
        assert!(n.toast && n.sound.is_none(), "{kind:?}");
        for other in KINDS {
            if notice_of(other, false) != notice {
                let n = on_line(other, false, false, &off, ctx());
                assert!(n.toast && n.sound.is_some(), "{other:?} by {kind:?}");
            }
        }
    }
}

#[test]
fn a_line_that_names_the_player_is_personal_wherever_it_is_said() {
    let named = NotifyContext {
        mention: true,
        ..ctx()
    };
    for kind in KINDS {
        let mut levels = with(Kind::Groups, Level::Off);
        levels.set(Kind::TableChat, Level::Off);
        let n = on_line(kind, false, false, &levels, named);
        assert_eq!(n.sound, Some(ChatCue::Mention), "{kind:?}");
        let n = on_line(kind, false, false, &with(Kind::Personal, Level::Off), named);
        assert!(n.badge && !n.toast && n.sound.is_none(), "{kind:?}");
    }
}

#[test]
fn the_older_sound_switches_become_levels() {
    let was = r#"{"history_days":7,"sounds":{"whisper":false,"mention":false,
        "group":true,"table":true,"friend_online":true}}"#;
    let read: ChatPrefs = serde_json::from_str(was).expect("reads");
    assert_eq!(read.history_days, 7);
    assert_eq!(read.notices.of(Kind::Personal), Level::Silent);
    assert_eq!(read.notices.of(Kind::Groups), Level::Sound);
    assert_eq!(read.notices.of(Kind::TableChat), Level::Sound);
    assert_eq!(read.notices.of(Kind::FriendOnline), Level::Sound);
    // And once stored as levels they stay what they are.
    let mut now = read;
    now.notices.set(Kind::TableChat, Level::Off);
    let stored = serde_json::to_string(&now).expect("writes");
    assert_eq!(
        serde_json::from_str::<ChatPrefs>(&stored).expect("reads"),
        now
    );
}

/// An account holds both names once a client with the levels has saved over a
/// blob from before them. That refused the sign-in of 0.5.0 and 0.5.1.
#[test]
fn the_levels_win_over_the_older_switches_beside_them() {
    let mut now = ChatPrefs {
        history_days: 7,
        ..ChatPrefs::default()
    };
    now.notices.set(Kind::TableChat, Level::Off);
    let mut both = serde_json::to_value(&now).expect("writes");
    both["sounds"] = serde_json::json!({"whisper": true, "mention": true,
        "group": true, "table": true, "friend_online": true});
    assert_eq!(
        serde_json::from_value::<ChatPrefs>(both.clone()).expect("reads"),
        now
    );
    // What either name holds is not worth a refusal, nor the chat's other
    // settings.
    both["sounds"] = serde_json::json!("loud");
    assert_eq!(
        serde_json::from_value::<ChatPrefs>(both.clone()).expect("reads"),
        now
    );
    both["notices"] = serde_json::json!("loud");
    assert_eq!(
        serde_json::from_value::<ChatPrefs>(both).expect("reads"),
        ChatPrefs {
            history_days: 7,
            ..ChatPrefs::default()
        }
    );
}

#[test]
fn do_not_disturb_leaves_only_the_badge() {
    for kind in KINDS {
        for mention in [false, true] {
            let n = line(
                kind,
                NotifyContext {
                    dnd: true,
                    mention,
                    ..ctx()
                },
            );
            assert_eq!(
                n,
                Notify {
                    badge: true,
                    ..NOTHING
                },
                "{kind:?} mention={mention}"
            );
        }
    }
}

#[test]
fn a_muted_conversation_does_nothing() {
    for kind in KINDS {
        for mention in [false, true] {
            let n = on_line(
                kind,
                true,
                false,
                &loud(),
                NotifyContext { mention, ..ctx() },
            );
            assert_eq!(n, NOTHING, "{kind:?} mention={mention}");
        }
    }
}

#[test]
fn an_ignored_sender_does_nothing_at_all() {
    for kind in KINDS {
        let n = on_line(
            kind,
            false,
            true,
            &loud(),
            NotifyContext {
                mention: true,
                ..ctx()
            },
        );
        assert_eq!(n, NOTHING, "{kind:?}");
    }
}

#[test]
fn reading_the_conversation_with_the_focus_does_nothing() {
    for kind in KINDS {
        let n = line(
            kind,
            NotifyContext {
                open: true,
                read: true,
                focused: true,
                mention: true,
                ..ctx()
            },
        );
        assert_eq!(n, NOTHING, "{kind:?}");
    }
}

#[test]
fn an_open_chat_without_the_focus_counts_and_sounds_but_raises_no_card() {
    let n = line(
        ConvKind::Whisper,
        NotifyContext {
            open: true,
            focused: false,
            ..ctx()
        },
    );
    assert!(n.badge && !n.toast);
    assert_eq!(n.sound, Some(ChatCue::Whisper));
}

#[test]
fn a_question_at_the_table_silences_everything_but_a_whisper_or_a_mention() {
    let up = NotifyContext {
        question_up: true,
        ..ctx()
    };
    for kind in [ConvKind::Group, ConvKind::Table, ConvKind::Team] {
        let n = line(kind, up);
        assert!(n.badge, "{kind:?} still badges");
        assert_eq!(n.sound, None, "{kind:?}");
    }
    let whisper = line(ConvKind::Whisper, up);
    assert_eq!(whisper.sound, Some(ChatCue::Whisper));
    for kind in KINDS {
        let mention = line(
            kind,
            NotifyContext {
                mention: true,
                ..up
            },
        );
        assert_eq!(mention.sound, Some(ChatCue::Mention), "{kind:?}");
    }
}

#[test]
fn a_question_up_does_not_touch_the_toast_or_the_badge_of_a_whisper() {
    let n = line(
        ConvKind::Whisper,
        NotifyContext {
            question_up: true,
            ..ctx()
        },
    );
    assert!(n.badge && n.toast);
}

#[test]
fn the_matrix_obeys_the_rules_of_every_combination() {
    for kind in KINDS {
        for bits in 0_u16..256 {
            let bit = |i: u16| bits & (1 << i) != 0;
            let (muted, ignored) = (bit(0), bit(1));
            let c = NotifyContext {
                open: bit(2),
                // Read is open, with the focus, and at the end of it.
                read: bit(2) && bit(4) && bit(7),
                dnd: bit(3),
                focused: bit(4),
                question_up: bit(5),
                mention: bit(6),
            };
            let n = on_line(kind, muted, ignored, &loud(), c);
            let what = format!("{kind:?} muted={muted} ignored={ignored} {c:?}");
            check(kind, muted, ignored, c, n, &what);
        }
    }
}

fn check(kind: ConvKind, muted: bool, ignored: bool, c: NotifyContext, n: Notify, what: &str) {
    if ignored || muted || c.read {
        assert_eq!(n, NOTHING, "{what}");
        return;
    }
    assert!(n.badge, "{what}: an unmuted line badges");
    if c.dnd {
        // §10.6: "DND: badges only".
        assert_eq!(
            n,
            Notify {
                badge: true,
                ..NOTHING
            },
            "{what}: dnd is badge only"
        );
        return;
    }
    assert_eq!(
        n.toast, !c.open,
        "{what}: and goes into the lane, unless it is open in front"
    );
    let urgent = c.mention || kind == ConvKind::Whisper;
    if c.question_up && !urgent {
        assert_eq!(n.sound, None, "{what}: a question silences it");
    }
    if urgent {
        assert!(n.sound.is_some(), "{what}: an urgent line sounds");
    }
    if let Some(cue) = n.sound {
        let expected = if c.mention {
            ChatCue::Mention
        } else if kind == ConvKind::Whisper {
            ChatCue::Whisper
        } else {
            ChatCue::GroupLine
        };
        assert_eq!(cue, expected, "{what}");
        if kind == ConvKind::Group && !c.mention {
            assert!(!c.focused, "{what}: group sound only unfocused");
        }
    }
}
