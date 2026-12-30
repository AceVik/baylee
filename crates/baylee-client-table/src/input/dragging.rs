use super::*;
use crate::hud::tray::stand;
use crate::hud::{TrayGrip, TrayPanel, TrayResize};
use bevy::picking::events::{PointerPress, PointerRelease};
use bevy::picking::pointer::{Location, PointerId};
use bevy::window::{PrimaryWindow, WindowRef};

/// A window with a sheet in it and nothing else.
///
/// The window is given a cursor because the system reads one: a press
/// with no cursor position starts no drag, which is the branch that keeps
/// a harness that never moved a mouse from throwing the sheet across the
/// band.
fn harness() -> (App, Entity, Entity, Entity) {
    let mut app = App::new();
    app.add_message::<PointerPress>()
        .add_message::<PointerRelease>()
        .init_resource::<Duel>()
        .init_resource::<ClientSettings>()
        // A drag of the corner ends with one rebuild asked for, which is
        // what re-tiles a grid packed at the old width.
        .init_resource::<crate::hud::TrayRevision>()
        .add_systems(Update, tray_drag);
    let mut window = Window::default();
    window.resolution.set(1728.0, 1052.0);
    window.set_cursor_position(Some(Vec2::new(800.0, 400.0)));
    let win = app.world_mut().spawn((window, PrimaryWindow)).id();
    // The node the overlay would have built: an explicit rectangle, so
    // that "it moved" is a comparison of two numbers rather than of a
    // number against `Auto`.
    let band = (1728.0, 1052.0 - crate::hud::EDGE - crate::hud::HAND_ZONE_H);
    let home = Placement::centred(band);
    let panel = app
        .world_mut()
        .spawn((
            TrayPanel,
            Node {
                position_type: PositionType::Absolute,
                left: px(home.left),
                top: px(home.top),
                width: px(home.width),
                height: px(home.height),
                ..default()
            },
        ))
        .id();
    let grip = app.world_mut().spawn((TrayGrip, Node::default())).id();
    let corner = app.world_mut().spawn((TrayResize, Node::default())).id();
    app.world_mut()
        .entity_mut(panel)
        .add_children(&[grip, corner]);
    let _ = win;
    app.world_mut()
        .resource_mut::<Duel>()
        .browser
        .open_at(baylee_client_core::BrowseZone::Stack);
    (app, panel, grip, corner)
}

/// Where the pointer is, as the picking backend would report it.
fn at(app: &mut App, position: Vec2) -> Location {
    use bevy::camera::NormalizedRenderTarget;
    let window = app
        .world_mut()
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .single(app.world())
        .expect("the harness made a window");
    let target = WindowRef::Entity(window)
        .normalize(Some(window))
        .expect("a window is a render target");
    Location {
        target: NormalizedRenderTarget::Window(target),
        position,
    }
}

fn press(app: &mut App, entity: Entity) {
    let location = at(app, Vec2::ZERO);
    let event = crate::test_pointer::Press {
        button: bevy::picking::pointer::PointerButton::Primary,
        hit: bevy::picking::backend::HitData::new(entity, 0.0, None, None),
        count: 1,
    };
    app.world_mut().write_message(crate::test_pointer::aim(
        PointerId::Mouse,
        location,
        event,
        entity,
    ));
}

fn release(app: &mut App, entity: Entity) {
    let location = at(app, Vec2::ZERO);
    let event = crate::test_pointer::Release {
        button: bevy::picking::pointer::PointerButton::Primary,
        hit: bevy::picking::backend::HitData::new(entity, 0.0, None, None),
    };
    app.world_mut().write_message(crate::test_pointer::aim(
        PointerId::Mouse,
        location,
        event,
        entity,
    ));
}

/// Moves the cursor and runs one frame.
fn cursor_to(app: &mut App, position: Vec2) {
    let window = app
        .world_mut()
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .single(app.world())
        .expect("the harness made a window");
    app.world_mut()
        .entity_mut(window)
        .get_mut::<Window>()
        .expect("a window")
        .set_cursor_position(Some(position));
    app.update();
}

fn node_of(app: &App, panel: Entity) -> Node {
    app.world()
        .entity(panel)
        .get::<Node>()
        .expect("a node")
        .clone()
}

