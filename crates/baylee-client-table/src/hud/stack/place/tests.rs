//! The stack panel taken by its head and put anywhere in the window (the
//! owner, 16.12.2026), kept there and kept whole.

use super::*;
use bevy::picking::backend::HitData;
use bevy::picking::pointer::{Location, PointerId};
use bevy::window::{PrimaryWindow, WindowRef};

/// A laptop's window, as the HUD measures it.
const WINDOW: Vec2 = Vec2::new(1440.0, 900.0);

/// The panel's column on [`WINDOW`]: where it stands until it is moved.
fn column() -> PanelRoom {
    panel_room(WINDOW, 1.0, 0.0)
}

/// The panel's corner in `room`, on [`WINDOW`].
fn corner(room: PanelRoom) -> Vec2 {
    corner_of(room, WINDOW)
}

/// Where a panel may stand in a desktop window `window` big: edge to edge
/// across, and from under the corner buttons to over the hand zone, whose
/// bar and hand are drawn over it.
fn over_the_table(window: Vec2) -> Rect {
    Rect::new(
        EDGE,
        TOP_CLEAR,
        window.x - EDGE,
        window.y - crate::hud::HAND_ZONE_H,
    )
}

/// A panel as the overlay builds it, with its head and the fold button on
/// the head, and the two systems that move it and keep it where it is.
struct Harness {
    app: App,
    panel: Entity,
    head: Entity,
    fold: Entity,
}

fn harness() -> Harness {
    let mut app = App::new();
    app.add_message::<PointerPress>()
        .add_message::<PointerRelease>()
        .init_resource::<Time>()
        .init_resource::<crate::prefs::Prefs>()
        .init_resource::<StackFold>()
        .init_resource::<StackDrag>()
        .init_resource::<crate::settings::ClientSettings>()
        .insert_resource(Duel {
            hand_shown: 1.0,
            ..default()
        })
        .add_systems(Update, (stack_drag, fold_the_stack).chain());
    let mut window = Window::default();
    window.resolution.set(WINDOW.x, WINDOW.y);
    window.set_cursor_position(Some(Vec2::new(1200.0, 70.0)));
    app.world_mut().spawn((window, PrimaryWindow));
    let panel = app
        .world_mut()
        .spawn((
            StackPanel,
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
        ))
        .id();
    let head = app.world_mut().spawn((StackGrip, Node::default())).id();
    let fold = app
        .world_mut()
        .spawn((StackButton("ToggleStack"), Node::default()))
        .id();
    app.world_mut().entity_mut(head).add_child(fold);
    app.world_mut().entity_mut(panel).add_child(head);
    app.update();
    Harness {
        app,
        panel,
        head,
        fold,
    }
}

impl Harness {
    fn location(&mut self) -> Location {
        use bevy::camera::NormalizedRenderTarget;
        let window = self
            .app
            .world_mut()
            .query_filtered::<Entity, With<PrimaryWindow>>()
            .single(self.app.world())
            .expect("the harness made a window");
        let target = WindowRef::Entity(window)
            .normalize(Some(window))
            .expect("a window is a render target");
        Location {
            target: NormalizedRenderTarget::Window(target),
            position: Vec2::ZERO,
        }
    }

    fn press(&mut self, entity: Entity, count: u8) {
        let location = self.location();
        let event = crate::test_pointer::Press {
            button: PointerButton::Primary,
            hit: HitData::new(entity, 0.0, None, None),
            count,
        };
        self.app.world_mut().write_message(crate::test_pointer::aim(
            PointerId::Mouse,
            location,
            event,
            entity,
        ));
        self.app.update();
    }

    fn release(&mut self, entity: Entity) {
        self.release_button(entity, PointerButton::Primary);
    }

    fn release_button(&mut self, entity: Entity, button: PointerButton) {
        let location = self.location();
        let event = crate::test_pointer::Release {
            button,
            hit: HitData::new(entity, 0.0, None, None),
        };
        self.app.world_mut().write_message(crate::test_pointer::aim(
            PointerId::Mouse,
            location,
            event,
            entity,
        ));
        self.app.update();
    }

