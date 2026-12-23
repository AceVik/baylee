//! The account page of the settings: what it offers for what Central
//! answered, and the way of a picture from a file to the square.

#[allow(clippy::wildcard_imports)]
use super::*;
use crate::account::{AccountPress, Page, Site, Work};
use crate::filepick::{Answer, Kind};
use baylee_account::email::EmailState;
use baylee_account::owner::{PlaySession, SessionInfo, SessionKind};
use baylee_account::{Own, OwnPicture, SignedIn};
use baylee_client_core::settings_map::Section;
use bevy::window::FileDragAndDrop;
use std::sync::mpsc;

const PLAY: [u8; 16] = [9; 16];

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

/// The worker's queue holds four: what other parts of the lobby asked is taken
/// out, so that the page's next question finds room.
fn drain(jobs: &mpsc::Receiver<central::Job>) {
    while jobs.try_recv().is_ok() {}
}

fn answered(app: &mut App, own: Own) {
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    assert_eq!(state.account.page, Page::Asked, "read when it is opened");
    state.account.own = Some(own);
    state.account.page = Page::Read;
    app.update();
}

/// What a Central answers that has all of it for a client.
fn all() -> Own {
    Own {
        email: Some(EmailState {
            mail: true,
            address: Some("robin@example.org".to_string()),
            confirmed_at: Some(1),
            pending: None,
            pending_until: None,
        }),
        picture: Some(OwnPicture {
            picture: None,
            notice: None,
            block: None,
        }),
        public_page: Some(false),
        signed_in: Some(SignedIn {
            sessions: [SessionKind::Native, SessionKind::Browser]
                .map(|kind| SessionInfo {
                    current: kind == SessionKind::Native,
                    kind,
                    signed_in_at: 1_790_000_000,
                    expires_at: 1_790_100_000,
                    gateways: Vec::new(),
                })
                .into(),
            plays: vec![PlaySession {
                id: PLAY,
                origin: "https://play.example.org".to_string(),
                name: "Example".to_string(),
                official: false,
                started_at: 1_790_000_000,
                expires_at: 1_790_100_000,
                ends_at: 1_790_200_000,
            }],
        }),
    }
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
    assert_eq!(
        source::take_opened_urls_for_test(&app),
        [
            "https://baylee.app/en/account/profile",
            "https://baylee.app/en/account/security"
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
        AccountPress::EndBrowser(PLAY),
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
    own.picture.as_mut().expect("set").picture = Some(baylee_account::picture::Picture {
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
}
