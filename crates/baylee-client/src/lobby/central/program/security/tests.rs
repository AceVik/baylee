use super::*;
use crate::lobby::{
    front::keys,
    quick::{self, View},
};

#[test]
fn enrolment_takes_the_system_name_within_centrals_limit() {
    let method = Phrase::QuickTouch.text(baylee_client_core::i18n::Lang::En);
    assert_eq!(enrolment_label(method, Some("  Study  ")), "Study");
    let name = enrolment_label(method, Some(&"東".repeat(90)));
    assert!(baylee_account::device::label(&name).is_ok());
    assert_ne!(name, method);
}

#[test]
fn legacy_and_duplicate_device_labels_are_numbered_in_enrolment_order() {
    use baylee_account::device::DeviceInfo;
    use baylee_client_core::i18n::Lang;
    let mut view = View::default();
    for (id, label) in [(3, "Study"), (1, "Study"), (2, "Touch ID")] {
        view.devices.push(DeviceInfo {
            id: [id; 16],
            platform: DevicePlatform::Windows,
            label: label.to_owned(),
            added_at: 1,
            last_used_at: None,
        });
    }
    let names = view
        .devices
        .iter()
        .map(|row| view.device_label(row, Lang::En))
        .collect::<Vec<_>>();
    assert_eq!(names, ["Study 2", "Study 1", "Windows 1"]);
}

fn form() -> LobbyState {
    let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
    central::enable(&mut state);
    let view = &mut state.central.as_mut().unwrap().quick;
    view.method = Some(Phrase::QuickTouch);
    view.names = vec!["robin".into(), "kim".into()];
    state.lobby.set_field(Field::Username, "robin");
    state
}

#[test]
fn the_offer_can_be_dismissed_without_starting_any_work() {
    let mut state = form();
    state.central.as_mut().unwrap().quick.offer = true;
    quick::press(&mut state, Act::Later);
    let view = state.quick().unwrap();
    assert!(!view.offer && view.intent.is_none());
}

#[test]
fn one_press_starts_only_one_enrolment() {
    let mut state = form();
    quick::press(&mut state, Act::Enable);
    quick::press(&mut state, Act::Remove(None));
    assert_eq!(state.quick().unwrap().intent, Some(Act::Enable));
}

#[test]
fn the_form_does_not_ask_for_a_touch_on_arrival() {
    let state = form();
    assert!(state.quick().unwrap().intent.is_none());
    assert!(state.quick().unwrap().selected("robin"));
    assert!(!state.quick().unwrap().selected("unknown"));
}

#[test]
fn the_phone_names_both_ways_to_unlock() {
    for window in [Vec2::new(844.0, 390.0), Vec2::new(640.0, 360.0)] {
        let scale = baylee_client_kit::scale::shell_scale(
            window,
            window,
            crate::shellkit::Platform::Mobile,
            crate::shellkit::InputClass::Touch,
        );
        assert!(crate::lobby::front::faces::DEVICE_HIT * scale >= 48.0);
    }
    assert!(matches!(
        method("android"),
        Some((DevicePlatform::Android, Phrase::QuickFace))
    ));
    assert!(matches!(
        method("macos"),
        Some((DevicePlatform::Macos, Phrase::QuickTouch))
    ));
    assert!(matches!(
        method("windows"),
        Some((DevicePlatform::Windows, Phrase::QuickHello))
    ));
    assert!(method("linux").is_none());
}

#[test]
fn keyboard_and_controller_share_the_two_stops() {
    assert!(
        keys::SIGN_IN
            .stops
            .windows(2)
            .any(|s| s == ["submit", "quick"])
    );
    assert!(
        keys::SIGN_IN
            .stops
            .windows(2)
            .any(|s| s == ["username", "quick-name"])
    );
}

#[test]
fn changing_accounts_during_a_prompt_discards_its_answer_and_the_old_password() {
    let mut state = form();
    state.lobby.set_field(Field::Password, "example");
    let scope = state.quick().unwrap().scope.clone();
    quick::press(&mut state, Act::Next);
    assert_eq!(state.lobby.field(Field::Username), "kim");
    assert_eq!(state.lobby.field(Field::Password), "");
    assert!(!same_form(
        state.quick().unwrap(),
        &scope,
        Some("robin"),
        state.lobby.field(Field::Username)
    ));
}

