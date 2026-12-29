use super::*;

/// A field that answers keys as the report form and the chat do.
fn press(field: &mut TextBuffer, unit: &Unit) {
    match &unit.key {
        Key::Backspace => field.delete_back(),
        Key::ArrowLeft => field.move_caret(Step::Char, Dir::Left, unit.mods.shift),
        Key::ArrowRight => field.move_caret(Step::Char, Dir::Right, unit.mods.shift),
        Key::Character(_) if unit.paste.is_some() => {
            field.replace_selection(unit.paste.as_deref().unwrap());
        }
        Key::Character(text) => field.replace_selection(text),
        other => panic!("no field of this test knows {other:?}"),
    }
}

/// What an element holds.
fn holding(text: &str, cursor: usize, anchor: Option<usize>) -> TextBuffer {
    let mut held = TextBuffer::new("");
    held.set(text, cursor, anchor);
    held
}

fn follow(field: &mut TextBuffer, now: &str, cursor: usize) -> Vec<Unit> {
    let units = strokes(field, &holding(now, cursor, None), true);
    for unit in &units {
        press(field, unit);
    }
    assert_eq!((field.text(), field.cursor()), (now, cursor), "{units:?}");
    units
}

#[test]
fn a_field_follows_what_an_input_method_does_to_the_element() {
    let mut field = TextBuffer::new("");
    // Japanese: the kana under the caret change with every key, then the
    // candidate takes their place.
    for step in ["k", "か", "かn", "かん", "かんj", "かんじ", "漢字"] {
        follow(&mut field, step, step.len());
    }
    // Korean: the syllable is rebuilt while it grows.
    for step in ["漢字ㅎ", "漢字하", "漢字한"] {
        follow(&mut field, step, step.len());
    }
    // An accent by a dead key, and emoji of several characters.
    for step in ["´", "é", "é👩‍👩‍👧", "é👩‍👩‍👧🇯🇵", "é👩‍👩‍👧", "é", ""]
    {
        follow(&mut field, step, step.len());
    }
}

#[test]
fn a_corrected_word_is_taken_back_and_written_again() {
    let mut field = TextBuffer::new("I saw teh");
    let units = follow(&mut field, "I saw the ", 10);
    assert_eq!(units.len(), 3, "two letters back, then the word: {units:?}");
    // In the middle, with words after it.
    let mut field = TextBuffer::new("a recieve b");
    field.place(9, None);
    follow(&mut field, "a receive b", 9);
    assert_eq!(field.text(), "a receive b");
}

#[test]
fn the_caret_says_which_of_several_equal_letters_is_new() {
    let mut field = TextBuffer::new("aaaa");
    field.place(1, None);
    let units = follow(&mut field, "aaaaa", 2);
    assert_eq!(units, [Unit::text("a", true)]);
}

#[test]
fn a_selection_is_written_over_or_taken_away() {
    let mut field = TextBuffer::new("one two three");
    field.set("one two three", 7, Some(4));
    let units = follow(&mut field, "one 2 three", 5);
    assert_eq!(units, [Unit::text("2", true)]);
    field.set("one two three", 7, Some(4));
    let units = follow(&mut field, "one  three", 4);
    assert_eq!(units.len(), 1);
    field.set("one two three", 7, Some(4));
    follow(&mut field, "one two three", 0);
    assert_eq!(field.selection(), None);
}

#[test]
fn every_pair_of_texts_is_bridged() {
    let texts = [
        "",
        "a",
        "ab",
        "ba",
        "aba",
        "é",
        "e\u{301}",
        "👩‍👩‍👧b",
        "🇯🇵🇩🇪",
        "日本",
        "a\nb",
    ];
    for was in texts {
        for now in texts {
            for at in (0..=was.len()).filter(|at| was.is_char_boundary(*at)) {
                let mut field = TextBuffer::new(was);
                field.place(at, None);
                follow(&mut field, now, now.len());
            }
        }
    }
}

#[test]
fn words_with_a_line_break_come_as_a_paste() {
    let holds = holding("one\ntwo", 7, None);
    let units = strokes(&TextBuffer::new(""), &holds, true);
    let [unit] = &units[..] else {
        panic!("{units:?}")
    };
    assert_eq!(unit.paste.as_deref(), Some("one\ntwo"));
    assert!(unit.mods.control && unit.code == KeyCode::KeyV);
    // A field of one line has no way for a paste, and no use for a break.
    let units = strokes(&TextBuffer::new(""), &holds, false);
    assert_eq!(units, [Unit::text("one two", false)]);
    assert_eq!(
        Unit::pasted("Island\r\n", false),
        Unit::text("Island", false)
    );
}

#[test]
fn what_a_keyboard_selects_is_selected() {
    let mut field = TextBuffer::new("one two");
    for (cursor, anchor) in [(7, 0), (0, 7), (4, 7), (5, 2)] {
        let holds = holding("one two", cursor, Some(anchor));
        for unit in strokes(&field, &holds, true) {
            press(&mut field, &unit);
        }
        assert_eq!(field.cursor(), cursor);
        assert_eq!(field.selection(), holds.selection());
        // Asked again, there is nothing left to do.
        assert_eq!(strokes(&field, &holds, true), []);
    }
}

