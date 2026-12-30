//! One press on a control is one press, wherever in it the control is drawn
//! anew. Every frame here is a whole one: real pointer dispatch, then the
//! screen's own systems.

use super::super::{Clicks, UiButton, testing};
use bevy::picking::pointer::{PointerAction, PointerButton, PointerId};
use bevy::prelude::*;
use bevy::ui::InteractionDisabled;

const DOWN: PointerAction = PointerAction::Press(PointerButton::Primary);
const UP: PointerAction = PointerAction::Release(PointerButton::Primary);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct Deed(u8);

#[derive(Resource, Default)]
struct Done(Vec<u8>);

/// When this frame's `Update` takes the panel down and draws it anew: before
/// the reader of its clicks or after it.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq)]
enum Redraw {
    #[default]
    No,
    BeforeTheReader,
    AfterTheReader,
}

/// A panel of two buttons, each with a label the pointer can hit.
#[derive(Component)]
struct Panel;

fn draw(commands: &mut Commands) {
    commands.spawn(Panel).with_children(|panel| {
        for deed in [1, 2] {
            panel
                .spawn((UiButton, Deed(deed)))
                .with_child(Text::new("label"));
        }
    });
}

fn redraw(commands: &mut Commands, panels: &Query<Entity, With<Panel>>) {
    for panel in panels {
        commands.entity(panel).despawn();
    }
    draw(commands);
}

fn app() -> App {
    let mut app = testing::app();
    testing::at_pointer(&mut app, Deed(1));
    app.init_resource::<Done>()
        .init_resource::<Redraw>()
        .add_systems(Startup, |mut commands: Commands| draw(&mut commands))
        .add_systems(
            Update,
            (
                |when: Res<Redraw>, mut commands: Commands, panels: Query<Entity, With<Panel>>| {
                    if *when == Redraw::BeforeTheReader {
                        redraw(&mut commands, &panels);
                    }
                },
                |mut clicks: Clicks<Deed>, mut done: ResMut<Done>| {
                    done.0.extend(clicks.read().iter().map(|deed| deed.0));
                },
                |when: Res<Redraw>, mut commands: Commands, panels: Query<Entity, With<Panel>>| {
                    if *when == Redraw::AfterTheReader {
                        redraw(&mut commands, &panels);
                    }
                },
            )
                .chain(),
        );
    app.update();
    app
}

/// The button of `deed` standing now, or its label.
fn at(app: &mut App, deed: u8, label: bool) -> Entity {
    let mut buttons = app.world_mut().query::<(Entity, &Deed, &Children)>();
    let (button, _, children) = buttons
        .iter(app.world())
        .find(|(_, is, _)| is.0 == deed)
        .expect("drawn");
    if label { children[0] } else { button }
}

/// A frame with the pointer over what stands for `deed` now, in which the
/// panel is drawn anew as `when` says.
fn frame(app: &mut App, id: PointerId, over: (u8, bool), when: Redraw, actions: &[PointerAction]) {
    app.insert_resource(when);
    let target = at(app, over.0, over.1);
    testing::frame(app, id, Some(target), actions);
}

fn done(app: &App) -> &[u8] {
    &app.world().resource::<Done>().0
}