#[test]
fn sign_out_during_a_prompt_never_reuses_the_answer_for_the_same_name() {
    let mut state = form();
    let scope = state.quick().unwrap().scope.clone();
    central::logout(&mut state, &mut crate::prefs::Prefs::default());
    central::enable(&mut state);
    assert!(!same_form(
        state.quick().unwrap(),
        &scope,
        Some("robin"),
        "robin"
    ));
}

#[test]
fn cancellation_is_silent_and_lockout_keeps_the_method() {
    assert!(notice(Failure::Cancelled, Phrase::QuickFace).is_none());
    assert_eq!(
        notice(Failure::Locked, Phrase::QuickTouch),
        Some(Phrase::QuickLocked)
    );
}

#[test]
fn changed_enrolment_names_only_the_biometrics_of_this_platform() {
    assert_eq!(
        notice(Failure::Changed, Phrase::QuickTouch),
        Some(Phrase::QuickChanged)
    );
    assert_eq!(
        notice(Failure::Changed, Phrase::QuickFace),
        Some(Phrase::QuickChangedFace)
    );
}

#[test]
fn refusal_and_temporary_failure_are_different() {
    assert_eq!(
        notice(Failure::Password, Phrase::QuickTouch),
        Some(Phrase::QuickPassword)
    );
    for why in [Error::Busy, Error::Unavailable] {
        assert_eq!(
            notice(Failure::Central(why), Phrase::QuickTouch),
            Some(Phrase::QuickFailed)
        );
    }
}

#[test]
fn a_previous_session_cannot_answer_a_password_check() {
    let line = Arc::new(Line::default());
    let owner = line.clone();
    let worker = std::thread::spawn(move || password(&owner));
    let answer = loop {
        if let Some(send) = line.proof.lock().unwrap().take() {
            break send;
        }
        std::thread::yield_now();
    };
    line.end();
    let _ = answer.send(Zeroizing::new(String::from("example")));
    assert!(matches!(worker.join().unwrap(), Err(Error::Rejected)));
}

#[test]
fn the_twelve_hour_offer_needs_this_device_and_no_other_dialog() {
    let mut view = View::default();
    assert!(!renewal_due(&view, RENEW));
    view.here = Some([7; 16]);
    let before = RENEW.checked_sub(Duration::from_secs(1)).unwrap();
    assert!(!renewal_due(&view, before));
    assert!(renewal_due(&view, RENEW));
    view.at_table = true;
    assert!(renewal_due(&view, RENEW));
    view.proof_open = true;
    assert!(!renewal_due(&view, RENEW));
}

#[cfg(feature = "dev-control")]
#[test]
fn closing_the_form_during_the_system_prompt_discards_a_success() {
    let view = View::default();
    let closed = view.scope.clone();
    let (sender, answers) = mpsc::channel();
    let secret = baylee_quick::Secret::generate().unwrap();
    let sealer = baylee_quick::Software::default();
    let blob = baylee_quick::Sealer::seal(&sealer, secret.bytes()).unwrap();
    let pending = std::thread::spawn(move || ask(&sender, &blob, &closed));
    let Answer::Ask(blob, reply) = answers.recv_timeout(Duration::from_secs(5)).unwrap() else {
        panic!("expected an unlock");
    };
    drop(view);
    let success = baylee_quick::Sealer::unseal(&sealer, &blob, None, "test")
        .poll()
        .unwrap();
    assert!(matches!(success, Outcome::Unsealed(_)));
    let _ = reply.send(success);
    assert!(matches!(pending.join().unwrap(), Outcome::Cancelled));
}

#[test]
fn absent_provider_and_unattended_launches_never_start_a_prompt() {
    let mut state = form();
    state.central.as_mut().unwrap().quick = View::default();
    quick::press(&mut state, Act::Login);
    assert!(state.quick().unwrap().intent.is_none());
    for (automatic, controlled) in [(true, false), (false, true), (true, true)] {
        assert!(!enabled(automatic, controlled));
    }
}