#[test]
fn dragging_the_header_moves_the_sheet() {
    let (mut app, panel, grip, _) = harness();
    press(&mut app, grip);
    app.update();
    let before = node_of(&app, panel);

    cursor_to(&mut app, Vec2::new(860.0, 430.0));
    let after = node_of(&app, panel);
    assert_ne!(after.left, before.left, "the sheet did not move sideways");
    assert_ne!(after.top, before.top, "the sheet did not move down");
    assert_eq!(after.width, before.width, "a drag resized it");

    // The position is remembered, and it is the *settings* that hold it
    // rather than the node — so a rebuild for any other reason lands
    // where the pointer left it rather than back in the middle.
    assert!(
        app.world()
            .resource::<ClientSettings>()
            .zone_browser
            .is_some(),
        "nothing was remembered"
    );

    // And a release lets go: the sheet stops following the pointer.
    release(&mut app, grip);
    app.update();
    let parked = node_of(&app, panel);
    cursor_to(&mut app, Vec2::new(300.0, 200.0));
    assert_eq!(
        node_of(&app, panel).left,
        parked.left,
        "the sheet is still following a pointer nobody is holding"
    );
}

#[test]
fn dragging_the_corner_stretches_the_sheet() {
    let (mut app, panel, _, corner) = harness();
    press(&mut app, corner);
    app.update();
    let before = node_of(&app, panel);

    cursor_to(&mut app, Vec2::new(900.0, 500.0));
    let after = node_of(&app, panel);
    assert_ne!(after.width, before.width, "the corner did not stretch it");
    assert_eq!(after.left, before.left, "the corner moved the sheet");
}

/// And letting go of a resize does not reach for one either.
///
/// Kept after the gesture moved, because what it pins is the
/// *release*: the corner's drag ends with `settings.save()` and one
/// asked-for rebuild, and a release that also snapped to the band
/// would be invisible in the test above, which never moves the
/// cursor at all.
#[test]
fn dragging_the_corner_does_not_maximise_it() {
    let (mut app, panel, _, corner) = harness();
    let band = (1728.0, 1052.0 - crate::hud::EDGE - crate::hud::HAND_ZONE_H);
    press(&mut app, corner);
    app.update();
    cursor_to(&mut app, Vec2::new(900.0, 500.0));
    let stretched = node_of(&app, panel);
    release(&mut app, corner);
    app.update();

    assert_eq!(
        node_of(&app, panel).width,
        stretched.width,
        "letting go of a resize maximised the sheet"
    );
    assert_ne!(
        node_of(&app, panel).width,
        px(Placement::maximised(band).width)
    );
}

/// A press somewhere else is not a drag.
#[test]
fn pressing_the_sheet_itself_does_not_move_it() {
    let (mut app, panel, _, _) = harness();
    press(&mut app, panel);
    app.update();
    let before = node_of(&app, panel);
    cursor_to(&mut app, Vec2::new(1000.0, 600.0));
    assert_eq!(node_of(&app, panel).left, before.left);
}

/// A click on the corner changes nothing: filling the band is the head's
/// button (`hud::TrayMaximise`).
#[test]
fn clicking_the_corner_changes_nothing() {
    let (mut app, panel, _, corner) = harness();
    let home = node_of(&app, panel);
    press(&mut app, corner);
    app.update();
    release(&mut app, corner);
    app.update();
    let after = node_of(&app, panel);
    assert_eq!((after.width, after.left), (home.width, home.left));
    let settings = app.world().resource::<ClientSettings>();
    assert!(settings.zone_browser.is_none(), "nothing to remember");
}