/// The panel is drawn anew in the frame the button goes down in, in one of
/// its own, in the frame it comes up in, or in all of them; before the
/// screen reads its clicks or after; under a mouse or a finger; with the
/// pointer on the button or on its label. Each time the press is answered
/// once.
#[test]
fn a_press_is_answered_once_wherever_its_panel_is_drawn_anew() {
    use Redraw::{AfterTheReader, BeforeTheReader, No};
    let whens = [No, BeforeTheReader, AfterTheReader];
    for id in [PointerId::Mouse, PointerId::Touch(1)] {
        for label in [false, true] {
            for down in whens {
                for between in whens {
                    for up in whens {
                        let mut app = app();
                        frame(&mut app, id, (1, label), No, &[]);
                        frame(&mut app, id, (1, label), down, &[DOWN]);
                        frame(&mut app, id, (1, label), between, &[]);
                        frame(&mut app, id, (1, label), up, &[UP]);
                        frame(&mut app, id, (1, label), No, &[]);
                        let case = [down, between, up].map(|when| match when {
                            No => "no",
                            BeforeTheReader => "before",
                            AfterTheReader => "after",
                        });
                        assert_eq!(done(&app), [1], "{id:?} label {label} {case:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn a_lift_without_a_current_hit_uses_the_last_touch() {
    let mut app = app();
    let id = PointerId::Touch(1);
    frame(&mut app, id, (1, true), Redraw::AfterTheReader, &[DOWN]);
    testing::frame(&mut app, id, None, &[UP]);
    assert!(
        !app.world()
            .resource::<bevy::picking::hover::HoverMap>()
            .contains_key(&id)
    );
    assert_eq!(done(&app), [1]);
}

#[test]
fn a_surviving_background_is_not_the_redrawn_button() {
    let mut app = app();
    let id = PointerId::Touch(1);
    let background = app.world_mut().spawn_empty().id();
    let button = at(&mut app, 1, false);
    app.insert_resource(Redraw::AfterTheReader);
    testing::frame_over(&mut app, id, &[button, background], &[DOWN]);
    testing::frame(&mut app, id, None, &[UP]);
    assert_eq!(done(&app), [1]);
}

/// A touchpad tap or a quick click on a slow page can end in the very
/// next frame.
#[test]
fn a_release_in_the_frame_after_the_redraw_is_the_click() {
    for when in [Redraw::BeforeTheReader, Redraw::AfterTheReader] {
        let mut app = app();
        frame(&mut app, PointerId::Mouse, (1, false), when, &[DOWN]);
        frame(&mut app, PointerId::Mouse, (1, false), Redraw::No, &[UP]);
        frame(&mut app, PointerId::Mouse, (1, false), Redraw::No, &[]);
        assert_eq!(done(&app), [1]);
        // And the next click is a click of its own.
        let button = at(&mut app, 2, false);
        testing::click(&mut app, button);
        assert_eq!(done(&app), [1, 2]);
    }
}

/// The label alone is drawn anew, or the pointer comes down on one part of a
/// button and up on another: the button is the same one, and pressed.
#[test]
fn a_button_whose_label_changed_under_the_pointer_is_still_pressed() {
    let mut app = app();
    let button = at(&mut app, 1, false);
    let label = at(&mut app, 1, true);
    testing::frame(&mut app, PointerId::Mouse, Some(label), &[DOWN]);
    app.world_mut().entity_mut(label).despawn();
    let label = app
        .world_mut()
        .spawn((Text::new("other"), ChildOf(button)))
        .id();
    testing::frame(&mut app, PointerId::Mouse, Some(label), &[]);
    testing::frame(&mut app, PointerId::Mouse, Some(label), &[UP]);
    assert_eq!(done(&app), [1]);
}

#[test]
#[allow(clippy::too_many_lines)] // one control, and every way a press on it comes to nothing
fn what_is_no_press_on_the_redrawn_control_stays_none() {
    let away = Redraw::AfterTheReader;

    // Let go over another control.
    let mut other = app();
    frame(&mut other, PointerId::Mouse, (1, false), away, &[DOWN]);
    frame(&mut other, PointerId::Mouse, (2, false), Redraw::No, &[UP]);
    frame(&mut other, PointerId::Mouse, (2, false), Redraw::No, &[]);
    assert!(done(&other).is_empty(), "came up on another button");

    // Let go beside every control.
    let mut beside = app();
    frame(&mut beside, PointerId::Mouse, (1, false), away, &[DOWN]);
    testing::frame(&mut beside, PointerId::Mouse, None, &[UP]);
    testing::frame(&mut beside, PointerId::Mouse, None, &[]);
    assert!(done(&beside).is_empty(), "came up on nothing");

    // Drawn anew out of use.
    let mut off = app();
    frame(&mut off, PointerId::Mouse, (1, false), away, &[DOWN]);
    let button = at(&mut off, 1, false);
    off.world_mut()
        .entity_mut(button)
        .insert(InteractionDisabled);
    frame(&mut off, PointerId::Mouse, (1, false), Redraw::No, &[UP]);
    frame(&mut off, PointerId::Mouse, (1, false), Redraw::No, &[]);
    assert!(done(&off).is_empty(), "disabled by the time it came up");

    // Pressed while out of use, and drawn anew in use.
    let mut late = app();
    let button = at(&mut late, 1, false);
    late.world_mut()
        .entity_mut(button)
        .insert(InteractionDisabled);
    frame(&mut late, PointerId::Mouse, (1, false), away, &[DOWN]);
    frame(&mut late, PointerId::Mouse, (1, false), Redraw::No, &[UP]);
    frame(&mut late, PointerId::Mouse, (1, false), Redraw::No, &[]);
    assert!(done(&late).is_empty(), "disabled when it was pressed");

    // Another finger's release.
    let mut fingers = app();
    frame(&mut fingers, PointerId::Touch(1), (1, false), away, &[DOWN]);
    frame(
        &mut fingers,
        PointerId::Touch(2),
        (1, false),
        Redraw::No,
        &[UP],
    );
    assert!(done(&fingers).is_empty(), "the first finger is still down");

    // Taken back by the system.
    let mut cancelled = app();
    frame(
        &mut cancelled,
        PointerId::Touch(1),
        (1, false),
        away,
        &[DOWN],
    );
    frame(
        &mut cancelled,
        PointerId::Touch(1),
        (1, false),
        Redraw::No,
        &[PointerAction::Cancel],
    );
    frame(
        &mut cancelled,
        PointerId::Touch(1),
        (1, false),
        Redraw::No,
        &[UP],
    );
    assert!(done(&cancelled).is_empty(), "cancelled");

    // A finger that swiped.
    let mut swiped = app();
    frame(&mut swiped, PointerId::Touch(1), (1, false), away, &[DOWN]);
    let delta = Vec2::new(super::super::TOUCH_SLOP * 2.0, 0.0);
    frame(
        &mut swiped,
        PointerId::Touch(1),
        (1, false),
        Redraw::No,
        &[PointerAction::Move { delta }],
    );
    frame(
        &mut swiped,
        PointerId::Touch(1),
        (1, false),
        Redraw::No,
        &[UP],
    );
    frame(
        &mut swiped,
        PointerId::Touch(1),
        (1, false),
        Redraw::No,
        &[],
    );
    assert!(done(&swiped).is_empty(), "a swipe is no press");

    // The right button.
    let mut right = app();
    let secondary = PointerButton::Secondary;
    frame(
        &mut right,
        PointerId::Mouse,
        (1, false),
        away,
        &[PointerAction::Press(secondary)],
    );
    frame(
        &mut right,
        PointerId::Mouse,
        (1, false),
        Redraw::No,
        &[PointerAction::Release(secondary)],
    );
    assert!(done(&right).is_empty(), "the right button presses nothing");
}

/// The control in the place is another one. A question at the table that
/// changed under the finger must not take the answer meant for the last.
#[test]
fn a_button_that_does_something_else_now_is_not_pressed() {
    let mut app = app();
    frame(
        &mut app,
        PointerId::Mouse,
        (1, false),
        Redraw::AfterTheReader,
        &[DOWN],
    );
    let button = at(&mut app, 1, false);
    app.world_mut().entity_mut(button).insert(Deed(3));
    testing::frame(&mut app, PointerId::Mouse, Some(button), &[UP]);
    testing::frame(&mut app, PointerId::Mouse, Some(button), &[]);
    assert!(done(&app).is_empty());
}

/// A reader of Bevy's own clicks (the lobby's) asks what a clicked node that
/// is gone by now did. Bevy clicks a control out of use as well: it did
/// nothing, and a redraw in the frame of the click does not make it do it.
#[test]
fn a_control_out_of_use_did_nothing_when_it_is_gone_either() {
    use bevy::picking::events::PointerClick;
    #[derive(Resource, Default)]
    struct Told(Vec<Option<u8>>);
    let read = |mut clicks: MessageReader<PointerClick>,
                clicked: super::Clicked,
                mut told: ResMut<Told>| {
        let did = |click: &PointerClick| clicked.gone::<Deed>(click.entity).map(|deed| deed.0);
        told.0.extend(clicks.read().map(did));
    };
    for (out_of_use, did) in [(false, Some(1)), (true, None)] {
        let mut app = app();
        app.init_resource::<Told>().add_systems(PostUpdate, read);
        if out_of_use {
            let button = at(&mut app, 1, false);
            app.world_mut()
                .entity_mut(button)
                .insert(InteractionDisabled);
        }
        frame(&mut app, PointerId::Mouse, (1, false), Redraw::No, &[DOWN]);
        let up = Redraw::BeforeTheReader;
        frame(&mut app, PointerId::Mouse, (1, false), up, &[UP]);
        assert_eq!(app.world().resource::<Told>().0, [did], "{out_of_use}");
    }
}

/// An observer on the control hears the click as well as a reader does.
#[test]
fn the_click_is_a_real_one() {
    #[derive(Resource, Default)]
    struct Heard(Vec<Entity>);
    let mut app = app();
    app.init_resource::<Heard>().add_observer(
        |click: On<bevy::picking::events::PointerClick>,
         deeds: Query<(), With<Deed>>,
         mut heard: ResMut<Heard>| {
            if deeds.contains(click.entity) {
                heard.0.push(click.entity);
            }
        },
    );
    frame(
        &mut app,
        PointerId::Mouse,
        (1, false),
        Redraw::AfterTheReader,
        &[DOWN],
    );
    let button = at(&mut app, 1, false);
    frame(&mut app, PointerId::Mouse, (1, true), Redraw::No, &[UP]);
    assert_eq!(app.world().resource::<Heard>().0, [button]);
}

/// Of two buttons that are both hit, the one that floats over the other gives
/// way, in whatever order the two were spawned and are told of the press. It
/// is a button like any other where nothing lies under it.
#[test]
fn a_floating_button_gives_way_to_a_button_under_it() {
    use super::super::GivesWay;
    let mut app = testing::app();
    app.init_resource::<Done>().add_systems(
        Update,
        |mut clicks: Clicks<Deed>, mut done: ResMut<Done>| {
            done.0.extend(clicks.read().iter().map(|deed| deed.0));
        },
    );
    for round in 0..8 {
        let world = app.world_mut();
        let floating = |world: &mut World| world.spawn((UiButton, GivesWay, Deed(1))).id();
        let under = |world: &mut World| {
            let button = world.spawn((UiButton, Deed(2))).id();
            world.spawn((Node::default(), ChildOf(button))).id()
        };
        let (over, word) = if round % 2 == 0 {
            let over = floating(world);
            (over, under(world))
        } else {
            let word = under(world);
            (floating(world), word)
        };
        for (hits, done) in [(&[over, word][..], 2), (&[word, over], 2), (&[over], 1)] {
            testing::click_over(&mut app, hits);
            let mut told = app.world_mut().resource_mut::<Done>();
            assert_eq!(std::mem::take(&mut told.0), [done], "round {round}");
        }
    }
}
