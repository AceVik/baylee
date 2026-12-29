//! Error policy for the standalone application. A disappearing UI target
//! and an interrupted system have very different consequences.

use bevy::{
    ecs::{
        error::{self, BevyError, ErrorContext, Severity},
        world::error::EntityMutableFetchError,
    },
    prelude::*,
    render::error_handler::{ErrorType, RenderError, RenderErrorHandler, RenderErrorPolicy},
};

pub(super) fn install(app: &mut App) {
    // Keep Bevy's strict behaviour in development to expose ordering bugs.
    if !cfg!(debug_assertions) {
        app.set_error_handler(player_error);
    }
    app.insert_resource(RenderErrorHandler(render_error));
}

fn player_error(error: BevyError, context: ErrorContext) {
    // A queued insert can outlive a reconstructed menu. Only that specific
    // fetch failure is recoverable. Keep explicit severities, including
    // ignores, and Bevy's panic payload handling for everything else.
    let stale = matches!(context, ErrorContext::Command { .. })
        && error.severity() == Severity::Panic
        && matches!(
            error.downcast_ref::<EntityMutableFetchError>(),
            Some(EntityMutableFetchError::NotSpawned(_))
        );
    if stale {
        error::warn(error, context);
    } else {
        error::match_severity(error, context);
    }
}

#[derive(Resource)]
struct RendererStopped;

fn render_error(error: &RenderError, main: &mut World, _: &mut World) -> RenderErrorPolicy {
    // Bevy polls a stopped renderer every frame. Never retry a broken
    // pipeline in a loop or expose the driver's free-form error data.
    if !main.contains_resource::<RendererStopped>() {
        main.insert_resource(RendererStopped);
        let reason = render_reason(error.ty);
        error!("{reason}");
        #[cfg(not(test))]
        crate::report::record_render_failure(reason);
        // PLATFORM(browser): the page offers to be loaded again, and the player is
        // still signed in then.
        #[cfg(target_arch = "wasm32")]
        {
            crate::lobby::stays_signed_in(main);
            notify_page("baylee-render-failed");
        }
        main.write_message(AppExit::error());
    }
    RenderErrorPolicy::StopRendering
}

#[cfg(target_arch = "wasm32")]
pub(super) fn notify_page(kind: &'static str) {
    if let (Some(window), Ok(event)) = (web_sys::window(), web_sys::Event::new(kind)) {
        let _ = window.dispatch_event(&event);
    }
}

fn render_reason(kind: ErrorType) -> &'static str {
    match kind {
        ErrorType::DeviceLost => "Renderer stopped after losing the graphics device",
        ErrorType::OutOfMemory => "Renderer ran out of graphics memory",
        ErrorType::Validation => "Renderer stopped after a graphics validation failure",
        ErrorType::Internal => "Renderer stopped after an internal graphics error",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_deferred_menu_insert_can_outlive_its_target() {
        let mut world = World::new();
        world.insert_resource(error::FallbackErrorHandler(player_error));
        let target = world.spawn_empty().id();
        let mut commands = world.commands();
        commands.entity(target).despawn();
        commands.entity(target).insert(Visibility::Hidden);
        world.flush();
        assert!(world.get_entity(target).is_err());
    }

    #[test]
    fn a_command_panic_keeps_its_original_payload() {
        let error = BevyError::panic("unexpected failure", Box::new(73_u32));
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            player_error(
                error,
                ErrorContext::Command {
                    name: "test".into(),
                },
            );
        }));
        assert_eq!(result.unwrap_err().downcast_ref::<u32>(), Some(&73));
    }

    #[test]
    fn repeated_graphics_errors_stop_once_without_recording_the_driver_text() {
        for ty in [
            ErrorType::DeviceLost,
            ErrorType::Validation,
            ErrorType::Internal,
            ErrorType::OutOfMemory,
        ] {
            let mut app = App::new();
            install(&mut app);
            let error = RenderError {
                ty,
                description: "private details".into(),
                source: None,
            };
            let handler = app.world().resource::<RenderErrorHandler>().0;
            let mut render = World::new();
            for _ in 0..3 {
                assert!(matches!(
                    handler(&error, app.world_mut(), &mut render),
                    RenderErrorPolicy::StopRendering
                ));
            }
            assert!(!render_reason(ty).contains("private"));
            let exits = app.world().resource::<Messages<AppExit>>();
            assert_eq!(exits.len(), 1);
            assert!(app.should_exit().unwrap().is_error());
        }
    }
}
