//! The account page of the settings: what it offers for what Central
//! answered, and the way of a picture from a file to the square.

#[allow(clippy::wildcard_imports)]
use super::*;
use crate::account::{AccountPress, Page, Site, Work, sample as all};
use crate::filepick::{Answer, Kind};
use baylee_account::owner::SessionKind;
use baylee_account::{Error, Own, Part};
use baylee_client_core::settings_map::Section;
use bevy::window::FileDragAndDrop;
use std::sync::mpsc;

fn act(press: AccountPress) -> Press {
    Press::Settings(SettingsPress::Account(press))
}

/// Signed in at Central, on the account page. The receiver keeps the worker's
/// queue, so what is asked finds room.
fn page() -> (App, mpsc::Receiver<central::Job>) {
    page_with(stocked)
}

fn page_with(gateway: impl Fn(&mut App)) -> (App, mpsc::Receiver<central::Job>) {
    let mut app = headless();
    app.init_resource::<Assets<Image>>()
        .init_resource::<crate::shellkit::avatar::Portraits>()
        .init_resource::<crate::settings::ClientSettings>();
    gateway(&mut app);
    sized(&mut app, 1400.0);
    let (handle, jobs) = central::Handle::queued_for_test();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        central::restored_for_test(&mut state, Vec::new());
        let held = state.central.as_mut().expect("signed in");
        held.handle = Some(handle);
        held.profile_handle = Some("Robin#00af".to_string());
    }
    // Nothing answers a press while the front door still moves.
    settle(&mut app);
    drain(&jobs);
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state.settings = SettingsPane::Open;
    crate::settingsui::show(&mut state, Section::Account);
    app.update();
    app.update();
    drain(&jobs);
    (app, jobs)
}

/// The worker's queue holds four: what was asked is taken out, so that the next
/// question finds room. It is never answered; a job that is dropped answers for
/// itself.
fn drain(jobs: &mpsc::Receiver<central::Job>) {
    jobs.try_iter().for_each(std::mem::forget);
}

fn answered(app: &mut App, own: Own) {
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    assert_eq!(state.account.page, Page::Asked, "read when it is opened");
    state.account.own = Some(own);
    state.account.page = Page::Read;
    app.update();
}

/// Runs frames until the work off the main thread is back.
fn until(app: &mut App, done: impl Fn(&LobbyState) -> bool) {
    for _ in 0..500 {
        app.update();
        if done(app.world().resource::<LobbyState>()) {
            app.update();
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("the picture never came back");
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(width, height, image::Rgba([20, 90, 160, 255]))
        .write_to(&mut bytes, image::ImageFormat::Png)
        .expect("encodes");
    bytes.into_inner()
}

/// A Central that answers these on its website alone (every one before
/// 22.12.2026): each row leads there, and nothing is offered that would be
/// refused.
#[test]
fn what_central_keeps_to_its_website_is_opened_there() {
    let (mut app, _jobs) = page();
    let own = Own {
        email: all().email,
        ..Own::default()
    };
    answered(&mut app, own);
    let said = labels(&mut app);
    for wanted in ["Robin#00af", "robin@example.org"] {
        assert!(said.iter().any(|s| s == wanted), "{wanted}: {said:?}");
    }
    let found = presses(&mut app);
    for none in [
        AccountPress::Choose,
        AccountPress::PublicPage(true),
        AccountPress::EndWebsite,
    ] {
        assert!(!found.contains(&act(none)), "{none:?} would be refused");
    }
    press(&mut app, act(AccountPress::Open(Site::Profile)));
    press(&mut app, act(AccountPress::Open(Site::Security)));
    press(&mut app, act(AccountPress::Open(Site::Privacy)));
    assert_eq!(
        source::take_opened_urls_for_test(&app),
        [
            "https://baylee.app/en/account/profile",
            "https://baylee.app/en/account/security",
            "https://baylee.app/en/account/privacy"
        ]
    );
}

/// With a Central that has it all for a client, the page does it all.
#[test]
fn the_page_offers_what_central_answers() {
    let (mut app, _jobs) = page();
    answered(&mut app, all());
    let found = presses(&mut app);
    for wanted in [
        AccountPress::Choose,
        AccountPress::PublicPage(true),
        AccountPress::EndWebsite,
        AccountPress::EndBrowser(browser(&all())),
        AccountPress::EndOthers,
        AccountPress::Export,
    ] {
        assert!(found.contains(&act(wanted)), "{wanted:?}: {found:?}");
    }
    assert!(
        !found.contains(&act(AccountPress::Remove)),
        "there is no picture to remove"
    );
}

/// From the file to the square and to Central: nothing is sent before the
/// player says so, and the other buttons wait while it is.
#[test]
fn a_chosen_picture_is_cut_and_only_then_sent() {
    let (mut app, jobs) = page();
    answered(&mut app, all());
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state
        .files
        .answer_for_test(Kind::Picture, Answer::Chosen(png(300, 200)));
    until(&mut app, |state| state.account.photo.is_some());
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.account.work, None, "nothing is sent");
    drain(&jobs);
    let side = |app: &App| {
        let state = app.world().resource::<LobbyState>();
        state
            .account
            .photo
            .as_ref()
            .expect("being cut")
            .crop
            .pixels()
    };
    assert_eq!(
        side(&app),
        (50, 0, 200),
        "the largest square, in the middle"
    );
    press(&mut app, act(AccountPress::Turn));
    until(&mut app, |state| state.account.work.is_none());
    assert_eq!(side(&app), (0, 50, 200), "turned with its detail");
    drain(&jobs);
    press(&mut app, act(AccountPress::Save));
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.account.work, Some(Work::Sending));
    assert!(
        !presses(&mut app).contains(&act(AccountPress::Save)),
        "not sent twice"
    );
}

