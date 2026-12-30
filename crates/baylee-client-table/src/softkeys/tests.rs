use super::*;

#[test]
fn a_field_over_an_owners_takes_the_input_and_gives_it_back() {
    let mut keys = SoftKeyboard::default();
    let words = TextBuffer::new("it broke");
    keys.by(Owner::Lobby).open(FieldKind::Name, "Elv");
    assert_eq!(keys.owner, Some(Owner::Lobby));

    keys.serve(Place::Report, FieldKind::Prose, &words);
    assert_eq!(keys.owner, None, "what is typed now is the report's");
    assert!(!keys.by(Owner::Lobby).returned());
    // Asked for while the form is up, and in the frame after: it waits.
    keys.by(Owner::Lobby).open(FieldKind::Name, "Elv");
    keys.next();
    assert!(!keys.by(Owner::Lobby).returned());
    assert_eq!(keys.owner, None);

    keys.next();
    assert!(!keys.by(Owner::Log).returned(), "another's");
    assert!(keys.by(Owner::Lobby).returned());
    assert!(!keys.by(Owner::Lobby).returned(), "once");
}

#[test]
fn an_owner_that_closed_meanwhile_gets_nothing_back() {
    let mut keys = SoftKeyboard::default();
    keys.by(Owner::Log).open(FieldKind::Name, "");
    // Another's closing is not this one's.
    keys.by(Owner::Pile).close();
    assert_eq!(keys.owner, Some(Owner::Log));
    keys.serve(Place::Chat, FieldKind::Message, &TextBuffer::new(""));
    keys.by(Owner::Log).open(FieldKind::Name, "");
    keys.by(Owner::Log).close();
    keys.next();
    keys.next();
    assert!(!keys.by(Owner::Log).returned());
}

#[test]
fn the_upper_of_two_fields_is_served_whoever_speaks_first() {
    let (below, above) = (TextBuffer::new("row"), TextBuffer::new("report"));
    for upper_first in [true, false] {
        let mut keys = SoftKeyboard::default();
        if upper_first {
            keys.serve(Place::Report, FieldKind::Prose, &above);
        }
        keys.serve(Place::BuilderRow, FieldKind::Name, &below);
        if !upper_first {
            keys.serve(Place::Report, FieldKind::Prose, &above);
        }
        let served = keys.served().unwrap();
        assert_eq!((served.place, &*served.text), (Place::Report, "report"));
    }
}

#[test]
fn one_makes_room_for_the_keyboard_and_only_one() {
    let mut keys = SoftKeyboard {
        pretended: 700,
        ..SoftKeyboard::default()
    };
    let words = TextBuffer::new("");
    keys.by(Owner::Lobby).open(FieldKind::Name, "");
    assert_eq!((keys.covered_height(), keys.covers_the_chat()), (700, 0));

    keys.serve(Place::ChatFind, FieldKind::Name, &words);
    assert_eq!((keys.covered_height(), keys.covers_the_chat()), (0, 700));
    // Its window may be laid out before the box has spoken in this frame.
    keys.next();
    assert_eq!((keys.covered_height(), keys.covers_the_chat()), (0, 700));
    // A form over the chat is raised, and the chat is left where it was.
    keys.serve(Place::Report, FieldKind::Prose, &words);
    keys.next();
    assert_eq!((keys.covered_height(), keys.covers_the_chat()), (0, 0));
}
