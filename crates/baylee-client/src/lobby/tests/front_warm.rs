//! The whole front door in the shell's colours: Baylee's own sign-in, its
//! refusals and its progress, the choice of a gateway, what is asked at one,
//! and the sheets over them (owner, 24.12.2026). Every state is drawn, and none
//! may show the blue hour or a word on a card that is too faint for its ground.

use super::super::front::CommunityKind;
use super::super::front::donate::Heartbeat;
use super::super::front::door::CommunityRow;
use super::super::front::progress::{AuthDemo, AuthProgressMemory};
use super::front_terms::drawn;
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::colourcheck::faults;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

/// Draws a state to its end and reads its colours.
fn check(app: &mut App, what: &str, wrong: &mut Vec<String>) {
    for _ in 0..12 {
        app.update();
    }
    let found = faults(app, |world, node| {
        // Other services keep their own colours, and the heart is one that
        // beats, beside its word.
        world.get::<CommunityRow>(node).is_some()
            || world.get::<Heartbeat>(node).is_some()
            || world
                .get::<crate::shellkit::controls::Disabled>(node)
                .is_some()
    });
    wrong.extend(found.into_iter().map(|one| format!("{what}: {one}")));
}

fn door() -> App {
    let mut app = headless();
    paced(&mut app);
    app
}

/// Gives every frame 50 ms, so that what fades in has arrived when its colours
/// are read, however fast the machine draws twelve frames.
fn paced(app: &mut App) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        50,
    )));
}

/// Baylee's own sign-in, with nothing typed.
fn central(app: &mut App) {
    super::super::central::enable(&mut app.world_mut().resource_mut::<LobbyState>());
    settle(app);
    assert!(app.world().resource::<LobbyState>().central_pending());
}

fn refused(app: &mut App, why: Phrase) {
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .apply(LobbyEvent::Failed(why.text(Lang::En).into()));
}

#[test]
fn every_state_of_the_front_door_is_warm_and_can_be_read() {
    let mut wrong = Vec::new();
    let mut app = door();
    check(&mut app, "a gateway's sign-in", &mut wrong);
    press(&mut app, Press::Front(FrontPress::ToggleRegistering));
    settle(&mut app);
    check(&mut app, "a gateway's new account", &mut wrong);
    to_gateway_face(&mut app);
    check(&mut app, "the choice of a gateway", &mut wrong);

    let mut app = door();
    central(&mut app);
    check(&mut app, "the sign-in", &mut wrong);
    for why in [Phrase::CentralSignInFailed, Phrase::RefusalUpdateRequired] {
        refused(&mut app, why);
        check(&mut app, &format!("the sign-in, {why:?}"), &mut wrong);
        assert!(drawn(&mut app).contains(why.text(Lang::En)));
    }
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let gateway = state.gateway.clone();
        state.probes.insert(gateway, Probe::Silent);
    }
    check(&mut app, "the sign-in, no answer", &mut wrong);
    for step in [
        AuthDemo::Connecting,
        AuthDemo::Authenticating,
        AuthDemo::Queued {
            position: Some(3),
            estimated_seconds: Some(12),
        },
        AuthDemo::OpeningSession,
    ] {
        app.world_mut().resource_mut::<AuthProgressMemory>().demo = Some(step);
        check(&mut app, &format!("{step:?}"), &mut wrong);
    }

    // The cover that lies over the card while Central or a gateway is asked.
    let mut app = door();
    central(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.central.as_mut().expect("Central on").admitting = true;
    }
    check(&mut app, "the wait", &mut wrong);
    let words = Phrase::GatewayConnecting.text(Lang::En);
    let mut labels = app.world_mut().query::<(&Text, &TextColor)>();
    let covers = labels.iter(app.world()).filter(|(text, _)| text.0 == words);
    assert!(covers.count() > 0, "no cover was drawn");

    for open in [
        FrontPress::About(true),
        FrontPress::FrontMenu,
        FrontPress::OpenCommunityDialog(CommunityKind::Website),
        FrontPress::OpenCommunityDialog(CommunityKind::WhatsApp),
        FrontPress::Donate,
    ] {
        let mut app = door();
        sized(&mut app, 1920.0);
        central(&mut app);
        press(&mut app, Press::Front(open));
        let mut found = Vec::new();
        check(&mut app, &format!("{open:?}"), &mut found);
        // A service's own mark and the colours that tell the costs apart.
        let marked = matches!(
            open,
            FrontPress::Donate | FrontPress::OpenCommunityDialog(CommunityKind::WhatsApp)
        );
        found.retain(|one| !marked || !one.contains(" is cool, "));
        wrong.append(&mut found);
    }
    let (mut app, _jobs) = super::front_terms::central_terms_waiting();
    paced(&mut app);
    check(&mut app, "the terms", &mut wrong);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
