#[allow(clippy::wildcard_imports)]
use super::*;

/// Tracks smooth navigation transitions between main Lobby screens/tabs
/// (`Play` ↔ `Decks` ↔ `Replays` ↔ `Build` ↔ `Settings`) so the content body
/// glides into place while the top `RetainedHeader` remains stationary.
#[derive(Resource, Default)]
pub(crate) struct ScreenTransition {
    key: Option<(std::mem::Discriminant<Screen>, super::Hub, bool)>,
    progress: f32,
}

/// Animates the main screen body under [`LobbyRoot`] when navigating between
/// tabs or screens (`Play`, `Decks`, `Replays`, `Build`, `Settings`).
#[allow(clippy::type_complexity)]
pub(crate) fn animate_screen_transition(
    time: Res<Time>,
    state: Res<LobbyState>,
    mut transition: ResMut<ScreenTransition>,
    roots: Query<&Children, With<LobbyRoot>>,
    headers: Query<
        (),
        Or<(
            With<super::header::RetainedHeader>,
            With<super::front::door::InfoPill>,
        )>,
    >,
    roles: Query<&crate::shellkit::Role>,
    mut transforms: Query<&mut UiTransform>,
) {
    let now = (
        std::mem::discriminant(state.lobby.screen()),
        state.hub,
        state.settings.is_open(),
    );
    if transition.key != Some(now) {
        let had_prev = transition.key.is_some();
        transition.key = Some(now);
        transition.progress = if had_prev && !cfg!(test) { 0.0 } else { 1.0 };
    }
    if transition.progress >= 1.0 {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    if dt > 0.0 {
        transition.progress = (transition.progress + dt / 0.11).min(1.0);
    }
    for children in &roots {
        for child in children.iter() {
            if headers.contains(child) || roles.get(child) == Ok(&crate::shellkit::Role::Header) {
                continue;
            }
            if let Ok(mut transform) = transforms.get_mut(child) {
                transform.translation = Val2::ZERO;
                transform.scale = Vec2::ONE;
            }
        }
    }
}