/// The head's controls stand on what a drag takes hold of. Their press is
/// their own, or a hand that wobbles would move the dialog a pixel each time
/// it is put away.
#[test]
fn a_press_on_a_control_of_the_head_begins_no_drag() {
    let (mut app, panel, grip, _) = harness();
    let controls = [
        app.world_mut().spawn((TrayMinimise, Node::default())).id(),
        app.world_mut()
            .spawn((crate::hud::TrayMaximise, Node::default()))
            .id(),
        app.world_mut().spawn(Node::default()).id(),
    ];
    for control in controls {
        app.world_mut()
            .entity_mut(control)
            .insert(crate::ui_button::UiButton);
        app.world_mut().entity_mut(grip).add_child(control);
        press(&mut app, control);
        app.update();
        let before = node_of(&app, panel);
        cursor_to(&mut app, Vec2::new(1000.0, 600.0));
        assert_eq!(node_of(&app, panel).left, before.left);
        let settings = app.world().resource::<ClientSettings>();
        assert!(settings.zone_browser.is_none());
        release(&mut app, control);
        cursor_to(&mut app, Vec2::new(800.0, 400.0));
    }
}

/// Puts a question's dialog up in place of the player's own.
fn asked(app: &mut App, prompt: baylee_engine::choice::ChoicePrompt) {
    use baylee_client_core::test_support::ViewBuilder;
    use baylee_core::ids::PlayerId;
    let pending = baylee_engine::choice::Pending::ChooseCards {
        player: PlayerId::new(0),
        options: vec![ObjectId::new(7, 0)],
        min: 1,
        max: 1,
        prompt,
        total: None,
    };
    let view = ViewBuilder::new(2).build();
    let it = Interaction::new(pending, PlayerId::new(0));
    let mut duel = app.world_mut().resource_mut::<Duel>();
    duel.browser.follow(&view, Some(&it));
    assert!(duel.browser.for_choice());
    duel.interaction = Some(it);
    duel.view = Some(view);
}

/// A question's dialog can be put elsewhere, and only its own kind stands
/// there the next time.
#[test]
fn a_question_s_dialog_is_dragged_and_its_kind_remembers_where() {
    use baylee_engine::choice::ChoicePrompt;
    let (mut app, panel, grip, _) = harness();
    asked(&mut app, ChoicePrompt::SearchLibrary);
    let before = node_of(&app, panel);
    press(&mut app, grip);
    app.update();
    cursor_to(&mut app, Vec2::new(860.0, 430.0));
    release(&mut app, grip);
    app.update();
    assert_ne!(node_of(&app, panel).left, before.left);

    let world = app.world();
    let settings = world.resource::<ClientSettings>();
    assert!(settings.zone_browser.is_none(), "a look round stays put");
    let kinds: Vec<_> = settings.zone_habits.keys().collect();
    assert_eq!(kinds, [world.resource::<Duel>().browser.habit()]);
    assert!(matches!(
        world.resource::<Duel>().tray_stand,
        stand::Stand::At(_)
    ));
}

/// Let go at an edge the dialog stands against it; taken off, it has its own
/// size again.
#[test]
fn a_dialog_let_go_at_an_edge_stands_against_it_and_comes_off_again() {
    use baylee_client_core::browser::frame::Dock;
    let (mut app, panel, grip, _) = harness();
    let docked = |app: &App| {
        let world = app.world();
        stand::docked(world.resource::<Duel>(), world.resource::<ClientSettings>())
    };
    let own = node_of(&app, panel).width;
    press(&mut app, grip);
    app.update();
    cursor_to(&mut app, Vec2::new(900.0, 400.0));
    cursor_to(&mut app, Vec2::new(1720.0, 400.0));
    assert_eq!(docked(&app), None, "not before it is let go of");
    release(&mut app, grip);
    app.update();
    assert_eq!(docked(&app), Some(Dock::Right));

    // The next frame of the client draws it against the edge.
    let band = crate::hud::tray::band_in(Vec2::new(1728.0, 1052.0));
    let edge = Placement::docked(Dock::Right, band, None);
    let mut entity = app.world_mut().entity_mut(panel);
    write_node(&mut entity.get_mut::<Node>().unwrap(), edge);

    press(&mut app, grip);
    app.update();
    cursor_to(&mut app, Vec2::new(1000.0, 400.0));
    assert_eq!(docked(&app), None);
    assert_eq!(node_of(&app, panel).width, own);
    release(&mut app, grip);
    app.update();
    assert_eq!(docked(&app), None, "in the middle there is no edge");
}

fn write_node(node: &mut Node, place: Placement) {
    node.left = px(place.left);
    node.top = px(place.top);
    node.width = px(place.width);
    node.height = px(place.height);
}
