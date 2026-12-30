//! When a `baylee:` link is followed, from the form a launch opens onwards:
//! the link first, while the player signs in, in the lobby, and in a game.
//! What each kind of link then does is `lobby::links`' own tests.

use super::central_door::launched;
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::links::Arrived;
use crate::lobby::central;
use crate::lobby::confirm::Destructive;
use baylee_client_core::deeplink::{Link, Origins, read};
use baylee_client_core::lobby::gateway_info::Probe;

const HERE: &str = "https://device.invalid";
const ORIGIN: &str = "https://gateway.example.org";
const DROP: Press = Press::Front(FrontPress::DropLink);
const OFFLINE: Press = Press::Front(FrontPress::PlayOffline);
const WITHOUT_ACCOUNT: Press = Press::Front(FrontPress::WithoutAccount);
const NO: Press = Press::Shared(SharedPress::CancelDestructive);

fn gateway() -> Link {
    Link::AddGateway(ORIGIN.into())
}

fn invite() -> Link {
    read("baylee://invite/Zm9vYmFyLWJheWxlZS0xMA", Origins::Public).expect("an invite link")
}

/// The link is read, as `links::intake` leaves it, and a few frames pass.
fn arrives(app: &mut App, link: Link) {
    app.world_mut().resource_mut::<Arrived>().link = Some(link);
    frames(app);
}

fn frames(app: &mut App) {
    for _ in 0..4 {
        app.update();
    }
    settle(app);
}

fn go(app: &mut App, wanted: Press) {
    press(app, wanted);
    frames(app);
}

fn state(app: &mut App) -> Mut<'_, LobbyState> {
    app.world_mut().resource_mut::<LobbyState>()
}

fn waits(app: &App) -> bool {
    app.world().resource::<Arrived>().link.is_some()
}

/// The gateway the lobby asks about.
fn asked(app: &App) -> Option<&str> {
    match &app.world().resource::<LobbyState>().confirmation {
        Some(Destructive::AddGateway(url)) => Some(url),
        None => None,
        Some(other) => panic!("{other:?}"),
    }
}

fn asks_about_mara(app: &App) -> bool {
    matches!(
        &app.world().resource::<LobbyState>().confirmation,
        Some(Destructive::FriendInvite(asked)) if asked.inviter() == "Mara#002a"
    )
}

/// How often the form names the link that waits.
fn named(app: &mut App, words: &str) -> usize {
    let lines = labels(app).iter().filter(|line| *line == words).count();
    let dropped = presses(app).iter().filter(|press| **press == DROP).count();
    assert_eq!(lines, dropped, "the line and its cross");
    lines
}

fn gateway_line() -> String {
    Phrase::LinkGatewaySignInFirst.fill(Lang::En, &[ORIGIN])
}

/// The player answers no, and nothing comes back.
fn no_and_never_again(app: &mut App) {
    go(app, NO);
    assert_eq!(asked(app), None);
    assert!(!waits(app), "asked once");
}

#[test]
fn a_link_that_starts_the_client_is_named_on_the_sign_in() {
    let mut app = launched(&[HERE]);
    assert!(!presses(&mut app).contains(&DROP), "no link, no line");
    arrives(&mut app, gateway());
    assert_eq!(named(&mut app, &gateway_line()), 1);
    assert_eq!(asked(&app), None, "nothing is asked over the sign-in");
    assert!(
        presses(&mut app).contains(&WITHOUT_ACCOUNT),
        "the form is the one the launch opened"
    );
    // What the form says besides leaves the line alone.
    state(&mut app)
        .lobby
        .tell_refusal(Phrase::LibraryReadFailed, &[]);
    frames(&mut app);
    assert_eq!(named(&mut app, &gateway_line()), 1);

    central::restored_for_test(&mut state(&mut app), vec![HERE.into()]);
    frames(&mut app);
    assert_eq!(asked(&app), Some(ORIGIN));
    assert_eq!(named(&mut app, &gateway_line()), 0);
    no_and_never_again(&mut app);
}

