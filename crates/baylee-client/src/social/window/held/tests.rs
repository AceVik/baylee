use super::*;
use crate::social::pull::SIDES;
use bevy::picking::pointer::PointerId;
use bevy::window::SystemCursorIcon;

const SCREEN: Vec2 = Vec2::new(1280.0, 720.0);

fn limits() -> Limits {
    Limits::of(
        Rect::from_corners(Vec2::ZERO, SCREEN),
        SCREEN,
        1.0,
        ChatLayout::Roomy,
    )
}

const STANDS: Panel = Panel {
    left: 200.0,
    bottom: 150.0,
    width: 640.0,
    height: 400.0,
};

fn app(frame: Frame) -> App {
    let mut app = App::new();
    app.init_resource::<Held>()
        .insert_resource(ClientSettings::default())
        .insert_resource(ChatUi {
            open: true,
            minimised: false,
            ..default()
        })
        .init_resource::<crate::social::zoom::Zoom>()
        .add_message::<PointerDrag>()
        .add_message::<PointerDragEnd>()
        .add_message::<PointerClick>()
        .add_systems(Update, (hold, show_the_hold).chain());
    app.world_mut()
        .resource_mut::<Held>()
        .stands(Some((frame, STANDS, limits())));
    app
}

fn place_of_the_pointer() -> bevy::picking::pointer::Location {
    bevy::picking::pointer::Location {
        target: bevy::camera::NormalizedRenderTarget::Window(
            bevy::window::WindowRef::Primary
                .normalize(Some(Entity::PLACEHOLDER))
                .unwrap(),
        ),
        position: Vec2::ZERO,
    }
}

fn pull(app: &mut App, on: Entity, distance: Vec2) {
    let event = crate::test_pointer::aim(
        PointerId::Mouse,
        place_of_the_pointer(),
        crate::test_pointer::Drag {
            button: PointerButton::Primary,
            distance,
            delta: distance,
        },
        on,
    );
    app.world_mut()
        .resource_mut::<Messages<PointerDrag>>()
        .write(event);
    app.update();
}

fn lobby(app: &App) -> Chosen {
    let settings = app.world().resource::<ClientSettings>();
    app.world()
        .resource::<Held>()
        .chosen(Frame::Lobby, Some(settings))
}

/// The whole head carries the window: its free band, and the words and the
/// portrait that stand in it. A tool in the head is a press and carries
/// nothing.
#[test]
fn the_whole_head_carries_the_window_and_its_tools_do_not() {
    for frame in [Frame::Lobby, Frame::Table] {
        let mut app = app(frame);
        let head = app.world_mut().spawn(head()).id();
        let words = app.world_mut().spawn(ChildOf(head)).id();
        let tool = app.world_mut().spawn((UiButton, ChildOf(head))).id();
        let sign = app.world_mut().spawn(ChildOf(tool)).id();
        pull(&mut app, sign, Vec2::new(90.0, 40.0));
        assert!(app.world().resource::<Held>().pull.is_none());
        // Up and to the right: the screen's y runs down, the place's up.
        pull(&mut app, words, Vec2::new(200.0, -50.0));
        let settings = app.world().resource::<ClientSettings>();
        let (here, other) = if frame == Frame::Table {
            (settings.chat_table_at, settings.chat_window_at)
        } else {
            (settings.chat_window_at, settings.chat_table_at)
        };
        assert_eq!(
            here,
            Some(ChatWindowPlace {
                left: 400.0,
                bottom: 200.0
            })
        );
        assert!(
            other.is_none(),
            "a table and the lobby keep their own place"
        );
        assert!(app.world().get::<Grabbable>(head).unwrap().held);
    }
}

#[test]
fn near_an_edge_of_its_room_the_window_keeps_the_margin() {
    let near = STANDS.carried(Vec2::new(-194.0, 131.0), &limits());
    assert_eq!((near.left, near.bottom), (MARGIN, MARGIN));
    let far = STANDS.carried(Vec2::new(4000.0, -4000.0), &limits());
    assert_eq!(
        (far.left, far.bottom),
        (SCREEN.x - STANDS.width, SCREEN.y - STANDS.height),
        "never past the edge"
    );
}

