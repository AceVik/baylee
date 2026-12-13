//! The retained shell and the world cannot both own a camera or a key.

use super::super::destination::Destination;
#[allow(clippy::wildcard_imports)]
use super::*;

fn cameras(app: &mut App) -> usize {
    let mut query = app
        .world_mut()
        .query_filtered::<Entity, (With<Camera>, With<LobbyScreen>)>();
    query.iter(app.world()).count()
}

#[test]
fn a_world_session_revocation_uses_normal_gateway_logout_and_cannot_revoke_a_later_login() {
    let mut app = headless();
    stocked(&mut app);
    let mailbox = app.world().resource::<Mailbox>().clone();
    {
        let state = app.world().resource::<LobbyState>();
        state.world_session_ended(&mailbox, Phrase::RefusalSessionEnded);
        state.world_session_ended(&mailbox, Phrase::RefusalSessionEnded);
    }
    app.update();
    assert!(!app.world().resource::<LobbyState>().can_play_online());
    stocked(&mut app);
    app.update();
    assert!(app.world().resource::<LobbyState>().can_play_online());
}

#[test]
fn adventure_is_session_scoped_and_a_world_duel_never_rebuilds_the_lobby() {
    let mut app = headless();
    stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.gateway = "invalid-gateway".into();
        state.hub = Hub::Play;
    }
    settle(&mut app);
    let button = Press::Hub(HubPress::Adventure);
    assert!(!presses(&mut app).contains(&button));
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.adventure.available = state.world_session();
    }
    app.update();
    press(&mut app, button);
    assert!(app.world().resource::<LobbyState>().adventure.requested);
    app.world_mut()
        .resource_mut::<NextState<Destination>>()
        .set(Destination::Adventure);
    app.update();
    assert_eq!(cameras(&mut app), 0);
    assert!(roots(&mut app).is_empty());
    assert!(
        !app.world()
            .resource::<crate::shellkit::keys::ShellStack>()
            .live
    );
    phase(&mut app, DuelPhase::Playing);
    phase(&mut app, DuelPhase::Finished);
    let lang = app.world().resource::<LobbyState>().lobby.lang();
    assert!(labels(&mut app).contains(&Phrase::AdventureReturn.text(lang).to_owned()));
    phase(&mut app, DuelPhase::Closed);
    assert!(roots(&mut app).is_empty());
    assert_eq!(cameras(&mut app), 0);
    app.world_mut()
        .resource_mut::<NextState<Destination>>()
        .set(Destination::Lobby);
    app.update();
    assert_eq!(cameras(&mut app), 1);
    assert!(!roots(&mut app).is_empty());
    app.world_mut().resource_mut::<LobbyState>().gateway_epoch += 1;
    app.update();
    assert!(!presses(&mut app).contains(&button));
}