    /// Moves the cursor and runs one frame.
    fn cursor_to(&mut self, at: Vec2) {
        let mut windows = self
            .app
            .world_mut()
            .query_filtered::<&mut Window, With<PrimaryWindow>>();
        windows
            .single_mut(self.app.world_mut())
            .expect("a window")
            .set_cursor_position(Some(at));
        self.app.update();
    }

    fn resize(&mut self, size: Vec2) {
        let mut windows = self
            .app
            .world_mut()
            .query_filtered::<&mut Window, With<PrimaryWindow>>();
        windows
            .single_mut(self.app.world_mut())
            .expect("a window")
            .resolution
            .set(size.x, size.y);
        self.app.update();
    }

    fn place(&self) -> Option<StackPanelPlace> {
        self.app
            .world()
            .resource::<crate::settings::ClientSettings>()
            .stack_panel_at
    }

    /// The panel's drawn rectangle in a window `window` wide: left, top,
    /// right edge and the most it may reach down to.
    fn drawn(&self, window: Vec2) -> Rect {
        let node = self.app.world().get::<Node>(self.panel).expect("a node");
        let at = |value: Val| match value {
            Val::Px(px) => px,
            other => panic!("the panel's place is {other:?}, not pixels"),
        };
        let right = window.x - at(node.right);
        let left = right - at(node.width);
        let top = at(node.top);
        Rect::new(left, top, right, top + at(node.max_height))
    }
}

/// Where it stands until moved: under the report button, as always.
#[test]
fn an_unmoved_panel_stands_in_its_column() {
    let h = harness();
    assert_eq!(h.place(), None);
    let drawn = h.drawn(WINDOW);
    assert!((drawn.max.x - (WINDOW.x - EDGE)).abs() < 0.01, "{drawn:?}");
    assert!((drawn.min.y - TOP_CLEAR).abs() < 0.01, "{drawn:?}");
}

/// The head takes the panel along with the hand, wherever in the window;
/// the window holds it whole on every side; the release lets go; and a
/// window made smaller moves the panel inside it without forgetting where
/// the player put it.
#[test]
fn the_head_drags_the_panel_and_the_window_holds_it_whole() {
    let mut h = harness();
    let start = corner(column());
    h.press(h.head, 1);
    h.cursor_to(Vec2::new(700.0, 300.0));
    let moved = Vec2::new(700.0, 300.0) - Vec2::new(1200.0, 70.0);
    let place = h.place().expect("the drag put the panel somewhere");
    assert!(
        (Vec2::new(place.left, place.top) - (start + moved)).length() < 0.01,
        "the panel follows the hand: {place:?}"
    );
    let drawn = h.drawn(WINDOW);
    assert!(
        (drawn.min - (start + moved)).length() < 0.01,
        "and is drawn there: {drawn:?}"
    );
    let table = over_the_table(WINDOW);
    assert!(drawn.max.y <= table.max.y + 0.01, "{drawn:?}");

    // Far past every edge: held whole over the table, under the corner
    // buttons and over the hand zone.
    for far in [
        Vec2::new(-3000.0, -3000.0),
        Vec2::new(5000.0, 5000.0),
        Vec2::new(-3000.0, 5000.0),
        Vec2::new(5000.0, -3000.0),
    ] {
        h.cursor_to(far);
        let drawn = h.drawn(WINDOW);
        assert!(
            table.contains(drawn.min + 0.01) && table.contains(drawn.max - 0.01),
            "dragged towards {far}, the panel stands at {drawn:?} outside {table:?}"
        );
        assert!(
            drawn.height() >= PLACED_LEAST - 0.01,
            "and keeps its head and a row: {drawn:?}"
        );
    }

    // Let go at the bottom left; the hand moving on moves nothing.
    h.release(h.head);
    let kept = h.place().expect("kept");
    h.cursor_to(Vec2::new(400.0, 200.0));
    assert_eq!(h.place(), Some(kept), "a released panel stays put");
    assert!(!h.app.world().resource::<StackDrag>().holding());

    // A smaller window: the panel stands inside it, and the place the
    // player chose is not overwritten by the clamp.
    let small = Vec2::new(1280.0, 720.0);
    h.resize(small);
    let drawn = h.drawn(small);
    let table = over_the_table(small);
    assert!(
        table.contains(drawn.min + 0.01) && table.contains(drawn.max - 0.01),
        "after the window shrank the panel stands at {drawn:?} outside {table:?}"
    );
    assert_eq!(h.place(), Some(kept), "the clamp is never written back");
}

