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
//! say its name. One may still look like the end of a pipeline, because it is
//! a program of its own elsewhere (the finish of the rank paintings), so what
//! a shader imports is let go as soon as that shader arrives.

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
    /// Kept although others import them, to be handed over at once.
    imported: Vec<Id>,
}

impl Stock {
    fn hold(&mut self) -> impl Iterator<Item = Id> {
        self.held.extend(&self.arrived);
        self.arrived.drain(..)
    }

    /// Lets go of what another shader imports.
    fn release(&mut self, imported: impl Fn(Id) -> bool) {
        self.arrived.retain(|id| !imported(*id));
        self.imported
            .extend(self.held.extract_if(|id| imported(*id)));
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

/// Whether a shader of ours can be the end of a pipeline.
fn ours(shader: &Shader) -> bool {
    shader.path.starts_with("embedded://baylee_")
        && matches!(&shader.source, Source::Wesl(source) if source.contains("@fragment"))
}

fn arrive(
    shelf: Res<Shelf>,
    shaders: Res<Assets<Shader>>,
    mut events: MessageReader<AssetEvent<Shader>>,
) {
    let mut came = false;
    for event in events.read() {
        if let AssetEvent::Added { id } = event
            && let Some(shader) = shaders.get(*id)
        {
            came = true;
            if ours(shader) {
                shelf.stock().arrived.push(*id);
            }
        }
    }
    if came {
        let imports: HashSet<_> = shaders.iter().flat_map(|(_, s)| &s.imports).collect();
        shelf.stock().release(|id| {
            shaders
                .get(id)
                .is_some_and(|shader| imports.contains(&shader.import_path))
        });
    }
}

/// The renderer takes a shader up when it is told that it changed.
fn hand_over(shelf: Res<Shelf>, mut events: MessageWriter<AssetEvent<Shader>>) {
    let mut stock = shelf.stock();
    let Stock { due, imported, .. } = &mut *stock;
    events.write_batch(
        due.take()
            .into_iter()
            .chain(imported.drain(..))
            .map(|id| AssetEvent::Modified { id }),
    );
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

    /// The finish of the rank paintings is a program of its own in the gallery
    /// and an import here. Held back, no pipeline would ever name it.
    #[test]
    fn what_another_shader_imports_is_not_kept() {
        let shelf = Shelf::default();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Shader>();
        main_world(&mut app, shelf.clone());
        let add = |app: &mut App, source: &'static str, path: &'static str| {
            app.world_mut()
                .resource_mut::<Assets<Shader>>()
                .add(Shader::from_wesl(source, path))
        };
        let finish = "@fragment fn fs() {} fn shine() -> f32 { return 1.0; }";
        let surface = "import baylee_client_table::rank_art::finish::shine;
            @fragment fn fragment() { let x = shine(); }";

        // Both in one frame: it is never taken from the renderer.
        let together = [
            add(
                &mut app,
                finish,
                "embedded://baylee_client_table/rank_art/finish.wesl",
            ),
            add(
                &mut app,
                surface,
                "embedded://baylee_client_table/rank_art/surface.wesl",
            ),
        ];
        app.update();
        let held: Vec<_> = shelf.stock().hold().collect();
        assert_eq!(held, [together[1].id()], "only the end of the pipeline");
        assert!(told(&mut app).is_empty());

        // The import first: it comes back with the shader that asks for it.
        let other = "import baylee_client_table::ranks::polish::shine;
            @fragment fn fragment() { let x = shine(); }";
        let first = add(
            &mut app,
            finish,
            "embedded://baylee_client_table/ranks/polish.wesl",
        );
        app.update();
        let held: Vec<_> = shelf.stock().hold().collect();
        assert_eq!(held, [first.id()], "nobody has asked for it yet");
        let _asks = add(
            &mut app,
            other,
            "embedded://baylee_client_table/ranks/crown.wesl",
        );
        app.update();
        assert_eq!(told(&mut app), [first.id()]);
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
