use super::*;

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

#[test]
fn a_sheet_over_an_owners_field_is_told_once_and_a_redrawn_form_is_not() {
    let field = Rect::new(20.0, 300.0, 200.0, 340.0);
    let mut fields = Fields::default();
    fields.are(vec![field], Some(field));
    assert!(!fields.follow(true, true));
    fields.are(Vec::new(), None);
    for _ in 0..COVERED {
        assert!(!fields.follow(true, true), "it may be drawn anew");
    }
    assert!(fields.follow(true, true));
    assert_eq!(fields.up(0.0, 170.0), 0.0, "nothing to show any more");
    assert!(!fields.follow(true, true));
}

#[test]
fn a_tap_counts_where_the_field_lies_when_the_view_is_moved() {
    let mut fields = Fields::default();
    fields.are(vec![Rect::new(20.0, 300.0, 200.0, 340.0)], None);
    fields.lifted = 180.0;
    fields.pressed(50.0, 140.0, 0.0);
    assert_eq!(fields.tapped(50.0, 140.0, 90.0, true), Some(false));
    assert!(fields.up(0.0, 170.0) > 0.0);
    // The system took the finger for a gesture of its own.
    fields.pressed(50.0, 140.0, 0.0);
    fields.let_go();
    assert_eq!(fields.tapped(50.0, 140.0, 90.0, true), None);
}
