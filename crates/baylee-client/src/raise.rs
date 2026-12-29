//! Room for a phone's keyboard, which lies over the window and moves nothing.
//!
//! In a browser the page moves the whole canvas up by what the tapped field lacks.
//! In an app everything drawn over the table goes up by as much, each root by its
//! transform: hits follow it, and nothing is laid out anew. A lobby's own field
//! is the exception, whose form knows better how far it has to go
//! (`lobby::field::lift_form`), and so is a chat, which stands on the keyboard and
//! lacks nothing.

use crate::softkeys::SoftKeyboard;
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiSystems, UiTransform};
use bevy::window::PrimaryWindow;

/// Whoever moves a root by itself has done so before.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Raise;

pub(crate) fn install(app: &mut App) {
    app.add_systems(PostUpdate, raise.in_set(Raise).before(UiSystems::Layout));
}

/// One frame of the way from where something is to where a keyboard sends it.
pub(crate) fn eased(now: f32, to: f32, seconds: f32, still: bool) -> f32 {
    let left = to - now;
    if still || left.abs() < 0.75 {
        to
    } else {
        now + left * (1. - (-26. * seconds).exp())
    }
}

/// A root that was moved: where its own motion has it, and where it was put.
struct Moved {
    root: Entity,
    own: Val,
    put: Val,
}

type Roots<'w, 's> =
    Query<'w, 's, (Entity, &'static ComputedNode, &'static mut UiTransform), Without<ChildOf>>;

#[allow(clippy::too_many_arguments)] // a Bevy system: the keyboard, the screen and what moves
fn raise(
    soft: Option<ResMut<SoftKeyboard>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    ui: Option<Res<UiScale>>,
    time: Option<Res<Time<Real>>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut roots: Roots,
    mut up: Local<f32>,
    mut moved: Local<Vec<Moved>>,
) {
    let (Some(mut soft), Ok(window)) = (soft, windows.single()) else {
        return;
    };
    let soft = soft.bypass_change_detection();
    let to = soft.raise();
    if to <= 0. && *up <= 0. {
        return;
    }
    // What a finger is on stays under it.
    if !soft.is_touched() {
        let seconds = time.map_or(1., |time| time.delta_secs());
        let still = prefs.is_some_and(|prefs| prefs.all().reduce_motion);
        *up = eased(*up, to, seconds, still);
    }
    soft.raised(*up);
    let pixels = window.scale_factor() * ui.map_or(1., |ui| ui.0);
    shift(*up / pixels.max(f32::EPSILON), &mut roots, &mut moved);
}

/// Puts every root `by` points above where it would be. A form that was drawn
/// anew since the last frame is a new root and goes there at once.
fn shift(by: f32, roots: &mut Roots, moved: &mut Vec<Moved>) {
    let before = std::mem::take(moved);
    for (root, node, mut transform) in roots {
        let now = transform.translation.y;
        // Its own motion may have written over what was put there.
        let own = (before.iter())
            .find(|it| it.root == root && it.put == now)
            .map_or(now, |it| it.own);
        let put = if by > 0. {
            let points = match own {
                Val::Px(points) => points,
                Val::Percent(part) => part / 100. * node.size().y * node.inverse_scale_factor(),
                _ => 0.,
            };
            Val::Px(points - by)
        } else {
            own
        };
        if now != put {
            transform.translation.y = put;
        }
        if by > 0. {
            moved.push(Moved { root, own, put });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Resource, Default)]
    struct By(f32);

    fn app() -> App {
        let mut app = App::new();
        app.init_resource::<By>().add_systems(
            Update,
            |by: Res<By>, mut roots: Roots, mut moved: Local<Vec<Moved>>| {
                shift(by.0, &mut roots, &mut moved);
            },
        );
        app
    }

    fn stands(app: &mut App, by: f32, root: Entity) -> Val {
        app.insert_resource(By(by));
        app.update();
        app.world().get::<UiTransform>(root).unwrap().translation.y
    }

    #[test]
    fn every_root_goes_up_and_comes_back_to_its_own_place() {
        let mut app = app();
        let still = app.world_mut().spawn(Node::default()).id();
        let own = UiTransform::from_translation(Val2::percent(0., 50.));
        let placed = app
            .world_mut()
            .spawn((
                Node::default(),
                own,
                ComputedNode {
                    size: Vec2::new(80., 40.),
                    ..ComputedNode::DEFAULT
                },
            ))
            .id();
        let child = app
            .world_mut()
            .spawn((Node::default(), ChildOf(still)))
            .id();
        for by in [30., 30., 100.] {
            assert_eq!(stands(&mut app, by, still), Val::Px(-by));
            assert_eq!(stands(&mut app, by, placed), Val::Px(20. - by));
            assert_eq!(stands(&mut app, by, child), Val::Px(0.), "with its root");
        }
        // Drawn anew while the keyboard is up.
        let anew = app.world_mut().spawn(Node::default()).id();
        assert_eq!(stands(&mut app, 100., anew), Val::Px(-100.));
        // The root's own motion goes on beneath.
        app.world_mut()
            .get_mut::<UiTransform>(still)
            .unwrap()
            .translation
            .y = Val::Px(8.);
        assert_eq!(stands(&mut app, 100., still), Val::Px(-92.));
        assert_eq!(stands(&mut app, 0., still), Val::Px(8.));
        assert_eq!(stands(&mut app, 0., placed), Val::Percent(50.));
        assert_eq!(stands(&mut app, 0., anew), Val::Px(0.));
    }

    #[test]
    fn it_goes_there_in_a_few_frames_or_at_once() {
        assert_eq!(eased(0., 200., 0.016, true), 200.);
        let mut now = 0.;
        for _ in 0..30 {
            let next = eased(now, 200., 0.016, false);
            assert!(next >= now && next <= 200.);
            now = next;
        }
        assert_eq!(now, 200.);
    }
}