#[test]
fn the_element_keeps_the_keys_it_types_with() {
    let none = Mods::default();
    let game = |key: &str, code: &str, mods| for_the_game(key, code, mods, false, 0, false);
    for (key, code) in [
        ("a", "KeyA"),
        ("Backspace", "Backspace"),
        ("Delete", "Delete"),
    ] {
        assert_eq!(game(key, code, none), None, "{key}");
    }
    let control = Mods {
        control: true,
        ..none
    };
    for key in ["c", "x", "v", "V"] {
        assert_eq!(game(key, "KeyV", control), None, "{key}");
    }
    // AltGr is Ctrl and Alt at once, and types.
    let alt_gr = Mods {
        alt: true,
        ..control
    };
    assert_eq!(game("@", "KeyQ", alt_gr), None);

    for key in ["Enter", "Escape", "Tab", "ArrowUp", "Home", "F8"] {
        // A phone's keyboard gives no code.
        assert!(game(key, "", none).is_some(), "{key}");
        assert_eq!(
            for_the_game(key, "", none, true, 0, false),
            None,
            "composing"
        );
        assert_eq!(for_the_game(key, "", none, false, 229, false), None, "229");
    }
    let sent = game("Enter", "Enter", control).unwrap();
    assert!(sent.mods.control);
    assert_eq!(game("a", "KeyA", control).unwrap().code, KeyCode::KeyA);
}

#[test]
fn a_frame_holds_one_set_of_modifiers_and_lets_go_in_the_next() {
    use ButtonState::{Pressed, Released};
    let window = Entity::PLACEHOLDER;
    let mut queue = Queue::default();
    let control = Mods {
        control: true,
        ..Mods::default()
    };
    queue.push([Unit::text("hi", true), Unit::text("!", true)]);
    queue.push([Unit {
        mods: control,
        ..Unit::plain(KeyCode::Enter, Key::Enter)
    }]);
    queue.push([Unit::pasted("one", true), Unit::pasted("two", true)]);
    let told = |queue: &mut Queue| {
        let (keys, paste) = queue.frame(window);
        let keys: Vec<_> = keys.iter().map(|key| (key.key_code, key.state)).collect();
        (keys, paste)
    };
    let text = KeyCode::Unidentified(NativeKeyCode::Unidentified);
    assert_eq!(
        told(&mut queue),
        (vec![(text, Pressed), (text, Pressed)], None)
    );
    // Ctrl+Enter and the first paste were pressed with the same key held.
    let (keys, paste) = told(&mut queue);
    assert_eq!(paste.as_deref(), Some("one"));
    assert_eq!(keys[..2], [(text, Released), (text, Released)]);
    assert_eq!(
        keys[2..],
        [
            (KeyCode::ControlLeft, Pressed),
            (KeyCode::Enter, Pressed),
            (KeyCode::KeyV, Pressed)
        ]
    );
    assert_eq!(told(&mut queue).1.as_deref(), Some("two"));
    let (keys, _) = told(&mut queue);
    assert!(keys.iter().all(|(_, state)| *state == Released) && keys.len() == 2);
    assert!(queue.is_empty());
}

#[test]
fn a_field_stands_above_the_keyboard() {
    // A phone on its side, 844 × 390, of which a keyboard leaves 170.
    assert_eq!(lift(40.0, 80.0, 0.0, 170.0), 0.0, "it is in sight");
    let up = lift(300.0, 340.0, 0.0, 170.0);
    assert!(340.0 - up <= 170.0 && 300.0 - up >= 0.0, "{up}");
    // The browser moved the page itself, and the rest is less.
    assert_eq!(lift(300.0, 340.0, up, 170.0), 0.0);
    // Taller than the room: its beginning.
    assert_eq!(300.0 - lift(300.0, 600.0, 0.0, 170.0), 6.0);
}

#[test]
fn a_field_is_followed_when_the_form_moves() {
    let was = Rect::new(25.0, 227.0, 820.0, 316.0);
    let other = Rect::new(25.0, 20.0, 300.0, 60.0);
    // The form drew itself anew, and the field stands far above and is taller.
    let now = Rect::new(25.0, 155.0, 820.0, 255.0);
    assert_eq!(same_field(was, &[other, now]), Some(now));
    // Of two as wide it is the nearer.
    let twin = Rect::new(25.0, 20.0, 820.0, 60.0);
    assert_eq!(same_field(was, &[twin, now]), Some(now));
    // A field that became wider holds the middle of what it was.
    let wider = Rect::new(5.0, 220.0, 1000.0, 316.0);
    assert_eq!(same_field(was, &[other, wider]), Some(wider));
    // A mouse's layout becomes a finger's.
    let (mouse, finger) = (
        Rect::new(61.0, 142.0, 784.0, 203.0),
        Rect::new(49.0, 118.0, 795.0, 168.0),
    );
    assert_eq!(same_field(mouse, &[other, finger]), Some(finger));
    assert_eq!(same_field(was, &[other]), None, "not to be seen");
}