/// Its fold button stands on the head and is pressed to fold, never to take
/// hold; a click on the head that does not move moves nothing either, so
/// nothing is stored for a panel nobody moved.
#[test]
fn the_fold_button_and_a_still_click_move_nothing() {
    let mut h = harness();
    h.press(h.fold, 1);
    h.cursor_to(Vec2::new(500.0, 500.0));
    h.release(h.fold);
    assert_eq!(h.place(), None, "the fold button took hold of the panel");

    h.cursor_to(Vec2::new(1200.0, 70.0));
    h.press(h.head, 1);
    h.cursor_to(Vec2::new(1201.0, 71.0));
    h.release(h.head);
    assert_eq!(h.place(), None, "a hand's wobble while clicking is no drag");
    let drawn = h.drawn(WINDOW);
    assert!((drawn.max.x - (WINDOW.x - EDGE)).abs() < 0.01, "{drawn:?}");
}

/// A double click on the head puts a moved panel back in its column.
#[test]
fn a_double_click_on_the_head_puts_it_back() {
    let mut h = harness();
    h.press(h.head, 1);
    h.cursor_to(Vec2::new(300.0, 400.0));
    h.release(h.head);
    assert!(h.place().is_some());
    h.press(h.head, 1);
    h.release(h.head);
    h.press(h.head, 2);
    h.release(h.head);
    assert_eq!(h.place(), None);
    let drawn = h.drawn(WINDOW);
    assert!((drawn.max.x - (WINDOW.x - EDGE)).abs() < 0.01, "{drawn:?}");
    assert!((drawn.min.y - TOP_CLEAR).abs() < 0.01, "{drawn:?}");
}

/// A phone's panel stands where the drawer leaves it room, and a place kept
/// from a desktop does not move it there.
#[test]
fn a_phone_keeps_its_own_place() {
    let phone = Vec2::new(844.0, 390.0);
    let kept = Some(StackPanelPlace {
        left: 20.0,
        top: 200.0,
    });
    assert_eq!(
        room_for(phone, (0.0, 0.0), kept, 0.0),
        panel_room(phone, 0.0, 0.0)
    );
}

/// A place read from a file that holds no number stands the panel in its
/// column, and a place on the window is taken as it is.
#[test]
fn a_kept_place_is_read_through_the_window() {
    let column = column();
    let broken = StackPanelPlace {
        left: f32::NAN,
        top: f32::INFINITY,
    };
    let room = placed(WINDOW, broken, column, (0.0, 0.0));
    assert!((room.right - column.right).abs() < 0.01, "{room:?}");
    assert!((room.top - column.top).abs() < 0.01, "{room:?}");
    let room = placed(
        WINDOW,
        StackPanelPlace {
            left: 100.0,
            top: 150.0,
        },
        column,
        (0.0, 0.0),
    );
    assert!((corner(room) - Vec2::new(100.0, 150.0)).length() < 0.01);
    assert!(room.max_height <= column.max_height + 0.01);
}

/// A drag ends in no click: a press and release on the head answer nothing
/// the table hears — no stop marked on an entry, no action sent, nothing
/// folded — and the panel has moved.
#[test]
fn a_drag_by_the_head_answers_nothing_but_the_move() {
    use baylee_client_core::test_support::{ViewBuilder, printed};
    let view = ViewBuilder::new(2)
        .with_stack(vec![printed(99, 0, "Lightning Bolt", 1)])
        .build();
    let mut duel = Duel::default();
    duel.receive_view(view);
    let mut app = crate::input::tests::pointer_app(duel);
    app.add_message::<PointerPress>()
        .add_message::<PointerRelease>()
        .init_resource::<StackDrag>()
        .init_resource::<StackFold>()
        .add_systems(Update, stack_drag.before(crate::input::pointer));
    let mut window = Window::default();
    window.resolution.set(WINDOW.x, WINDOW.y);
    window.set_cursor_position(Some(Vec2::new(1200.0, 70.0)));
    app.world_mut().spawn((window, PrimaryWindow));
    let head = app.world_mut().spawn((StackGrip, Node::default())).id();
    let mut h = Harness {
        app,
        panel: head,
        head,
        fold: head,
    };
    h.press(head, 1);
    h.cursor_to(Vec2::new(600.0, 400.0));
    h.release(head);
    crate::input::tests::click(&mut h.app, head);
    h.app.update();
    assert!(h.place().is_some(), "the panel moved");
    let duel = h.app.world().resource::<Duel>();
    assert_eq!(duel.stack_selected, None, "a drag marked a stop");
    assert!(duel.outbox().is_empty(), "a drag sent {:?}", duel.outbox());
}