/// A file dropped on the page is read as a chosen one, and says why when it
/// is no picture; dropped anywhere else it is nothing.
#[test]
fn a_dropped_file_is_a_picture_only_on_the_page() {
    let dir = std::env::temp_dir().join(format!("baylee-account-{}", uuid::Uuid::now_v7()));
    std::fs::create_dir(&dir).expect("a directory");
    let (good, bad) = (dir.join("me.png"), dir.join("me.txt"));
    std::fs::write(&good, png(64, 64)).expect("written");
    std::fs::write(&bad, "no picture").expect("written");
    let (mut app, _jobs) = page();
    answered(&mut app, all());
    let drop = |app: &mut App, path: &std::path::Path| {
        app.world_mut().write_message(FileDragAndDrop::DroppedFile {
            window: Entity::PLACEHOLDER,
            path_buf: path.to_owned(),
        });
        app.update();
    };
    drop(&mut app, &bad);
    until(&mut app, |state| state.account.said.is_some());
    let said = labels(&mut app);
    let wrong = Phrase::PictureNoPicture.text(Lang::En);
    assert!(said.iter().any(|s| s == wrong), "{said:?}");
    drop(&mut app, &good);
    until(&mut app, |state| state.account.photo.is_some());

    // Leaving the page lets the picture go.
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    crate::settingsui::show(&mut state, Section::Audio);
    app.update();
    drop(&mut app, &good);
    let state = app.world().resource::<LobbyState>();
    assert!(state.account.photo.is_none() && state.account.work.is_none());
    std::fs::remove_dir_all(&dir).expect("cleared");
}

/// Removing the picture asks first, and a sign-out forgets what was read.
#[test]
fn removing_asks_first_and_signing_out_forgets() {
    let (mut app, jobs) = page();
    let mut own = all();
    own.picture.told_mut().expect("told").picture = Some(baylee_account::picture::Picture {
        key: [1; 16],
        side: 256,
        avif_bytes: 1,
        png_bytes: 1,
        sequence_bytes: None,
        sha256: [2; 32],
        set_at: 1,
    });
    answered(&mut app, own);
    press(&mut app, act(AccountPress::Remove));
    let state = app.world().resource::<LobbyState>();
    assert!(state.confirmation.is_some() && state.account.work.is_none());
    drain(&jobs);
    press(&mut app, Press::Shared(SharedPress::ConfirmDestructive));
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    assert_eq!(state.account.work, Some(Work::Asking));
    state.central = None;
    app.update();
    let state = app.world().resource::<LobbyState>();
    assert!(state.account.own.is_none() && state.account.work.is_none());
}

