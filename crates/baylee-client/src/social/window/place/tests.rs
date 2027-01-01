use super::*;

#[test]
fn the_table_window_keeps_the_stack_and_questions_free() {
    let desk = Vec2::new(1366., 768.);
    let ask = Rect::new(240., 460., 1090., 625.);
    let stack = Rect::new(925., 36., 1330., 308.);
    let room = table_room(
        desk,
        0.,
        false,
        None,
        [(ask, false), (stack, true)].into_iter(),
    );
    assert_eq!(room.max, Vec2::new(917., 454.));
    let moved = Rect::new(36., 36., 340., 300.);
    let room = table_room(desk, 0., false, None, [(moved, true)].into_iter());
    assert_eq!(room.min, Vec2::new(348., 12.));
    let phone = Vec2::new(844., 390.);
    let stack = Rect::new(465., 10., 750., 48.);
    let room = table_room(phone, 0., true, None, [(stack, true)].into_iter());
    assert_eq!(room.min, Vec2::ZERO);
    assert_eq!(room.max.x, 457.);
    assert!(room.max.y < 220.);
}