/// A panel let down low stands up as far as its head and the controls of a
/// new entry need to keep a top row above the hand zone, and goes back down
/// to where the player put it once they are gone; the place kept is the
/// player's throughout, and a rebuilt panel not laid out yet does not drop.
#[test]
fn a_low_panel_stands_up_for_its_controls_and_back_down() {
    let mut h = harness();
    let column = column();
    let foot = column.top + column.max_height;
    let low = StackPanelPlace {
        left: 200.0,
        top: foot - PLACED_LEAST,
    };
    h.app
        .world_mut()
        .resource_mut::<crate::settings::ClientSettings>()
        .stack_panel_at = Some(low);
    let list = h
        .app
        .world_mut()
        .spawn((StackViewport, Node::default()))
        .id();
    h.app.world_mut().entity_mut(h.panel).add_child(list);
    let laid = |h: &mut Harness, panel: f32, listed: f32| {
        for (entity, tall) in [(h.panel, panel), (list, listed)] {
            let mut node = h
                .app
                .world_mut()
                .get_mut::<ComputedNode>(entity)
                .expect("laid out");
            node.size.y = tall;
            node.inverse_scale_factor = 1.0;
        }
        h.app.update();
        h.drawn(WINDOW)
    };
    // An ability of the player's: the run button, the policy rows.
    let drawn = laid(&mut h, 420.0, 120.0);
    assert!(
        (drawn.min.y - (foot - 300.0 - STACK_FULL_HEIGHT)).abs() < 0.6,
        "the panel stands at {drawn:?} and its head, controls and a row need {}",
        300.0 + STACK_FULL_HEIGHT
    );
    assert!((drawn.max.y - foot).abs() < 0.6, "{drawn:?}");
    assert_eq!(h.place(), Some(low), "the player's place is kept");
    // A rebuild: the new panel is not laid out yet, and it stays up.
    let drawn = laid(&mut h, 0.0, 0.0);
    assert!(
        (drawn.min.y - (foot - 300.0 - STACK_FULL_HEIGHT)).abs() < 0.6,
        "a rebuilt panel dropped to {drawn:?}"
    );
    // A spell of the opponent's: no controls but the run button.
    let drawn = laid(&mut h, 180.0, 140.0);
    assert!(
        (drawn.min.y - low.top).abs() < 0.6,
        "the panel stayed up at {drawn:?} after its controls went"
    );
}

/// The players' strip stands on the hand zone at the window's left, drawn
/// over the table's HUD: a panel let down beside it ends over it, and one
/// put clear of it to the right reaches its column's foot.
#[test]
fn a_panel_beside_the_players_strip_ends_over_it() {
    let column = column();
    let foot = column.top + column.max_height;
    let strip = 880.0;
    let low = |left: f32| {
        placed(
            WINDOW,
            StackPanelPlace {
                left,
                top: WINDOW.y,
            },
            column,
            (0.0, strip),
        )
    };
    let beside = low(100.0);
    assert!(
        (beside.top + beside.max_height - (foot - crate::hud::ledge::players::STRIPS_H)).abs()
            < 0.01,
        "beside the strip the panel ends at {}",
        beside.top + beside.max_height
    );
    let clear = low(900.0);
    assert!(
        (clear.top + clear.max_height - foot).abs() < 0.01,
        "clear of the strip the panel ends at {}",
        clear.top + clear.max_height
    );
}

impl Harness {
    /// Gives the panel a list under its head, as the overlay builds it.
    fn with_list(&mut self) -> Entity {
        let list = self
            .app
            .world_mut()
            .spawn((StackViewport, Node::default()))
            .id();
        self.app.world_mut().entity_mut(self.panel).add_child(list);
        list
    }

