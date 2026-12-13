//! Reuse Bevy's bounded diagnostics. There is no separate sampler or
//! reporter. Read the cache and reduce the history once, when the form opens.
use baylee_client_core::bugreport::runtime::{CardTextures, FrameStats, Runtime};
use bevy::diagnostic::{DiagnosticsStore, FrameCount, FrameTimeDiagnosticsPlugin};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

pub(super) fn install(app: &mut App) {
    // Embedded/headless apps may omit time, frame count or diagnostics.
    if app.world().contains_resource::<Time<Real>>()
        && app.world().contains_resource::<FrameCount>()
        && app.world().contains_resource::<DiagnosticsStore>()
        && !app.is_plugin_added::<FrameTimeDiagnosticsPlugin>()
    {
        app.add_plugins(FrameTimeDiagnosticsPlugin::new(FrameStats::WINDOW));
    }
}

#[derive(SystemParam)]
pub(super) struct Readings<'w> {
    diagnostics: Option<Res<'w, DiagnosticsStore>>,
    cache: Option<Res<'w, crate::textures::CardTextures>>,
    safe: Option<Res<'w, crate::hud::scale::SafeEdges>>,
}

impl Readings<'_> {
    pub(super) fn snapshot(&self, window: Option<&Window>) -> Option<Runtime> {
        const MIB: usize = 1024 * 1024;
        let frames = self
            .diagnostics
            .as_ref()
            .and_then(|store| store.get(&FrameTimeDiagnosticsPlugin::FRAME_TIME))
            .and_then(|history| FrameStats::from_millis(history.values().copied()));
        let card_textures = self.cache.as_ref().map(|cache| CardTextures {
            resident: cache.resident(),
            used_mib: cache.used_bytes().div_ceil(MIB),
            budget_mib: cache.budget_bytes().div_ceil(MIB),
        });
        let safe_margins_xy = self.safe.as_deref().zip(window).map(|(edges, window)| {
            let margin = edges.margin(window, 1.0);
            [margin.x > 0.0, margin.y > 0.0]
        });
        let snapshot = Runtime {
            frames,
            card_textures,
            safe_margins_xy,
        };
        (snapshot != Runtime::default()).then_some(snapshot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::diagnostic::DiagnosticsPlugin;

    #[test]
    fn embedded_apps_keep_their_own_diagnostics_policy() {
        let mut empty = App::new();
        install(&mut empty);
        assert!(!empty.is_plugin_added::<FrameTimeDiagnosticsPlugin>());
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, DiagnosticsPlugin));
        install(&mut app);
        install(&mut app);
        assert!(app.is_plugin_added::<FrameTimeDiagnosticsPlugin>());
        let frames = app
            .world()
            .resource::<DiagnosticsStore>()
            .get(&FrameTimeDiagnosticsPlugin::FRAME_TIME)
            .unwrap();
        assert_eq!(frames.get_max_history_length(), FrameStats::WINDOW);
    }
}