/// Signed in at Central with no gateway chosen yet, the page is offered and
/// answers: the account is Central's, not a gateway's. What only a gateway
/// can do is not drawn.
#[test]
fn the_page_needs_no_gateway() {
    let (mut app, _jobs) = page_with(|_| {});
    answered(&mut app, all());
    let said = labels(&mut app);
    let refused = Phrase::SettingsSignInToChange.text(Lang::En);
    assert!(!said.iter().any(|s| s == refused), "{said:?}");
    let found = presses(&mut app);
    assert!(found.contains(&act(AccountPress::Export)));
    assert!(!found.contains(&Press::Settings(SettingsPress::AskToDeleteAccount)));
    // Nor does any other setting that the account keeps.
    for section in [
        Section::Graphics,
        Section::Audio,
        Section::Notifications,
        Section::Calls,
        Section::Controls,
        Section::Gameplay,
    ] {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        assert!(state.lobby.token().is_none());
        crate::settingsui::show(&mut state, section);
        app.update();
        app.update();
        let said = labels(&mut app);
        assert!(!said.iter().any(|s| s == refused), "{section:?}: {said:?}");
    }
}

/// Before sign-in a section on a phone asks for it once, on its first row that
/// waits; the rows after it wear a lock. A desk has the room for the words.
#[test]
fn a_phones_section_asks_for_the_sign_in_once() {
    let mut app = headless();
    app.init_resource::<crate::settings::ClientSettings>();
    sized(&mut app, 1400.0);
    settle(&mut app);
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    assert!(state.lobby.token().is_none());
    state.settings = SettingsPane::Open;
    crate::settingsui::show(&mut state, Section::Gameplay);
    let asked = Phrase::SettingsSignInToChange.text(Lang::En);
    let count = |app: &mut App, words: &str| {
        app.update();
        app.update();
        let mut texts = app.world_mut().query::<&Text>();
        texts.iter(app.world()).filter(|t| t.0 == words).count()
    };
    let rows = count(&mut app, asked);
    assert!(rows > 1);
    // A section of the list beside it wears one of its own.
    let locks = count(&mut app, "\u{f023}");
    let mut windows = app.world_mut().query::<&mut Window>();
    let mut window = windows.iter_mut(app.world_mut()).next().unwrap();
    window.resolution.set(844.0, 390.0);
    app.insert_resource(crate::shellkit::InputClass::Touch);
    assert_eq!(count(&mut app, asked), 1);
    assert_eq!(count(&mut app, "\u{f023}"), locks + rows - 1);
}

/// The first browser signed in at a gateway.
fn browser(own: &Own) -> [u8; 16] {
    own.signed_in.told().expect("told").plays[0].id
}

/// While Central is silent the page says so once, with *Retry*, and offers
/// nothing it does not know to be offered.
#[test]
fn a_silent_central_is_said_once() {
    let (mut app, _jobs) = page();
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state.account.page = Page::Silent(Phrase::AccountSilent);
    app.update();
    let found = presses(&mut app);
    for none in [AccountPress::Choose, AccountPress::Export] {
        assert!(!found.contains(&act(none)), "{none:?}");
    }
    let retries = |found: &[Press]| {
        let again = act(AccountPress::Retry);
        found.iter().filter(|press| **press == again).count()
    };
    assert_eq!(retries(&found), 1);
    let silent = Phrase::AccountSilent.text(Lang::En);
    let said = |app: &mut App| labels(app).iter().filter(|s| *s == silent).count();
    assert_eq!(said(&mut app), 1);

    // Asked again, it knows a part: only the others say so.
    press(&mut app, act(AccountPress::Retry));
    app.update();
    let mut own = all();
    own.picture = Part::Failed(Error::Unavailable);
    own.public_page = Part::Failed(Error::Unavailable);
    own.signed_in = Part::Failed(Error::Unavailable);
    answered(&mut app, own);
    let found = presses(&mut app);
    assert!(!found.contains(&act(AccountPress::Choose)));
    assert!(!found.contains(&act(AccountPress::PublicPage(true))));
    assert!(!found.contains(&act(AccountPress::PublicPage(false))));
    assert!(found.contains(&act(AccountPress::Export)));
    assert_eq!((retries(&found), said(&mut app)), (3, 3));
}

