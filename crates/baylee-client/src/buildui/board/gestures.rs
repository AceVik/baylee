use super::{Action, Kit, LobbyState, Surface, Zone, px_fixed, stop, tokens};
use baylee_client_kit::scroll::DragHandle;
use bevy::{
    input::touch::Touches,
    picking::events::{PointerClick, PointerDrag, PointerDragEnd, PointerScroll},
    prelude::*,
    ui::UiGlobalTransform,
};

#[derive(Component)]
pub(crate) struct Slider(Entity);

pub(super) fn slider(commands: &mut Commands, kit: Kit) -> Entity {
    let dot = commands
        .spawn((
            Node {
                width: px_fixed(12.),
                height: px_fixed(12.),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(tokens::GOLD),
            Pickable::IGNORE,
        ))
        .id();
    let track = commands
        .spawn((
            Node {
                width: Val::Percent(100.),
                height: px_fixed(3.),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .add_child(dot)
        .id();
    commands
        .spawn((
            Node {
                width: kit.m.px(100.),
                height: px_fixed(kit.m.hit),
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(px_fixed(6.)),
                ..default()
            },
            Slider(dot),
            DragHandle,
            stop("board-size"),
            bevy::picking::hover::PickingInteraction::default(),
        ))
        .add_child(track)
        .id()
}

#[derive(Default)]
pub(crate) struct Pinch {
    distance: Option<f32>,
    outline: Option<Entity>,
}

fn zoom(state: &mut LobbyState, by: f32) {
    let board = &mut state.build.board;
    let size = board.size.unwrap_or(board.main_layout.width);
    board.size = Some((size + by).clamp(80., 240.));
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn gestures(
    mut commands: Commands,
    mut state: ResMut<LobbyState>,
    sliders: Query<(Entity, &Slider, &ComputedNode, &UiGlobalTransform)>,
    mut surfaces: Query<(
        &Surface,
        &ComputedNode,
        &UiGlobalTransform,
        &mut ScrollPosition,
    )>,
    parents: Query<&ChildOf>,
    mut nodes: Query<&mut Node>,
    (mut clicks, mut drags, mut ends, mut wheel): (
        MessageReader<PointerClick>,
        MessageReader<PointerDrag>,
        MessageReader<PointerDragEnd>,
        MessageReader<PointerScroll>,
    ),
    codes: Option<Res<ButtonInput<KeyCode>>>,
    touches: Option<Res<Touches>>,
    mut pinch: Local<Pinch>,
    focus: Option<Res<bevy::input_focus::InputFocus>>,
    ui: Option<Res<UiScale>>,
) {
    if surfaces.is_empty()
        || state.build.covered()
        || state.lobby.builder().picker().is_some()
        || state.lobby.builder().transfer().is_some()
    {
        clicks.clear();
        drags.clear();
        ends.clear();
        wheel.clear();
        pinch.distance = None;
        return;
    }
    let scale = ui.as_ref().map_or(1., |v| v.0);
    pinch.zoom(&mut state, touches.as_deref());
    scroll(
        &mut state,
        &mut wheel,
        &parents,
        &mut surfaces,
        codes.as_deref(),
        scale,
    );
    update_slider(
        &mut state,
        &sliders,
        &mut nodes,
        &mut clicks,
        focus.as_ref().and_then(|f| f.get()),
        codes.as_deref(),
        scale,
    );
    for drag in drags.read() {
        if let Ok((_, _, node, at)) = sliders.get(drag.entity) {
            let w = (node.size().x * node.inverse_scale_factor() - 12.).max(1.);
            let dx =
                drag.pointer.position.x / scale - at.translation.x * node.inverse_scale_factor();
            state.build.board.size = Some((160. + 160. * dx / w).clamp(80., 240.));
        } else if let Ok((surface, node, at, scroll)) = surfaces.get(drag.entity)
            && !drag.pointer.id.is_touch()
            && drag.button == PointerButton::Primary
        {
            let origin = (at.translation - node.size() * 0.5) * node.inverse_scale_factor();
            let b = drag.pointer.position / scale - origin + scroll.0;
            let a = b - drag.distance / scale;
            let board = &mut state.build.board;
            let layout = if surface.0 == Zone::Main {
                &board.main_layout
            } else {
                &board.side_layout
            };
            board.selection.enclose(layout, a.to_array(), b.to_array());
            let id = *pinch.outline.get_or_insert_with(|| {
                commands
                    .spawn((
                        ChildOf(drag.entity),
                        Pickable::IGNORE,
                        BackgroundColor(tokens::ACCENT.with_alpha(0.18)),
                        BorderColor::all(tokens::ACCENT),
                        ZIndex(600),
                    ))
                    .id()
            });
            let r = Rect::from_corners(a, b);
            commands.entity(id).insert(Node {
                position_type: PositionType::Absolute,
                left: px_fixed(r.min.x),
                top: px_fixed(r.min.y),
                width: px_fixed(r.width()),
                height: px_fixed(r.height()),
                border: UiRect::all(px_fixed(1.)),
                ..default()
            });
        }
    }
    if ends.read().next().is_some()
        && let Some(id) = pinch.outline.take()
    {
        commands.entity(id).try_despawn();
    }
}

impl Pinch {
    fn zoom(&mut self, state: &mut ResMut<LobbyState>, touches: Option<&Touches>) {
        let span = touches.and_then(|t| {
            let mut fingers = t.iter();
            let a = fingers.next()?.position();
            let b = fingers.next()?.position();
            Some(a.distance(b))
        });
        if let (Some(a), Some(b)) = (span, self.distance)
            && (a - b).abs() > 0.1
        {
            zoom(state, (a - b) * 0.45);
        }
        self.distance = span;
    }
}

fn update_slider(
    state: &mut ResMut<LobbyState>,
    sliders: &Query<(Entity, &Slider, &ComputedNode, &UiGlobalTransform)>,
    nodes: &mut Query<&mut Node>,
    clicks: &mut MessageReader<PointerClick>,
    focus: Option<Entity>,
    codes: Option<&ButtonInput<KeyCode>>,
    scale: f32,
) {
    for (entity, Slider(dot), node, at) in sliders {
        let w = node.size().x * node.inverse_scale_factor();
        let centre = at.translation.x * node.inverse_scale_factor();
        let width = (w - 12.).max(1.);
        let chosen = |x: f32| (160. + (x / scale - centre) * 160. / width).clamp(80., 240.);
        for click in clicks.read().filter(|e| e.entity == entity) {
            if click.count >= 2 {
                super::act(state, Action::Fit);
            } else {
                state.build.board.size = Some(chosen(click.pointer.position.x));
            }
        }
        if focus == Some(entity)
            && let Some(input) = codes
        {
            if input.just_pressed(KeyCode::ArrowLeft) {
                zoom(state, -10.);
            }
            if input.just_pressed(KeyCode::ArrowRight) {
                zoom(state, 10.);
            }
        }
        let board = &state.build.board;
        let size = board.size.unwrap_or(board.main_layout.width);
        let x = px_fixed((width - 12.) * ((size - 80.) / 160.).clamp(0., 1.));
        if let Ok(mut n) = nodes.get_mut(*dot)
            && n.left != x
        {
            n.left = x;
        }
    }
}

fn scroll(
    state: &mut ResMut<LobbyState>,
    wheel: &mut MessageReader<PointerScroll>,
    parents: &Query<&ChildOf>,
    surfaces: &mut Query<(
        &Surface,
        &ComputedNode,
        &UiGlobalTransform,
        &mut ScrollPosition,
    )>,
    codes: Option<&ButtonInput<KeyCode>>,
    scale: f32,
) {
    use baylee_client_kit::scroll::{WHEEL_LINE, scrolled};
    use bevy::input::mouse::MouseScrollUnit;
    let command = codes.is_some_and(|k| {
        k.any_pressed([
            KeyCode::ControlLeft,
            KeyCode::ControlRight,
            KeyCode::SuperLeft,
            KeyCode::SuperRight,
        ])
    });
    for event in wheel.read() {
        let Some(id) = std::iter::once(event.entity)
            .chain(parents.iter_ancestors(event.entity))
            .find(|&e| surfaces.contains(e))
        else {
            continue;
        };
        if command {
            zoom(state, event.y.signum() * 8.);
        } else if let Ok((_, node, _, mut position)) = surfaces.get_mut(id) {
            let travel = match event.unit {
                MouseScrollUnit::Line => event.y * WHEEL_LINE,
                MouseScrollUnit::Pixel => event.y / scale,
            };
            position.y = scrolled(
                position.y,
                -travel,
                node.size().y,
                node.content_size().y,
                node.inverse_scale_factor(),
            );
        }
    }
}
