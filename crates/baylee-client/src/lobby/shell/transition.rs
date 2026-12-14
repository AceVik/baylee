//! Navigation belongs to the page, so an asynchronously rebuilt body joins
//! the current movement. Headers, anchored menus and modal veils stay put.

use baylee_client_kit::motion::{self, ReduceMotion};
use bevy::prelude::*;

/// Mark just the padded content area beneath the header. The order follows
/// the route from the lobby into a deck, reversing on the way back.
#[derive(Component, Clone, Copy, PartialOrd, Ord, PartialEq, Eq, Debug)]
pub(crate) enum PageBody {
    Play,
    Tables,
    Decks,
    Builder,
}

#[derive(Resource, Default)]
pub(crate) struct ScreenTransition {
    last: Option<PageBody>,
    progress: f32,
    direction: f32,
}

impl ScreenTransition {
    fn advance(&mut self, page: PageBody, dt: f32, still: bool) -> f32 {
        if self.last != Some(page) {
            self.direction = if self.last.is_some_and(|last| page < last) {
                -1.
            } else {
                1.
            };
            self.progress = if self.last.is_some() { 0. } else { 1. };
            self.last = Some(page);
        }
        self.progress = motion::step(self.progress, motion::ZOOM_IN, dt, still);
        // A short, one-way ease with zero speed at rest. Keeping text at
        // native scale avoids a blurry frame at the end of the transition.
        self.direction * (1. - self.progress).powi(3)
    }
}

pub(crate) fn animate_screen_transition(
    time: Res<Time>,
    reduce: Option<Res<ReduceMotion>>,
    mut transition: ResMut<ScreenTransition>,
    mut pages: Query<(&PageBody, &Node, &mut UiTransform)>,
) {
    let Ok((&page, node, mut transform)) = pages.single_mut() else {
        if transition.last.is_some() {
            transition.last = None;
        }
        return;
    };
    if transition.last == Some(page) && transition.progress >= 1. {
        return;
    }
    let step = transition.advance(page, time.delta_secs(), ReduceMotion::on(reduce.as_deref()));
    // At every size the glass remains inside its own gutter, even next
    // to a camera cutout. Only the paint moves, never the flex layout.
    let gutter = match (node.padding.left, node.padding.right) {
        (Val::Px(l), Val::Px(r)) => l.min(r).clamp(0., 18.),
        _ => 0.,
    };
    let x = step * gutter * 0.75;
    let translation = if x.abs() < 0.01 {
        Val2::ZERO
    } else {
        Val2::px(x, 0.)
    };
    if transform.translation != translation {
        transform.translation = translation;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn frame(app: &mut App, body: Entity, ms: u64) -> f32 {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(ms));
        app.update();
        let transform = app.world().get::<UiTransform>(body).unwrap();
        assert_eq!(transform.scale, Vec2::ONE);
        let Val::Px(x) = transform.translation.x else {
            panic!("pixel offset")
        };
        x
    }

    fn body(app: &mut App, page: PageBody) -> Entity {
        app.world_mut()
            .spawn((
                page,
                Node {
                    padding: UiRect::all(px(8)),
                    ..default()
                },
            ))
            .id()
    }

    #[test]
    fn navigation_keeps_headers_and_overlays_fixed_across_rebuilds() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<ScreenTransition>()
            .add_systems(Update, animate_screen_transition);
        let fixed = UiTransform::from_scale(Vec2::splat(0.9));
        let overlay = app.world_mut().spawn((Node::default(), fixed)).id();
        let shelf = body(&mut app, PageBody::Decks);
        assert_eq!(frame(&mut app, shelf, 16), 0.);
        app.world_mut().despawn(shelf);
        let editor = body(&mut app, PageBody::Builder);
        let start = frame(&mut app, editor, 16);
        assert!(start > 0. && start < 8.);
        app.world_mut().despawn(editor);
        let editor = body(&mut app, PageBody::Builder);
        let rebuilt = frame(&mut app, editor, 16);
        assert!(rebuilt > 0. && rebuilt < start);
        assert_eq!(frame(&mut app, editor, 180), 0.);
        app.world_mut().despawn(editor);
        let back = body(&mut app, PageBody::Decks);
        assert!(frame(&mut app, back, 16) < 0.);
        app.insert_resource(ReduceMotion(true));
        assert_eq!(frame(&mut app, back, 0), 0.);
        app.world_mut().despawn(back);
        let still = body(&mut app, PageBody::Tables);
        assert_eq!(frame(&mut app, still, 16), 0.);
        assert_eq!(app.world().get::<UiTransform>(overlay), Some(&fixed));
    }
}