/// Only the session that asked is *This device*, whatever its kind; every
/// other one has a way out and a place of its own for the keys.
#[test]
fn every_other_device_is_signed_out_on_its_own() {
    let (mut app, _jobs) = page();
    let mut own = all();
    let signed_in = own.signed_in.told_mut().expect("told");
    signed_in.sessions[0].current = false;
    signed_in.sessions[1].current = true;
    assert_eq!(signed_in.sessions[0].kind, SessionKind::Native);
    let plays: Vec<_> = signed_in.plays.iter().map(|play| play.id).collect();
    answered(&mut app, own);
    let said = labels(&mut app);
    let count = |phrase: Phrase| said.iter().filter(|s| *s == phrase.text(Lang::En)).count();
    assert_eq!(count(Phrase::SignedInHere), 1);
    assert_eq!(count(Phrase::SignedInClient), 1);
    assert_eq!(count(Phrase::SignedInWebsite), 0, "that one is here");
    let found = presses(&mut app);
    assert!(found.contains(&Press::Hub(HubPress::SignOut)));
    assert!(!found.contains(&act(AccountPress::EndWebsite)));
    for id in plays {
        assert!(found.contains(&act(AccountPress::EndBrowser(id))));
    }
    let mut stops = app
        .world_mut()
        .query::<(&crate::shellkit::focus::Stop, &Press)>();
    let mut places: Vec<_> = stops
        .iter(app.world())
        .filter(|(stop, _)| stop.id == "signed-in")
        .map(|(stop, _)| stop.item)
        .collect();
    places.sort_unstable();
    assert_eq!(places, [0, 1, 2, 3, 4], "each device and all others");
}

#[test]
fn this_device_can_sign_out_without_a_central_session_list() {
    let mut app = headless();
    app.init_resource::<Assets<Image>>()
        .init_resource::<crate::shellkit::avatar::Portraits>()
        .init_resource::<crate::settings::ClientSettings>();
    stocked(&mut app);
    let mut window = Window::default();
    window.resolution.set(844.0, 390.0);
    app.world_mut().spawn(window);
    app.insert_resource(crate::shellkit::InputClass::Touch);
    settle(&mut app);
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    assert!(state.can_play_online() && !state.central_ready());
    state.settings = SettingsPane::Open;
    crate::settingsui::show(&mut state, Section::Account);
    app.update();
    app.update();
    assert!(labels(&mut app).contains(&Phrase::SignedInHere.text(Lang::En).to_owned()));
    let out = Press::Hub(HubPress::SignOut);
    assert!(presses(&mut app).contains(&out));
    press(&mut app, out);
    let state = app.world().resource::<LobbyState>();
    assert!(!state.can_play_online());
    assert!(!state.settings_open());
}

#[test]
fn this_device_ends_both_sessions() {
    let (mut app, _jobs) = page();
    stocked(&mut app);
    answered(&mut app, all());
    let state = app.world().resource::<LobbyState>();
    assert!(state.central_ready() && state.can_play_online());
    press(&mut app, Press::Hub(HubPress::SignOut));
    let state = app.world().resource::<LobbyState>();
    assert!(!state.central_ready() && !state.can_play_online());
    assert!(!state.settings_open());
}

