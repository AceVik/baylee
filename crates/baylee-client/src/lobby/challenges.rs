//! Native global challenges: one account worker, bounded replies, ordinary network seats.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::challenges::{Action, State};

pub(super) mod draw;
mod keys;
pub(super) use draw::draw;
#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(all(test, not(target_arch = "wasm32")))]
pub(super) use native::answer_for_test;
#[cfg(not(target_arch = "wasm32"))]
pub(super) use native::{ask, returned, seated};
#[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
mod visual_fixture;

#[derive(Default)]
pub(crate) struct Ui {
    pub(super) model: State,
    /// The task opened here, retained until its table has closed.
    pub(super) playing: Option<([u8; 16], String)>,
    /// An ended table awaiting Central's durable result delivery.
    pub(super) pending_result: bool,
    #[cfg(not(target_arch = "wasm32"))]
    pending_task: Option<[u8; 16]>,
    #[cfg(not(target_arch = "wasm32"))]
    returning: Option<([u8; 16], [u8; 16])>,
    #[cfg(not(target_arch = "wasm32"))]
    session: Option<central::Handle>,
    #[cfg(not(target_arch = "wasm32"))]
    inbox: Arc<Mutex<Option<native::Finished>>>,
}

pub(super) fn install(app: &mut App) {
    crate::insignia::install(app);
    crate::challenge_art::install(app);
    app.add_systems(Update, draw::presentation::count_down);
    app.add_systems(Update, stand_the_switch.after(poll).before(ui));
    #[cfg(not(target_arch = "wasm32"))]
    app.add_systems(
        Update,
        native::tick
            .after(poll)
            .before(ui)
            .run_if(in_state(super::destination::LobbyShown)),
    );
    #[cfg(not(target_arch = "wasm32"))]
    app.add_systems(
        OnEnter(DuelPhase::Closed),
        returned.after(super::systems::came_back),
    );
    #[cfg(target_arch = "wasm32")]
    let _ = app;
}

/// The listing switch slides for a press only. Another task's page, and the
/// answer that first says how this one is listed, stand at their place: the
/// switch a rebuild draws would otherwise slide over from wherever the last
/// page's stood (`controls::ToggleShown` is kept by focus stop).
fn stand_the_switch(
    state: Res<LobbyState>,
    mut kept: Option<ResMut<crate::shellkit::controls::ToggleShown>>,
    mut page: Local<Option<([u8; 16], bool)>>,
) {
    let model = &state.challenges.model;
    let now = model.selected.map(|task| (task, model.personal.is_some()));
    if *page == now {
        return;
    }
    *page = now;
    let stop = keys::stop(Action::Visibility, model);
    if let Some(kept) = kept.as_mut()
        && kept.0.contains_key(&stop)
    {
        kept.0.remove(&stop);
    }
}

pub(super) fn current(state: &LobbyState) -> bool {
    matches!(state.lobby.screen(), Screen::Seated(seat)
        if state.challenges.playing.as_ref().is_some_and(|(_, game)| *game == seat.game_id))
}

pub(super) fn press(action: Action, cx: super::press::Cx<'_, '_, '_, '_, '_>) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        cx.state.echoes.opened = false;
        if matches!(
            action,
            Action::Select(_) | Action::Tower(baylee_client_core::tower::Action::Open)
        ) {
            cx.state.hub = Hub::Challenges;
            cx.state.ensure_central_lobby(cx.mailbox);
        }
        if matches!(
            action,
            Action::Play | Action::Tower(baylee_client_core::tower::Action::Play)
        ) && cx.state.lobby.awaiting().is_some()
        {
            cx.state
                .lobby
                .tell_refusal(Phrase::ChallengeLeaveTable, &[]);
            return;
        }
        ask(cx.state, action);
        if matches!(action, Action::Select(_) | Action::Back) {
            cx.scrolled.set(List::Table, 0.0);
        }
        // Another board or page starts at its top; the page it stands on
        // stays where the player reads it.
        if matches!(
            action,
            Action::Select(_) | Action::Board(_) | Action::Page(_)
        ) {
            cx.scrolled.set(List::Standings, 0.0);
        }
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (action, cx);
}
