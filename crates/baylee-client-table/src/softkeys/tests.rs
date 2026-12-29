use super::*;

fn frame(keys: &mut SoftKeyboard) {
    keys.was_served = keys.served.take().is_some();
}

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
    frame(&mut keys);
    assert!(!keys.by(Owner::Lobby).returned());
    assert_eq!(keys.owner, None);

    frame(&mut keys);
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
    frame(&mut keys);
    frame(&mut keys);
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