    /// Lays the panel out `panel` tall with a list `listed` tall, runs one
    /// frame and answers where the panel is drawn.
    fn lay(&mut self, list: Entity, panel: f32, listed: f32) -> Rect {
        for (entity, tall) in [(self.panel, panel), (list, listed)] {
            let mut node = self
                .app
                .world_mut()
                .get_mut::<ComputedNode>(entity)
                .expect("laid out");
            node.size.y = tall;
            node.inverse_scale_factor = 1.0;
        }
        self.app.update();
        self.drawn(WINDOW)
    }

    fn holding(&self) -> bool {
        self.app.world().resource::<StackDrag>().holding()
    }
}

/// A panel let down low and stood up for its controls is taken where it is
/// drawn: the hand that presses its head keeps the spot on the head it
/// pressed for the whole drag, and the panel does not jump to the place
/// kept under it.
#[test]
fn a_panel_stood_up_for_its_controls_is_taken_where_it_is_drawn() {
    let mut h = harness();
    let column = column();
    let foot = column.top + column.max_height;
    h.app
        .world_mut()
        .resource_mut::<crate::settings::ClientSettings>()
        .stack_panel_at = Some(StackPanelPlace {
        left: 200.0,
        top: foot - PLACED_LEAST,
    });
    let list = h.with_list();
    let drawn = h.lay(list, 420.0, 120.0);
    assert!(
        drawn.min.y < foot - PLACED_LEAST - 100.0,
        "the panel stands up for its controls: {drawn:?}"
    );
    let on_the_head = drawn.min + Vec2::new(40.0, 20.0);
    h.cursor_to(on_the_head);
    h.press(h.head, 1);
    // Up and to the right, clear of every edge the window holds it to.
    let moved = Vec2::new(250.0, -150.0);
    h.cursor_to(on_the_head + moved);
    let now = h.drawn(WINDOW);
    assert!(
        (now.min - (drawn.min + moved)).length() < 0.6,
        "the panel stood at {:?} and moved {moved} with the hand to {:?}",
        drawn.min,
        now.min
    );
    h.release(h.head);
    assert!(!h.holding());
}

/// Only the primary button's release lets go: a right click during the
/// drag leaves the panel in the hand.
#[test]
fn another_buttons_release_leaves_the_panel_held() {
    let mut h = harness();
    h.press(h.head, 1);
    h.cursor_to(Vec2::new(700.0, 300.0));
    h.release_button(h.head, PointerButton::Secondary);
    assert!(h.holding(), "a right click let go of the panel");
    h.cursor_to(Vec2::new(600.0, 350.0));
    let place = h.place().expect("moved");
    let start = corner(column());
    let moved = Vec2::new(600.0, 350.0) - Vec2::new(1200.0, 70.0);
    assert!(
        (Vec2::new(place.left, place.top) - (start + moved)).length() < 0.01,
        "the panel still follows the hand: {place:?}"
    );
    h.release(h.head);
    assert!(!h.holding());
}

/// A primary button let go where no release reaches the panel — outside
/// the window — lets go of it all the same: the cursor coming back with the
/// button up moves nothing, and the place the drag reached is kept.
#[test]
fn a_mouse_that_let_go_outside_the_window_has_let_go() {
    let mut h = harness();
    h.app
        .init_resource::<ButtonInput<MouseButton>>()
        .world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    h.press(h.head, 1);
    h.cursor_to(Vec2::new(700.0, 300.0));
    assert!(h.holding());
    let reached = h.place().expect("the drag moved the panel");

    // Out of the window, the button let go there: no release arrives.
    h.app
        .world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .release(MouseButton::Left);
    let mut windows = h
        .app
        .world_mut()
        .query_filtered::<&mut Window, With<PrimaryWindow>>();
    windows
        .single_mut(h.app.world_mut())
        .expect("a window")
        .set_cursor_position(None);
    h.app.update();
    assert!(
        !h.holding(),
        "a hand with the button up still holds the panel"
    );

    // Back over the window, the button up: the panel stays where it was.
    h.cursor_to(Vec2::new(300.0, 500.0));
    assert_eq!(
        h.place(),
        Some(reached),
        "the panel followed a hand that let go"
    );
    assert!(!h.holding());
}