/// The edge that is pulled follows the pointer, the one across from it stays,
/// and neither leaves the room or comes too near the other.
#[test]
fn every_edge_and_corner_pulls_its_own_side_and_leaves_the_other() {
    let limits = limits();
    let right = |p: Panel| p.left + p.width;
    let top = |p: Panel| p.bottom + p.height;
    for side in SIDES {
        for by in [
            Vec2::new(30.0, 20.0),
            Vec2::new(-30.0, -20.0),
            Vec2::splat(5000.0),
            Vec2::splat(-5000.0),
        ] {
            let next = STANDS.pulled(side, by, &limits);
            let small = by.x.abs() < 100.0;
            match side.x {
                1 => assert_eq!(next.left, STANDS.left),
                -1 => assert_eq!(right(next), right(STANDS)),
                _ => assert_eq!((next.left, next.width), (STANDS.left, STANDS.width)),
            }
            match side.y {
                1 => assert_eq!(next.bottom, STANDS.bottom),
                -1 => assert_eq!(top(next), top(STANDS)),
                _ => assert_eq!((next.bottom, next.height), (STANDS.bottom, STANDS.height)),
            }
            if small && side.x != 0 {
                let moved = if side.x == 1 {
                    right(next) - right(STANDS)
                } else {
                    next.left - STANDS.left
                };
                assert_eq!(moved, by.x, "{side:?}");
            }
            if small && side.y != 0 {
                let moved = if side.y == 1 {
                    top(next) - top(STANDS)
                } else {
                    next.bottom - STANDS.bottom
                };
                assert_eq!(moved, -by.y, "{side:?}");
            }
            assert!(next.width >= limits.least.x && next.height >= limits.least.y);
            assert!(next.left >= 0.0 && next.bottom >= 0.0);
            assert!(right(next) <= SCREEN.x && top(next) <= SCREEN.y);
        }
    }
}

/// The eight grips stand on the sides they pull, and the pointer over each
/// says which way it gives.
#[test]
fn the_grips_stand_on_their_sides_and_say_so() {
    let mut app = app(Frame::Lobby);
    let round = grips(&mut app.world_mut().commands());
    app.world_mut().flush();
    let all: Vec<Entity> = app.world().get::<Children>(round).unwrap().to_vec();
    assert_eq!(all.len(), 8);
    for grip in all {
        let Grip::Pull(side) = *app.world().get::<Grip>(grip).unwrap() else {
            panic!("an edge");
        };
        let node = app.world().get::<Node>(grip).unwrap().clone();
        assert_eq!(node.right == px(0), side.x >= 0, "{side:?}");
        assert_eq!(node.left == px(0), side.x <= 0, "{side:?}");
        assert_eq!(node.top == px(0), side.y >= 0, "{side:?}");
        assert_eq!(node.bottom == px(0), side.y <= 0, "{side:?}");
        let way = match (side.x, side.y) {
            (_, 0) => SystemCursorIcon::EwResize,
            (0, _) => SystemCursorIcon::NsResize,
            (x, y) if x == y => SystemCursorIcon::NeswResize,
            _ => SystemCursorIcon::NwseResize,
        };
        assert_eq!(app.world().get::<Pullable>(grip).unwrap().way, way);
        let ground = app.world().get::<BackgroundColor>(grip).map(|b| b.0);
        assert_eq!(ground, Some(Color::NONE), "only the pointer tells of it");
    }
}

/// Pulled up or to the left a table's window stays beside the stack, so it
/// still gives way when the stack grows; pulled by another side it stands
/// where it was put.
#[test]
fn a_docked_table_window_stays_docked_while_its_free_corner_is_pulled() {
    for (side, docked) in [
        (Side { x: -1, y: 1 }, true),
        (Side { x: 0, y: 1 }, true),
        (Side { x: 1, y: 0 }, false),
        (Side { x: 1, y: -1 }, false),
    ] {
        let mut app = app(Frame::Table);
        let grip = app.world_mut().spawn(Grip::Pull(side)).id();
        pull(&mut app, grip, Vec2::new(-40.0, -30.0));
        let settings = app.world().resource::<ClientSettings>();
        assert!(settings.chat_table.is_some());
        assert_eq!(settings.chat_table_at.is_none(), docked, "{side:?}");
        assert!(settings.chat_window.is_none());
    }
}

