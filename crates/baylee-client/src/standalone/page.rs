//! What the client tells the page around it (`web/boot.js`), and how it goes on
//! while nobody sees that page.

use bevy::prelude::*;
use bevy::window::RequestRedraw;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Resting>()
        .add_systems(PostStartup, || notify("baylee-ready"))
        .add_systems(First, wake_the_cameras)
        .add_systems(Last, rest_the_cameras);
}

pub(super) fn notify(kind: &'static str) {
    if let (Some(window), Ok(event)) = (web_sys::window(), web_sys::Event::new(kind)) {
        let _ = window.dispatch_event(&event);
    }
}

/// The cameras that rest since the last frame ended.
#[derive(Resource, Default)]
struct Resting(Vec<Entity>);

/// A hidden page still gets four frames a second (`playOnWhileHidden` in `boot.js`),
/// because what the game does for a player who looks elsewhere is done in frames.
/// They draw nothing: every camera rests once the game has taken its step, and is
/// awake again before the next, so nothing in the game sees it rest.
///
/// Each asks for the one after it: a window without the focus only asks when a timer
/// of the browser's has run out, and in a hidden page that may take a minute.
fn rest_the_cameras(
    mut resting: ResMut<Resting>,
    mut cameras: Query<(Entity, &mut Camera)>,
    mut next: MessageWriter<RequestRedraw>,
) {
    let hidden = web_sys::window()
        .and_then(|window| window.document())
        .is_some_and(|document| document.hidden());
    if !hidden {
        return;
    }
    next.write(RequestRedraw);
    for (entity, mut camera) in &mut cameras {
        if camera.is_active {
            camera.is_active = false;
            resting.0.push(entity);
        }
    }
}

fn wake_the_cameras(mut resting: ResMut<Resting>, mut cameras: Query<&mut Camera>) {
    if resting.0.is_empty() {
        return;
    }
    for entity in resting.0.drain(..) {
        if let Ok(mut camera) = cameras.get_mut(entity) {
            camera.is_active = true;
        }
    }
}
