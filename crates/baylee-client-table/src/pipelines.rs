//! Our own shaders reach the renderer one a frame, each when a pipeline first
//! waits for it.
//!
//! Bevy translates a shader when a pipeline first asks for it, and where the
//! renderer has no thread of its own (a browser, macOS) every pipeline that
//! became due does so within one frame. A table needs a dozen at once: that
//! was a good third of the longest frame of sitting down, 116 of 288 ms in a
//! browser. A pipeline whose shader has not arrived asks again in the next
//! frame, so this lets them arrive one after the other. What waits for a
//! finished scene (`arrival`) waits for them too.
//!
//! Shaders that others import are never held back: a missing import does not
//! say its name.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use bevy::asset::AssetEventSystems;
use bevy::prelude::*;
use bevy::render::render_resource::{CachedPipelineState, PipelineCache};
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::shader::{ShaderCacheError, Source};

type Id = AssetId<Shader>;

/// The shaders on their way, in the main world and the render world alike.
#[derive(Default)]
struct Stock {
    /// Loaded, and to be taken from the renderer again.
    arrived: Vec<Id>,
    /// Kept from the renderer.
    held: HashSet<Id>,
    /// The one a pipeline waits for, to be handed over next.
    due: Option<Id>,
}

impl Stock {
    fn hold(&mut self) -> impl Iterator<Item = Id> {
        self.held.extend(&self.arrived);
        self.arrived.drain(..)
    }

    /// One at a time: the next is chosen once this one is gone.
    fn choose(&mut self, mut missing: impl Iterator<Item = Id>) {
        if self.due.is_none() {
            self.due = missing.find(|id| self.held.remove(id));
        }
    }
}

#[derive(Resource, Clone, Default)]
struct Shelf(Arc<Mutex<Stock>>);

impl Shelf {
    fn stock(&self) -> MutexGuard<'_, Stock> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Whether a shader is the end of a pipeline of ours, which no other imports.
fn ours(shader: &Shader) -> bool {
    shader.path.starts_with("embedded://baylee_")
        && matches!(&shader.source, Source::Wesl(source) if source.contains("@fragment"))
}

fn arrive(
    shelf: Res<Shelf>,
    shaders: Res<Assets<Shader>>,
    mut events: MessageReader<AssetEvent<Shader>>,
) {
    for event in events.read() {
        if let AssetEvent::Added { id } = event
            && shaders.get(*id).is_some_and(ours)
        {
            shelf.stock().arrived.push(*id);
        }
    }
}

/// The renderer takes a shader up when it is told that it changed.
fn hand_over(shelf: Res<Shelf>, mut events: MessageWriter<AssetEvent<Shader>>) {
    if let Some(id) = shelf.stock().due.take() {
        events.write(AssetEvent::Modified { id });
    }
}

/// Render world, before any pipeline is made.
fn hold(shelf: Res<Shelf>, mut cache: ResMut<PipelineCache>) {
    for id in shelf.stock().hold() {
        cache.remove_shader(id);
    }
}

/// Render world, once the pipelines that became due have asked.
fn choose(shelf: Res<Shelf>, cache: Res<PipelineCache>) {
    if cache.waiting_pipelines().next().is_none() {
        return;
    }
    shelf
        .stock()
        .choose(cache.pipelines().filter_map(|pipeline| {
            let CachedPipelineState::Err(ShaderCacheError::ShaderNotLoaded(id)) = &pipeline.state
            else {
                return None;
            };
            Some(*id)
        }));
}

/// Installs the hand-over. Nothing happens without a renderer.
pub fn install(app: &mut App) {
    let shelf = Shelf::default();
    let Some(render) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    render.insert_resource(shelf.clone()).add_systems(
        Render,
        (
            hold.in_set(RenderSystems::PrepareAssets),
            choose.in_set(RenderSystems::Cleanup),
        ),
    );
    main_world(app, shelf);
}

fn main_world(app: &mut App, shelf: Shelf) {
    app.insert_resource(shelf).add_systems(
        PostUpdate,
        (arrive, hand_over).chain().after(AssetEventSystems),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::AssetPlugin;

    fn told(app: &mut App) -> Vec<Id> {
        let mut messages = app
            .world_mut()
            .resource_mut::<Messages<AssetEvent<Shader>>>();
        messages
            .drain()
            .filter_map(|event| match event {
                AssetEvent::Modified { id } => Some(id),
                _ => None,
            })
            .collect()
    }

    /// The table's pipelines all become due in one frame; their shaders come
    /// one a frame, and only those that were kept back.
    #[test]
    fn a_dozen_pipelines_get_their_shaders_one_a_frame() {
        let shelf = Shelf::default();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Shader>();
        main_world(&mut app, shelf.clone());
        let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
        let fragment = "@fragment fn fragment() {}";
        let table = [
            "embedded://baylee_client_table/shaders/card.wesl",
            "embedded://baylee_client_table/shaders/felt.wesl",
            "embedded://baylee_client_table/shaders/vista.wesl",
        ]
        .map(|path| shaders.add(Shader::from_wesl(fragment, path)));
        let kept: Vec<_> = table.iter().map(Handle::id).collect();
        let imported = shaders.add(Shader::from_wesl(
            "fn noise() -> f32 { return 0.0; }",
            "embedded://baylee_client_table/shaders/noise.wesl",
        ));
        let bevys = shaders.add(Shader::from_wesl(
            fragment,
            "embedded://bevy_pbr/render/pbr.wesl",
        ));
        app.update();
        let mut held: Vec<_> = shelf.stock().hold().collect();
        held.sort();
        let mut expected = kept.clone();
        expected.sort();
        assert_eq!(held, expected, "neither an import nor Bevy's own waits");
        told(&mut app);

        // Every frame all the pipelines still waiting ask again.
        let mut missing = kept.clone();
        for _ in 0..kept.len() {
            let asked = missing.iter().copied().chain([imported.id(), bevys.id()]);
            shelf.stock().choose(asked);
            app.update();
            let now = told(&mut app);
            assert_eq!(now.len(), 1, "one a frame");
            missing.retain(|id| *id != now[0]);
        }
        assert!(missing.is_empty(), "and each of them once");
        shelf.stock().choose(kept.iter().copied());
        app.update();
        assert!(told(&mut app).is_empty());
    }
}