#[test]
fn a_double_press_on_the_head_grows_the_window_and_brings_it_back() {
    let mut app = app(Frame::Lobby);
    let head = app.world_mut().spawn(head()).id();
    let twice = |app: &mut App| {
        let event = crate::test_pointer::aim(
            PointerId::Mouse,
            place_of_the_pointer(),
            crate::test_pointer::Click {
                button: PointerButton::Primary,
                hit: bevy::picking::backend::HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
                duration: std::time::Duration::ZERO,
                count: 2,
            },
            head,
        );
        app.world_mut()
            .resource_mut::<Messages<PointerClick>>()
            .write(event);
        app.update();
    };
    twice(&mut app);
    let grown = lobby(&app);
    assert_eq!(grown.size.unwrap().height, SCREEN.y - 2.0 * MARGIN);
    assert_eq!(grown.size.unwrap().width, WIDE);
    twice(&mut app);
    let back = lobby(&app);
    assert_eq!(back.size, Some(STANDS.size()));
    assert!(back.at.is_none(), "it stood in its corner and does again");
}

/// What is kept is read through the room there is: a smaller screen shows a
/// smaller window and forgets nothing, and a broken number is none.
#[test]
fn a_kept_window_fits_any_room() {
    let held = Held::default();
    let mut settings = ClientSettings {
        chat_window: Some(ChatWindowSize {
            width: 900.0,
            height: 700.0,
        }),
        chat_window_at: Some(ChatWindowPlace {
            left: 5000.0,
            bottom: 90.0,
        }),
        ..default()
    };
    let window = Vec2::new(800.0, 600.0);
    let room = |zoom| {
        Limits::of(
            Rect::from_corners(Vec2::ZERO, window),
            window,
            zoom,
            ChatLayout::Roomy,
        )
    };
    let small = held.in_the_lobby(Some(&settings), &room(2.0));
    assert_eq!(
        small,
        Panel {
            left: 0.0,
            bottom: 0.0,
            width: 400.0,
            height: 300.0
        }
    );
    settings.chat_window = Some(ChatWindowSize {
        width: 10.0,
        height: f32::NAN,
    });
    settings.chat_window_at = Some(ChatWindowPlace {
        left: f32::NAN,
        bottom: f32::INFINITY,
    });
    let broken = held.in_the_lobby(Some(&settings), &room(1.0));
    assert_eq!(
        broken,
        Panel {
            left: MARGIN,
            bottom: MARGIN,
            width: 400.0,
            height: LOBBY_H
        }
    );
}

/// At a table the window stands beside the stack until it is put somewhere,
/// and takes the lobby's size until it has its own.
#[test]
fn a_table_window_docks_beside_the_stack_until_it_is_put_elsewhere() {
    let held = Held::default();
    let mut settings = ClientSettings {
        chat_window: Some(ChatWindowSize {
            width: 500.0,
            height: 320.0,
        }),
        ..default()
    };
    let of = |room| Limits::of(room, SCREEN, 1.0, ChatLayout::Compact);
    let beside = of(Rect::new(12.0, 12.0, 900.0, 600.0));
    let free = of(Rect::new(12.0, 12.0, 1268.0, 600.0));
    let docked = held.at_a_table(Some(&settings), &beside, &free);
    assert_eq!(
        docked,
        Panel {
            left: 400.0,
            bottom: 120.0,
            width: 500.0,
            height: 320.0
        }
    );
    settings.chat_table_at = Some(ChatWindowPlace {
        left: 760.0,
        bottom: 260.0,
    });
    let put = held.at_a_table(Some(&settings), &beside, &free);
    assert_eq!((put.left, put.bottom), (760.0, 260.0));
}
