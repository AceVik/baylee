//! A row of tiles that is longer than its place and moves sideways: under a
//! finger or a mouse that drags it, with a wheel that turns that way, and by
//! itself to the tile the ring stands on.
#[allow(clippy::wildcard_imports)]
use super::*;
use bevy::input_focus::{InputFocus, InputFocusVisible};
use bevy::picking::events::{PointerPress, PointerScroll};
use bevy::picking::pointer::{PointerAction, PointerButton, PointerId, PointerInput};
use bevy::ui::UiGlobalTransform;

/// Such a row, by its question.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::lobby) struct Strip(&'static str);

/// The tile a row opens at.
#[derive(Component)]
pub(in crate::lobby) struct Lit;

/// A pointer that went down on a row and has not come up.
#[derive(Clone, Copy, Debug)]
struct Hand {
    pointer: PointerId,
    row: Strip,
    x: f32,
}

/// Where each row stands. The page is rebuilt with every choice, and a row
/// stays where the finger left it as long as the page is open.
#[derive(Resource, Default, Debug)]
pub(in crate::lobby) struct Strips {
    at: Vec<(Strip, f32)>,
    /// Who holds a row. A page rebuilt under the finger has other tiles, and
    /// Bevy's drag ends with the tile it began on; the row follows on.
    hands: Vec<Hand>,
    /// What the ring stood on when a row last went to it.
    ringed: Option<Entity>,
}

impl Strips {
    fn at(&self, strip: Strip) -> Option<f32> {
        let kept = self.at.iter().find(|(name, _)| *name == strip);
        kept.map(|(_, at)| *at)
    }

    fn keep(&mut self, strip: Strip, at: f32) {
        self.at.retain(|(name, _)| *name != strip);
        self.at.push((strip, at));
    }
}

/// The row for the answers of `question`.
pub(super) fn strip(commands: &mut Commands, kit: Kit, question: &'static str) -> Entity {
    commands
        .spawn((
            Strip(question),
            Node {
                width: percent(100),
                column_gap: kit.m.px(8.),
                overflow: Overflow::scroll_x(),
                flex_shrink: 0.,
                ..default()
            },
            ScrollPosition::default(),
            Pickable::default(),
        ))
        .observe(grab)
        .id()
}

/// A pointer goes down on a row or a tile of it.
fn grab(press: On<PointerPress>, rows: Query<&Strip>, mut strips: ResMut<Strips>) {
    if press.button == PointerButton::Primary
        && let Ok(row) = rows.get(press.entity)
    {
        let pointer = press.pointer.id;
        strips.hands.retain(|hand| hand.pointer != pointer);
        strips.hands.push(Hand {
            pointer,
            row: *row,
            x: press.pointer.location().position.x,
        });
    }
}

/// How far a row that shows `view` has to move so that `tile` is in it, with
/// a little of its neighbour. All in one unit.
fn towards(view: Rect, tile: Rect, beside: f32) -> f32 {
    if tile.min.x - beside < view.min.x {
        tile.min.x - beside - view.min.x
    } else {
        (tile.max.x + beside - view.max.x).max(0.)
    }
}

fn rect(node: &ComputedNode, at: &UiGlobalTransform) -> Rect {
    Rect::from_center_size(at.translation, node.size())
}

