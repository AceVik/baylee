use super::install;
use crate::devctl::tests::{ask, harness};
use baylee_client_core::padfamily::PadFamily;
use bevy::input::InputPlugin;
use bevy::prelude::*;

use crate::pad::Pads;
use crate::shellkit::hands::Hands;

/// The harness, bevy's own input, the client's buttons and its controller.
fn app() -> (App, impl Fn(&mut App, &str) -> String) {
    let (mut app, tx) = harness();
    app.add_plugins((InputPlugin, bevy::time::TimePlugin))
        .add_plugins(crate::ui_button::UiButtonPlugin)
        .init_resource::<Hands>()
        .init_resource::<crate::shellkit::InputClass>()
        .add_systems(
            PreUpdate,
            crate::shellkit::hands::follow_the_input.after(bevy::input::InputSystems),
        );
    crate::pad::install(&mut app);
    install(&mut app);
    let say = move |app: &mut App, body: &str| {
        let answer = ask(&tx, "/pad", body);
        for _ in 0..8 {
            app.update();
            if let Ok(answer) = answer.try_recv() {
                return answer;
            }
        }
        panic!("{body} was never answered");
    };
    (app, say)
}

/// A controller is plugged in, used and pulled: only its use changes what is
/// in hand, by the pictures its maker's number stands for, and pulling it
/// gives back what was there.
#[test]
fn a_controller_is_plugged_in_used_and_pulled() {
    const OK: &str = r#"{"ok":true}"#;
    let (mut app, say) = app();
    let hands = |app: &App| *app.world().resource::<Hands>();
    let before = hands(&app);
    assert!(say(&mut app, r#"{"press":"south"}"#).contains("no controller"));
    assert_eq!(
        say(
            &mut app,
            r#"{"connect":{"name":"Wireless Controller","vendor":1356,"product":3302}}"#
        ),
        OK
    );
    assert_eq!(hands(&app), before, "plugged in is not in hand");
    app.update();
    assert_eq!(say(&mut app, r#"{"press":"south"}"#), OK);
    assert_eq!(hands(&app), Hands::Pad(PadFamily::Shapes));
    assert_eq!(
        app.world().resource::<Pads>().family(),
        Some(PadFamily::Shapes)
    );
    assert_eq!(say(&mut app, r#"{"disconnect":true}"#), OK);
    app.update();
    assert_eq!(hands(&app), before);
    assert_eq!(app.world().resource::<Pads>().family(), None);
}

/// What is not understood is refused by name.
#[test]
fn a_wrong_request_is_refused() {
    let (mut app, say) = app();
    for body in ["{}", r#"{"press":7}"#, r#"{"stick":"left"}"#, "nothing"] {
        assert!(say(&mut app, body).contains("expected"), "{body}");
    }
    say(
        &mut app,
        r#"{"connect":{"name":"","vendor":null,"product":null}}"#,
    );
    assert!(say(&mut app, r#"{"down":"trigger"}"#).contains("no such button"));
    assert!(say(&mut app, r#"{"stick":"right","x":0,"y":-1}"#).contains("ok"));
}