/// An account without a display name chooses one, once: the box takes keys, a
/// name nobody may have is refused here, and a good one is asked about before
/// Central is.
#[test]
fn a_display_name_is_chosen_once() {
    let (mut app, jobs) = page();
    answered(&mut app, all());
    press(&mut app, Press::Shared(SharedPress::Focus(Field::OwnName)));
    let write = |app: &mut App, text: &str| {
        for ch in text.chars() {
            app.world_mut().write_message(typed(ch));
            app.update();
        }
    };
    write(&mut app, "ki");
    press(&mut app, act(AccountPress::TakeName));
    let said = labels(&mut app);
    let refused = Phrase::NameRefused.text(Lang::En);
    assert!(said.iter().any(|s| s == refused), "{said:?}");
    write(&mut app, "wi");
    press(&mut app, act(AccountPress::TakeName));
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.lobby.field(Field::OwnName), "kiwi");
    assert!(state.confirmation.is_some() && state.account.work.is_none());
    drain(&jobs);
    press(&mut app, Press::Shared(SharedPress::ConfirmDestructive));
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.account.work, Some(Work::Asking));

    // Chosen: no box any more, and nothing is typed into it.
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state.account.work = None;
    let own = state.account.own.as_mut().expect("read");
    own.summary.told_mut().expect("told").display_name = Some("kiwi".to_string());
    app.update();
    app.update();
    assert!(!presses(&mut app).contains(&act(AccountPress::TakeName)));
    let state = app.world().resource::<LobbyState>();
    assert!(!state.lobby.typing_here());
    let said = labels(&mut app);
    let stands = Phrase::NameStands.text(Lang::En);
    assert!(said.iter().any(|s| s == stands), "{said:?}");
}

/// What an administrator decided is said here, with the reason and until
/// when; so are both addresses while one waits.
#[test]
fn what_central_decided_is_said_with_its_reason() {
    use baylee_account::{PictureNotice, PictureReason, UploadBlock};
    let (mut app, _jobs) = page();
    let mut own = all();
    let email = own.email.told_mut().expect("told");
    email.address = Some("old@example.org".to_owned());
    email.pending = Some("new@example.org".to_owned());
    email.pending_until = Some(1_798_000_000);
    let picture = own.picture.told_mut().expect("told");
    picture.picture = None;
    picture.block = Some(UploadBlock::Until {
        until: 1_798_600_000,
    });
    picture.notice = Some(PictureNotice {
        at: 1_798_000_000,
        reason: PictureReason::Impersonation,
        note: Some("Please use one of your own.".to_owned()),
    });
    answered(&mut app, own);
    let said = labels(&mut app).join("\n");
    let when = |at| {
        let offset = crate::lobby::invites::link::local_offset();
        baylee_client_core::social::invites::when(at, offset, Lang::En)
    };
    let (began, ends) = (when(1_798_000_000), when(1_798_600_000));
    let why = Phrase::PictureImpersonation.text(Lang::En);
    for sentence in [
        "old@example.org".to_owned(),
        Phrase::EmailWaiting.fill(Lang::En, &["new@example.org"]),
        Phrase::EmailCode.fill(Lang::En, &[&began]),
        Phrase::PictureTakenDown.fill(Lang::En, &[&began, why]),
        "Please use one of your own.".to_owned(),
        Phrase::PictureBlockedUntil.fill(Lang::En, &[&ends]),
    ] {
        assert!(said.contains(&sentence), "{sentence:?} is missing:\n{said}");
    }
}

/// *Sign out everywhere else* counts what it ends. Another client's session
/// is the website's to end, so with one browser beside it there is nothing to
/// sign out together.
#[test]
fn another_client_is_not_among_the_ones_signed_out_together() {
    let (mut app, _jobs) = page();
    let mut own = all();
    let signed_in = own.signed_in.told_mut().expect("told");
    signed_in.plays.truncate(1);
    for session in &mut signed_in.sessions {
        if !session.current {
            session.kind = baylee_account::owner::SessionKind::Native;
        }
    }
    assert!(signed_in.sessions.iter().any(|session| !session.current));
    answered(&mut app, own);
    let said = labels(&mut app).join("\n");
    assert!(
        said.contains(Phrase::SignedInClient.text(Lang::En)),
        "{said}"
    );
    assert!(
        !said.contains(Phrase::SignOutOthers.text(Lang::En)),
        "{said}"
    );
}
