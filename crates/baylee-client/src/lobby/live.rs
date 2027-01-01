//! What the chat's test between real clients (`crate::social::live`) needs of
//! the lobby: its own sign-in, admission and table list, without a window.
//! Everything here goes the way a player's press goes; only the endpoint is
//! the run's own Central instead of a refused one ([`super::central::endpoint`]).
use super::{LobbyState, Mailbox, central, http, systems};
use bevy::prelude::*;

/// The lobby's answers and state, driven as in the client.
pub(crate) fn install(app: &mut App) {
    app.init_resource::<Mailbox>()
        .init_resource::<crate::prefs::Prefs>()
        .insert_resource(LobbyState::from_settings(
            crate::settings::ClientSettings::default(),
        ))
        .add_message::<crate::DuelCommand>()
        .add_systems(Update, (systems::poll, central::sync_gateways).chain());
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    // A list always names the live gateway: marked as asked, it never is.
    state.probes.insert(
        baylee_client_core::lobby::gateway_list::pinned().to_string(),
        super::Probe::Asking,
    );
}

/// Signs in at Baylee Central, and on to `gateway` where one is named.
pub(crate) fn sign_in(
    world: &mut World,
    endpoint: baylee_account::Endpoint,
    gateway: Option<String>,
    username: String,
    password: String,
) {
    let mailbox = world.resource::<Mailbox>().clone();
    let mut state = world.resource_mut::<LobbyState>();
    central::enable(&mut state);
    if let Some(gateway) = gateway {
        central::bind_gateway(&mut state, gateway);
    }
    central::meet(&mut state, endpoint);
    central::login(&mut state, &mailbox, username, password);
}

/// Enters `gateway` with the account signed in, as a press on its row does.
pub(crate) fn enter(world: &mut World, gateway: &str) -> bool {
    let mailbox = world.resource::<Mailbox>().clone();
    let mut state = world.resource_mut::<LobbyState>();
    let Some(index) = state.gateways.iter().position(|known| known == gateway) else {
        return false;
    };
    if !state.select_gateway(index) {
        return false;
    }
    central::admit(&mut state, &mailbox);
    true
}

/// The gateway's session, once it admitted the account.
pub(crate) fn token(world: &World) -> Option<String> {
    let state = world.resource::<LobbyState>();
    state.lobby.token().map(ToOwned::to_owned)
}

/// Chooses the account's display name, as its page does, and shows the lobby
/// the new handle as the page does once it read it.
pub(crate) fn choose_name(world: &mut World, name: String) -> bool {
    let mut state = world.resource_mut::<LobbyState>();
    let Some(account) = state.central_handle() else {
        return false;
    };
    let (send, receive) = std::sync::mpsc::sync_channel(1);
    let asked = account.submit(async move |account| {
        let handle = match account.set_display_name(name).await {
            Ok(()) => account.profile_handle().await,
            Err(_) => None,
        };
        let _ = send.send(handle);
    });
    let Some(handle) = asked.then(|| receive.recv().ok().flatten()).flatten() else {
        return false;
    };
    if let Some(central) = state.central.as_mut() {
        central.profile_handle = Some(handle);
    }
    true
}

/// Asks the gateway for its tables, which is how the lobby learns its own.
pub(crate) fn list_tables(world: &mut World) {
    let mailbox = world.resource::<Mailbox>().clone();
    let mut state = world.resource_mut::<LobbyState>();
    let asked = baylee_client_core::lobby::LobbyRequest::ListGames(
        baylee_client_core::lobby::GameQuery::default(),
    );
    http::dispatch(&mut state, &mailbox, Some(asked));
}