/// Offline play leaves the form standing behind it. The question comes all
/// the same, and its yes reaches this device's own list and its file.
#[test]
fn offline_the_link_asks_for_this_devices_list() {
    let mut app = launched(&[HERE]);
    app.insert_resource(crate::settings::ClientSettings::default());
    arrives(&mut app, gateway());
    go(&mut app, OFFLINE);
    assert_eq!(asked(&app), Some(ORIGIN));
    // The yes, without its question to the address itself.
    state(&mut app).confirmation = None;
    let url = state(&mut app).ask_gateway(ORIGIN.into()).expect("asked");
    let answer = Reply::Gateway {
        url,
        probe: Probe::Older,
        millis: None,
    };
    app.world()
        .resource::<Mailbox>()
        .0
        .lock()
        .expect("mailbox")
        .push(answer);
    frames(&mut app);
    let both = vec![HERE.to_string(), ORIGIN.to_string()];
    assert_eq!(state(&mut app).device_gateways(), both);
    let kept = app.world().resource::<crate::settings::ClientSettings>();
    assert_eq!(kept.gateways, both);
    assert!(!waits(&app));

    // The same link once more knows it.
    arrives(&mut app, gateway());
    assert_eq!(asked(&app), None);
    assert!(!waits(&app));
}

#[test]
fn past_the_form_without_an_account_the_form_does_not_come_back() {
    let mut app = launched(&[HERE]);
    arrives(&mut app, gateway());
    go(&mut app, WITHOUT_ACCOUNT);
    assert_eq!(asked(&app), Some(ORIGIN));
    assert!(!state(&mut app).central_pending());
    no_and_never_again(&mut app);
}

#[test]
fn a_dropped_link_is_gone() {
    let mut app = launched(&[HERE]);
    arrives(&mut app, gateway());
    go(&mut app, DROP);
    assert_eq!(named(&mut app, &gateway_line()), 0);
    assert!(!waits(&app));
    go(&mut app, WITHOUT_ACCOUNT);
    assert_eq!(asked(&app), None);
    // The next one begins anew.
    go(&mut app, Press::Front(FrontPress::BackToCentral));
    arrives(&mut app, gateway());
    assert_eq!(named(&mut app, &gateway_line()), 1);
}

/// The sign-in is out and refused, and the player tries again.
#[test]
fn a_link_while_the_player_signs_in_waits_for_the_outcome() {
    let mut app = launched(&[HERE]);
    {
        let mut state = state(&mut app);
        state.lobby.set_field(Field::Username, "mara");
        state
            .lobby
            .set_field(Field::Password, "correct horse battery");
    }
    press(&mut app, Press::Front(FrontPress::Submit));
    assert!(state(&mut app).lobby.busy(), "the sign-in is out");
    app.world_mut().resource_mut::<Arrived>().link = Some(gateway());
    app.update();
    assert_eq!(asked(&app), None);
    // A test's Central is a port nobody answers on.
    let long = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while state(&mut app).lobby.busy() {
        assert!(std::time::Instant::now() < long, "no answer");
        std::thread::sleep(std::time::Duration::from_millis(20));
        app.update();
    }
    frames(&mut app);
    assert_eq!(named(&mut app, &gateway_line()), 1);
    assert_eq!(asked(&app), None);
    central::restored_for_test(&mut state(&mut app), vec![HERE.into()]);
    frames(&mut app);
    assert_eq!(asked(&app), Some(ORIGIN));
    no_and_never_again(&mut app);
}

#[test]
fn in_the_lobby_a_link_asks_at_once_but_over_nothing() {
    let mut app = launched(&[HERE]);
    go(&mut app, OFFLINE);
    state(&mut app).confirmation = Some(Destructive::ForgetGateway(HERE.into()));
    arrives(&mut app, gateway());
    assert!(matches!(
        state(&mut app).confirmation,
        Some(Destructive::ForgetGateway(_))
    ));
    go(&mut app, NO);
    assert_eq!(asked(&app), Some(ORIGIN));
    no_and_never_again(&mut app);

    // The question about the last start's crash has its own window.
    app.world_mut()
        .resource_mut::<crate::report::ReportDesk>()
        .open = true;
    arrives(&mut app, gateway());
    assert_eq!(asked(&app), None);
    app.world_mut()
        .resource_mut::<crate::report::ReportDesk>()
        .open = false;
    frames(&mut app);
    assert_eq!(asked(&app), Some(ORIGIN));
}

