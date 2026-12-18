//! Short presentation-only transitions. The logical destination survives
//! rebuilding a sheet. Closing discards all live controls immediately.
mod glass;
#[cfg(test)]
mod tests;

use super::Surface;
use crate::input::{Draft, Panel};
use baylee_client_kit::motion::{self, ReduceMotion};
use baylee_client_world::EnemyHover;
use baylee_world_client_core::{FaceGroup, Phase, WorldClient};
use baylee_world_protocol::{Notice, People, Zone};
use bevy::prelude::*;
use std::mem::{Discriminant, discriminant};
use uuid::Uuid;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Piece {
    Window,
    Side(bool),
    Notice,
    Enemy,
    Connection,
}

#[derive(Component, Default)]
pub(crate) struct Reveal(f32);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Menu(crate::menu::Page),
    Dialogue(u16, u64, Option<(u64, u16)>),
    Sheet(Discriminant<Panel>),
}

impl Page {
    fn current(client: &WorldClient, draft: &Draft) -> Self {
        if let Some(menu) = draft.menu {
            Self::Menu(menu)
        } else if let Some(id) = client.dialogue {
            Self::Dialogue(id, client.conversation, draft.quest_detail)
        } else {
            // Clicking a different talent or bag slot never reopens a pane.
            Self::Sheet(discriminant(&draft.panel))
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scene {
    Creator(People, Option<Uuid>),
    Region(Zone),
    Status(Phase),
}

impl Scene {
    fn of(client: &WorldClient) -> Self {
        match (client.phase, client.view.as_deref()) {
            (Phase::Editor, _) => Self::Creator(client.appearance.people, client.selected),
            (Phase::Exploring, Some(v)) => Self::Region(v.me.zone),
            _ => Self::Status(client.phase),
        }
    }
}

struct Track<T> {
    key: Option<T>,
    t: f32,
}
impl<T> Default for Track<T> {
    fn default() -> Self {
        Self { key: None, t: 1. }
    }
}

impl<T: Copy + PartialEq> Track<T> {
    fn sample(&mut self, key: Option<T>, span: f32, delta: f32, still: bool) -> f32 {
        if self.key != key {
            self.key = key;
            self.t = 0.;
        }
        self.t = motion::step(self.t, span, delta, still || key.is_none());
        self.t
    }
}

#[derive(Default)]
pub(crate) struct Sequence {
    scene: Track<Scene>,
    window: Track<Page>,
    last_frame: Option<glass::Frame>,
    left: Track<bool>,
    right: Track<(bool, Option<FaceGroup>)>,
    notice: Track<Notice>,
    enemy: Track<u16>,
}

fn set_pose(tf: &mut Mut<UiTransform>, scale: f32, offset: Option<Val2>) {
    let size = Vec2::splat(scale);
    if tf.scale != size {
        tf.scale = size;
    }
    if let Some(pos) = offset
        && tf.translation != pos
    {
        tf.translation = pos;
    }
}

/// A separate system for tooltips mounted by the drag and bag handlers.
/// A drag image follows the cursor immediately and carries no Reveal.
pub(crate) fn previews(
    mut commands: Commands,
    mut cards: Query<(Entity, &mut Reveal, &mut UiTransform)>,
    time: Res<Time>,
    reduce: Option<Res<ReduceMotion>>,
    client: Option<Res<WorldClient>>,
) {
    if cards.is_empty() {
        return;
    }
    let still = ReduceMotion::on(reduce.as_deref()) || client.is_none_or(|c| c.reduce_motion);
    for (entity, mut progress, mut tf) in &mut cards {
        progress.0 = motion::step(progress.0, 0.11, time.delta_secs(), still);
        let weight = (1. - progress.0).powi(3);
        set_pose(
            &mut tf,
            1. - 0.021 * weight,
            Some(Val2::px(0., 4. * weight)),
        );
        if progress.0 >= 1. {
            commands.entity(entity).try_remove::<Reveal>();
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn animate(
    mut commands: Commands,
    mut state: Local<Sequence>,
    client: Option<Res<WorldClient>>,
    draft: Res<Draft>,
    hover: Option<Res<EnemyHover>>,
    reduce: Option<Res<ReduceMotion>>,
    time: Res<Time>,
    surface: Query<Entity, With<Surface>>,
    mut pieces: Query<(&Piece, &ComputedNode, &UiGlobalTransform, &mut UiTransform)>,
    mut light: glass::Effects,
) {
    let (Some(client), Ok(root)) = (client, surface.single()) else {
        if state.scene.key.is_some() {
            *state = Sequence::default();
        }
        return;
    };
    let still = client.reduce_motion || ReduceMotion::on(reduce.as_deref());
    let dt = time.delta_secs();
    let scene = Scene::of(&client);
    let changed = state.scene.key != Some(scene);
    let t = state.scene.sample(Some(scene), 0.28, dt, still);
    let veil = match scene {
        Scene::Creator(..) => 0.18,
        Scene::Region(_) => 0.44,
        Scene::Status(_) => 0.,
    };
    light.veil(&mut commands, root, (1. - t).powi(2) * veil);
    let window = pieces.iter().any(|(kind, ..)| *kind == Piece::Window);
    let page = window.then(|| Page::current(&client, &draft));
    let open = state.window.sample(page, motion::ZOOM_IN, dt, still);
    let editing = (client.phase == Phase::Editor && draft.menu.is_none())
        .then_some(client.selected.is_some());
    let left = state.left.sample(editing, 0.21, dt, still);
    let right = state.right.sample(
        editing.map(|roster| (roster, client.face_editor.map(|face| face.group))),
        0.21,
        dt,
        still,
    );
    let message = state.notice.sample(draft.message, 0.19, dt, still);
    let target = hover.as_deref().and_then(|h| h.0);
    let enemy = state.enemy.sample(target, 0.13, dt, still);
    let closing = state
        .last_frame
        .take()
        .filter(|_| !window && !changed && !still);
    light.close(&mut commands, root, closing, dt, still || window || changed);
    for (piece, node, pose, mut tf) in &mut pieces {
        match *piece {
            Piece::Window => {
                // Floating owns translation, including its live drag anchor.
                let scale = 1. + 0.19 * (motion::opening(open) - 1.);
                set_pose(&mut tf, scale, None);
                state.last_frame = glass::Frame::read(node, pose);
            }
            Piece::Side(is_left) => {
                let d = if is_left { left } else { right };
                let shift = if is_left { -12. } else { 12. };
                set_pose(&mut tf, 1., Some(Val2::px(shift * (1. - d).powi(3), 0.)));
            }
            Piece::Notice => {
                let from = (1. - message).powi(3);
                set_pose(&mut tf, 1. - 0.03 * from, Some(Val2::px(0., -10. * from)));
            }
            Piece::Enemy => {
                let from = (1. - enemy).powi(3);
                set_pose(&mut tf, 1., Some(Val2::px(9. * from, 0.)));
            }
            Piece::Connection => set_pose(&mut tf, 1. - 0.02 * (1. - t).powi(3), None),
        }
    }
}