/// Moves the rows, and keeps where they stand.
#[allow(clippy::type_complexity)] // the rows, their tiles and what moves them
#[allow(clippy::needless_pass_by_value, clippy::too_many_arguments)]
pub(in crate::lobby) fn slide(
    mut strips: ResMut<Strips>,
    mut rows: Query<(
        Entity,
        &Strip,
        &mut ScrollPosition,
        &ComputedNode,
        &UiGlobalTransform,
        &Children,
    )>,
    lit: Query<(), With<Lit>>,
    tiles: Query<(&ComputedNode, &UiGlobalTransform)>,
    parents: Query<&ChildOf>,
    inputs: Option<MessageReader<PointerInput>>,
    wheels: Option<MessageReader<PointerScroll>>,
    focus: Option<Res<InputFocus>>,
    (visible, ui): (Option<Res<InputFocusVisible>>, Option<Res<UiScale>>),
) {
    if rows.is_empty() {
        if !strips.at.is_empty() {
            *strips = Strips::default();
        }
        return;
    }
    let ui = ui.map_or(1., |ui| ui.0);
    let mut held: Vec<(Strip, f32)> = Vec::new();
    for input in inputs.into_iter().flat_map(|mut inputs| {
        let read: Vec<PointerInput> = inputs.read().cloned().collect();
        read
    }) {
        let mine = |hand: &Hand| hand.pointer == input.pointer_id;
        let Some(at) = strips.hands.iter().position(mine) else {
            continue;
        };
        let to = input.location.position.x;
        let hand = &mut strips.hands[at];
        match input.action {
            // What it did before it went down moves nothing.
            PointerAction::Press(PointerButton::Primary) => {
                held.retain(|(row, _)| *row != hand.row);
            }
            PointerAction::Release(PointerButton::Primary) | PointerAction::Cancel => {
                strips.hands.swap_remove(at);
                continue;
            }
            _ => held.push((hand.row, (hand.x - to) / ui)),
        }
        hand.x = to;
    }
    let mut pushed: Vec<(Entity, f32)> = Vec::new();
    if let Some(mut wheels) = wheels {
        pushed.extend(wheels.read().map(|wheel| {
            let by = match wheel.unit {
                bevy::input::mouse::MouseScrollUnit::Line => wheel.x * 32.,
                bevy::input::mouse::MouseScrollUnit::Pixel => wheel.x / ui,
            };
            (wheel.entity, -by)
        }));
    }
    let ringed = visible
        .is_some_and(|on| on.0)
        .then(|| focus.and_then(|focus| focus.get()))
        .flatten();
    let news = ringed != strips.ringed;
    for (row, strip, mut at, node, place, children) in &mut rows {
        if node.size().x <= 0. {
            // Not laid out yet: it opens where it stood.
            if let Some(kept) = strips.at(*strip)
                && (at.x - kept).abs() > f32::EPSILON
            {
                at.x = kept;
            }
            continue;
        }
        let scale = node.inverse_scale_factor();
        let most = ((node.content_size().x - node.size().x) * scale).max(0.);
        let mut to = at.x;
        for (_, by) in held.iter().filter(|(held, _)| held == strip) {
            to += by;
        }
        for (from, by) in &pushed {
            let over = std::iter::once(*from)
                .chain(parents.iter_ancestors(*from))
                .any(|under| under == row);
            if over {
                to += by;
            }
        }
        let first = strips.at(*strip).is_none();
        let wanted = children.iter().find(|child| {
            if first {
                lit.contains(*child)
            } else {
                news && Some(*child) == ringed
            }
        });
        if let Some((tile, tile_at)) = wanted.and_then(|tile| tiles.get(tile).ok()) {
            let beside = 28. / scale;
            to += towards(rect(node, place), rect(tile, tile_at), beside) * scale;
        }
        let to = to.clamp(0., most);
        if (at.x - to).abs() > 0.1 {
            at.x = to;
        }
        if strips.at(*strip) != Some(to) {
            strips.keep(*strip, to);
        }
    }
    strips.ringed = ringed;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_moves_only_as_far_as_its_tile_needs() {
        let view = Rect::new(100., 0., 500., 80.);
        let tile = |x: f32| Rect::new(x, 0., x + 120., 80.);
        assert!((towards(view, tile(200.), 20.)).abs() < 0.01);
        assert!((towards(view, tile(450.), 20.) - 90.).abs() < 0.01);
        assert!((towards(view, tile(60.), 20.) + 60.).abs() < 0.01);
    }

    /// The page is rebuilt while a finger moves the row: the new row goes on
    /// under it from where the old one stood, and rests when it comes up.
    #[test]
    fn a_row_follows_the_finger_over_a_rebuild() {
        use bevy::camera::{ManualTextureViewHandle, NormalizedRenderTarget};
        use bevy::picking::pointer::Location;

        const ROW: Strip = Strip("kinds");
        const FINGER: PointerId = PointerId::Touch(7);
        let draw = |app: &mut App| {
            let tile = || Node {
                width: px_fixed(150.),
                height: px_fixed(80.),
                flex_shrink: 0.,
                ..default()
            };
            let row = Node {
                width: px_fixed(400.),
                overflow: Overflow::scroll_x(),
                ..default()
            };
            let world = app.world_mut();
            let row = world.spawn((ROW, row, ScrollPosition::default())).id();
            for _ in 0..8 {
                world.spawn((tile(), ChildOf(row)));
            }
            row
        };
        let (mut app, _) = crate::face::testing::layout_app();
        app.init_resource::<Strips>()
            .add_message::<PointerInput>()
            .add_systems(Update, slide);
        let row = draw(&mut app);
        app.update();
        app.update();
        let tell = |app: &mut App, x: f32, action: PointerAction| {
            let location = Location {
                target: NormalizedRenderTarget::TextureView(ManualTextureViewHandle(1)),
                position: Vec2::new(x, 40.),
            };
            app.world_mut()
                .write_message(PointerInput::new(FINGER, location, action));
            app.update();
        };
        let stands = |app: &App, row| app.world().get::<ScrollPosition>(row).unwrap().x;
        let moves = PointerAction::Move { delta: Vec2::ZERO };
        app.world_mut().resource_mut::<Strips>().hands.push(Hand {
            pointer: FINGER,
            row: ROW,
            x: 300.,
        });
        tell(&mut app, 200., moves);
        assert!((stands(&app, row) - 100.).abs() < 0.1);

        app.world_mut().despawn(row);
        let row = draw(&mut app);
        app.update();
        app.update();
        tell(&mut app, 150., moves);
        assert!((stands(&app, row) - 150.).abs() < 0.1);
        tell(
            &mut app,
            150.,
            PointerAction::Release(PointerButton::Primary),
        );
        tell(&mut app, 50., moves);
        assert!((stands(&app, row) - 150.).abs() < 0.1, "nobody holds it");
    }
}