#[test]
fn a_link_in_a_game_asks_after_it() {
    let mut app = launched(&[HERE]);
    go(&mut app, OFFLINE);
    phase(&mut app, DuelPhase::Playing);
    arrives(&mut app, gateway());
    assert_eq!(asked(&app), None);
    assert!(waits(&app));
    phase(&mut app, DuelPhase::Closed);
    frames(&mut app);
    assert_eq!(asked(&app), Some(ORIGIN));
    no_and_never_again(&mut app);
}

/// The invite waits as a gateway does. It takes an account, so past the form
/// it is not asked about but kept for the sign-in.
#[test]
fn an_invite_that_starts_the_client_waits_for_the_sign_in() {
    let words = Phrase::InviteLinkSignIn.text(Lang::En);
    for past in [OFFLINE, WITHOUT_ACCOUNT] {
        let mut app = launched(&[HERE]);
        arrives(&mut app, invite());
        assert_eq!(named(&mut app, words), 1);
        go(&mut app, past);
        assert!(waits(&app));
        assert!(!state(&mut app).invite_link.asks_central());
        assert!(state(&mut app).confirmation.is_none());

        state(&mut app).offline = None;
        let _jobs = central::queued_for_test(&mut state(&mut app));
        frames(&mut app);
        assert!(!waits(&app), "asked once");
        // The answer comes in a game, and its question after it.
        phase(&mut app, DuelPhase::Playing);
        state(&mut app).invite_link.central_answers();
        frames(&mut app);
        assert!(!asks_about_mara(&app));
        phase(&mut app, DuelPhase::Closed);
        frames(&mut app);
        assert!(asks_about_mara(&app));
        go(&mut app, NO);
        assert!(state(&mut app).confirmation.is_none());
    }
}

/// Met offline, the player is told once what it takes, and it is kept.
#[test]
fn an_invite_met_offline_is_told_once_and_kept() {
    let words = Phrase::InviteLinkSignIn.text(Lang::En);
    let mut app = launched(&[HERE]);
    go(&mut app, OFFLINE);
    arrives(&mut app, invite());
    assert_eq!(state(&mut app).lobby.status(), words);
    state(&mut app).lobby.clear_status();
    frames(&mut app);
    assert_eq!(state(&mut app).lobby.status(), "", "once");
    assert!(waits(&app));
}

/// What nobody took up is not kept for whoever signs in next.
#[test]
fn a_link_without_an_account_waits_ten_minutes_and_not_past_a_sign_out() {
    let sign_in_at_central = |app: &mut App| {
        state(app).offline = None;
        let jobs = central::queued_for_test(&mut state(app));
        frames(app);
        jobs
    };
    let mut app = launched(&[HERE]);
    go(&mut app, OFFLINE);
    arrives(&mut app, invite());
    assert!(waits(&app));
    app.world_mut()
        .resource_mut::<Arrived>()
        .bypass_change_detection()
        .has_waited_enough();
    crate::links::forget_for_test(app.world_mut());
    assert!(!waits(&app), "ten minutes are over");
    let _jobs = sign_in_at_central(&mut app);
    assert!(!state(&mut app).invite_link.asks_central());

    // At a gateway with accounts of its own.
    let mut app = launched(&[HERE]);
    go(&mut app, WITHOUT_ACCOUNT);
    stocked(&mut app);
    frames(&mut app);
    arrives(&mut app, invite());
    assert!(waits(&app));
    sign_out_from_the_header(&mut app);
    frames(&mut app);
    assert!(!waits(&app), "it was the one's who left");
    let _jobs = sign_in_at_central(&mut app);
    assert!(!state(&mut app).invite_link.asks_central());
}
