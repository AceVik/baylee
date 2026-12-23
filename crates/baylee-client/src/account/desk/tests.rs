//! What becomes of a reply: one that comes late, one that never comes, and
//! one from a Central that says too much, the wrong thing or nothing.

use super::*;
use crate::shellkit::avatar::Portraits;
use baylee_account::email::EmailState;
use baylee_account::owner::{PlaySession, SessionInfo};
use baylee_account::{AccountSummary, OwnPicture, SignedIn};
use baylee_client_core::i18n::Lang;
use bevy::ecs::system::RunSystemOnce as _;

/// What was asked of Central, which answers only what a test says.
#[derive(Resource)]
struct Asked(Mutex<mpsc::Receiver<crate::lobby::central::Job>>);

/// Signed in at Central with the account page open.
fn page() -> World {
    let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
    let jobs = crate::lobby::central::queued_for_test(&mut state);
    state.open_settings_for_test(Section::Account);
    let mut world = World::new();
    world.insert_resource(Asked(Mutex::new(jobs)));
    world.insert_resource(state);
    world.init_resource::<Assets<Image>>();
    world.init_resource::<Portraits>();
    world.init_resource::<Messages<bevy::window::FileDragAndDrop>>();
    tended(&mut world);
    assert_eq!(desk(&world).page, Page::Asked);
    world
}

fn go(world: &mut World, section: Section) {
    let mut state = world.resource_mut::<LobbyState>();
    state.open_settings_for_test(section);
    tended(world);
}

fn tended(world: &mut World) {
    world.run_system_once(tend).expect("runs");
    if let Some(asked) = world.get_resource::<Asked>() {
        // Taken up and never answered: a dropped one answers for itself.
        let jobs = asked.0.lock().expect("one thread");
        jobs.try_iter().for_each(std::mem::forget);
    }
}

fn desk(world: &World) -> &Desk {
    &world.resource::<LobbyState>().account
}

/// The page is told `reply`, asked by `by`.
fn told(world: &mut World, by: Asker, reply: Reply) {
    desk(world).send.send((by, reply)).expect("the desk stands");
    tended(world);
}

fn said(world: &World) -> Option<&str> {
    desk(world).said.as_ref().map(|(said, _)| said.as_str())
}

fn english(phrase: Phrase) -> &'static str {
    phrase.text(Lang::En)
}

fn play(at: u16, name: &str) -> PlaySession {
    let mut id = [0; 16];
    id[..2].copy_from_slice(&at.to_be_bytes());
    PlaySession {
        id,
        origin: "https://play.example.org".to_owned(),
        name: name.to_owned(),
        official: false,
        started_at: 1,
        expires_at: 2,
        ends_at: 3,
    }
}

fn session(kind: SessionKind, current: bool) -> SessionInfo {
    SessionInfo {
        kind,
        current,
        signed_in_at: 1,
        expires_at: 2,
        gateways: Vec::new(),
    }
}

/// An account with everything Central answers, and no display name yet.
pub(crate) fn all() -> Own {
    Own {
        email: Part::Told(EmailState {
            mail: true,
            address: Some("robin@example.org".to_owned()),
            confirmed_at: Some(1),
            pending: None,
            pending_until: None,
        }),
        summary: Part::Told(AccountSummary {
            username: "robin".to_owned(),
            display_name: None,
            tag: Some(0x12af),
            recovery: true,
            signed_in_at: 1,
        }),
        picture: Part::Told(OwnPicture {
            picture: None,
            notice: None,
            block: None,
        }),
        public_page: Part::Told(false),
        signed_in: Part::Told(SignedIn {
            sessions: vec![
                session(SessionKind::Native, true),
                session(SessionKind::Browser, false),
            ],
            plays: vec![play(1, "One"), play(2, "Two")],
        }),
    }
}

/// The page, read.
fn read() -> World {
    let mut world = page();
    let by = desk(&world).asker;
    told(&mut world, by, Reply::Page(Box::new(Ok(all()))));
    assert_eq!(desk(&world).page, Page::Read);
    world
}

fn shown_publicly(world: &World) -> &Part<bool> {
    &desk(world).own.as_ref().expect("read").public_page
}

/// A reply to an earlier visit still says what Central did, and touches
/// nothing of the page that stands now; one for another sign-in is nobody's.
#[test]
fn a_late_reply_changes_what_is_known_and_nothing_on_the_page() {
    let mut world = read();
    let before = desk(&world).asker;
    {
        let mut state = world.resource_mut::<LobbyState>();
        press(AccountPress::PublicPage(true), &mut state);
        assert_eq!(state.account.work, Some(Work::Asking));
    }
    // Leaving ends the wait; back again, something else is under way.
    go(&mut world, Section::Audio);
    assert_eq!(desk(&world).work, None);
    go(&mut world, Section::Account);
    world.resource_mut::<LobbyState>().account.work = Some(Work::Reading);

    let picture = RgbaImage::new(20, 20);
    told(&mut world, before, Reply::Picture(Ok(picture)));
    assert!(desk(&world).photo.is_none(), "a picture nobody waits for");
    let refused = Err(Refusal::By(Error::Busy));
    told(
        &mut world,
        before,
        Reply::Changed(Change::PublicPage(true), refused),
    );
    assert_eq!(said(&world), None, "nor its trouble");
    told(
        &mut world,
        before,
        Reply::Changed(Change::PublicPage(true), Ok(())),
    );
    assert_eq!(shown_publicly(&world), &Part::Told(true));
    assert_eq!(desk(&world).work, Some(Work::Reading), "still under way");

    let stranger = Asker {
        epoch: before.epoch + 7,
        visit: before.visit,
    };
    told(&mut world, stranger, Reply::Page(Box::new(Ok(all()))));
    assert_eq!(shown_publicly(&world), &Part::Told(true));
}

/// What was read before is not shown as current once a change got no answer,
/// nor once the page could not be read again.
#[test]
fn what_nobody_answered_is_not_shown_as_current() {
    let mut world = read();
    let by = desk(&world).asker;
    for (change, gone) in [
        (Change::PublicPage(true), Row::PublicProfile),
        (Change::NoPicture, Row::Picture),
        (Change::Others, Row::SignedIn),
        (Change::Name("Robin".to_owned()), Row::DisplayName),
    ] {
        told(&mut world, by, Reply::Page(Box::new(Ok(all()))));
        told(&mut world, by, Reply::Changed(change, Err(LOST)));
        assert_eq!(said(&world), Some(english(Phrase::AccountSilent)));
        let own = desk(&world).own.as_ref().expect("the other parts stand");
        assert_eq!(own.public_page.told().is_none(), gone == Row::PublicProfile);
        assert_eq!(own.picture.told().is_none(), gone == Row::Picture);
        assert_eq!(own.signed_in.told().is_none(), gone == Row::SignedIn);
        assert_eq!(own.summary.told().is_none(), gone == Row::DisplayName);
        assert!(own.email.told().is_some());
    }
    for (error, why) in [
        (Error::Unavailable, Phrase::AccountSilent),
        (Error::TermsRequired, Phrase::AccountTerms),
        (Error::Rejected, Phrase::RefusalSessionEnded),
    ] {
        told(&mut world, by, Reply::Page(Box::new(Ok(all()))));
        told(&mut world, by, Reply::Page(Box::new(Err(error))));
        assert!(desk(&world).own.is_none(), "{error:?}");
        assert_eq!(desk(&world).page, Page::Silent(why));
    }
}

/// What Central confirmed is drawn before the page is read again.
#[test]
fn a_confirmed_change_is_known_at_once() {
    let mut world = read();
    let by = desk(&world).asker;
    let mut done = |change| {
        told(&mut world, by, Reply::Changed(change, Ok(())));
        assert_eq!(said(&world), None);
        let own = desk(&world).own.as_ref().expect("read");
        let signed_in = own.signed_in.told().expect("told");
        let handle = crate::lobby::header::own_handle(world.resource::<LobbyState>());
        (
            signed_in.sessions.len(),
            signed_in.plays.len(),
            handle.map(str::to_owned),
        )
    };
    let named = |name: &str| Some(format!("{name}#12af"));
    assert_eq!(done(Change::PublicPage(true)), (2, 2, named("robin")));
    assert_eq!(
        done(Change::Browser(play(1, "").id)),
        (2, 1, named("robin"))
    );
    assert_eq!(done(Change::Website), (1, 1, named("robin")));
    assert_eq!(done(Change::Others), (1, 0, named("robin")));
    assert_eq!(done(Change::Name("Rob".to_owned())), (1, 0, named("Rob")));
    assert!(!desk(&world).chooses_name(), "it is chosen once");
}

/// Every refusal has the sentence that is true of it.
#[test]
fn each_refusal_has_its_own_sentence() {
    let mut world = read();
    let by = desk(&world).asker;
    let shown = || Change::PublicPage(true);
    let name = || Change::Name("Robin".to_owned());
    for (reply, sentence) in [
        (
            Reply::Changed(shown(), Err(Refusal::Ended)),
            Phrase::RefusalSessionEnded,
        ),
        (
            Reply::Changed(shown(), Err(Refusal::By(Error::Rejected))),
            Phrase::AccountRefused,
        ),
        (
            Reply::Changed(shown(), Err(Refusal::By(Error::TermsRequired))),
            Phrase::AccountTerms,
        ),
        (
            Reply::Changed(shown(), Err(Refusal::By(Error::Busy))),
            Phrase::AccountTooOften,
        ),
        (
            Reply::Changed(shown(), Err(Refusal::By(Error::UpdateRequired))),
            Phrase::RefusalUpdateRequired,
        ),
        (
            Reply::Changed(name(), Err(Refusal::By(Error::Rejected))),
            Phrase::NameRefused,
        ),
        (
            Reply::Sent(Err(Refusal::By(Error::TermsRequired)), None),
            Phrase::AccountTerms,
        ),
        (
            Reply::Sent(Err(Refusal::By(Error::Conflict)), None),
            Phrase::PictureBlocked,
        ),
        (
            Reply::Sent(Ok(Sent::Refused), None),
            Phrase::PictureNoPicture,
        ),
        (
            Reply::Exported(Err(Refusal::By(Error::Rejected))),
            Phrase::ExportSignIn,
        ),
        (
            Reply::Exported(Err(Refusal::Ended)),
            Phrase::RefusalSessionEnded,
        ),
        (
            Reply::Exported(Ok(Err("full".to_owned()))),
            Phrase::ExportFailed,
        ),
    ] {
        told(&mut world, by, reply);
        assert_eq!(said(&world), Some(english(sentence)));
    }
}

/// A Central, or a gateway through it, that sends invisible characters,
/// endless names and endless lists fills no page with them.
#[test]
fn a_hostile_page_becomes_plain_lines() {
    let mut world = page();
    let mut own = all();
    own.summary.told_mut().expect("told").display_name = Some("\u{202e}\n".to_owned());
    own.email.told_mut().expect("told").pending = Some("a\nb@example.org".repeat(400));
    let signed_in = own.signed_in.told_mut().expect("told");
    signed_in.sessions = (0..50)
        .map(|at| session(SessionKind::Browser, at == 49))
        .collect();
    signed_in.plays = (0..5000)
        .map(|at| play(at, &"\u{202e}Good\n\u{200b}Gateway ".repeat(300)))
        .collect();
    signed_in.plays[0].name = "\u{2066}\u{200b}\n".to_owned();
    let by = desk(&world).asker;
    told(&mut world, by, Reply::Page(Box::new(Ok(own))));

    let desk = desk(&world);
    let own = desk.own.as_ref().expect("read");
    assert!(desk.chooses_name(), "an invisible name is none");
    let email = own.email.told().expect("told");
    let pending = email.pending.as_deref().expect("one");
    assert!(pending.len() <= 254 && !pending.contains('\n'));
    let signed_in = own.signed_in.told().expect("told");
    assert_eq!(signed_in.sessions.len(), 2);
    assert!(signed_in.sessions[0].current, "this one first");
    assert_eq!(signed_in.plays.len(), PLAYS);
    assert_eq!(signed_in.plays[0].name, "https://play.example.org");
    let name = &signed_in.plays[1].name;
    assert!(name.starts_with("GoodGateway Good"), "{name}");
    assert_eq!(name.chars().count(), 80);
}

/// A decoder that panics ends the wait like a file that is no picture.
#[test]
fn work_that_panics_ends() {
    let mut world = read();
    let mut state = world.resource_mut::<LobbyState>();
    state
        .account
        .aside(Work::Reading, || panic!("a made-up fault in a decoder"));
    for _ in 0..500 {
        tended(&mut world);
        if desk(&world).work.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(desk(&world).work, None);
    assert_eq!(said(&world), Some(english(Phrase::PictureNoPicture)));
}

/// A question the worker drops, unanswered, is answered all the same.
#[test]
fn a_question_nobody_takes_up_is_no_wait_for_ever() {
    let mut world = read();
    world.remove_resource::<Asked>();
    press(
        AccountPress::Export,
        &mut world.resource_mut::<LobbyState>(),
    );
    assert_eq!(desk(&world).work, Some(Work::Asking));
    tended(&mut world);
    assert_eq!(desk(&world).work, None);
    assert_eq!(said(&world), Some(english(Phrase::AccountSilent)));
}

/// The download is the player's alone, replaces nothing, and says so when it
/// could not be kept.
#[test]
fn the_download_is_kept_whole_or_not_at_all() {
    let dir = std::env::temp_dir().join(format!("baylee-keep-{}", uuid::Uuid::now_v7()));
    let large = "\u{202e}x".repeat(600_000);
    let first = keep(&dir, &large).expect("kept");
    let second = keep(&dir, "{}").expect("kept");
    assert!(first.ends_with("baylee-account.json"), "{first}");
    assert!(second.ends_with("baylee-account (2).json"), "{second}");
    assert_eq!(std::fs::read_to_string(&first).expect("there"), large);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = std::fs::metadata(&second).expect("there").permissions();
        assert_eq!(mode.mode() & 0o777, 0o600);
    }
    // Where a file stands in the folder's place, nothing can be kept.
    assert!(keep(std::path::Path::new(&first), "{}").is_err());
    std::fs::remove_dir_all(&dir).expect("cleared");
}

/// The arrow keys move the square under the focus and nothing else; with
/// Shift ten times as far.
#[test]
fn the_arrows_move_the_focused_square() {
    let mut world = read();
    world.init_resource::<Messages<KeyboardInput>>();
    world.init_resource::<ButtonInput<KeyCode>>();
    let pixels = RgbaImage::new(400, 100);
    let mut crop = Crop::new(400, 100);
    crop.drag(-10.0, 0.0);
    let photo = world
        .resource_scope(|_, mut images: Mut<Assets<Image>>| Photo::new(pixels, crop, &mut images));
    world.resource_mut::<LobbyState>().account.photo = Some(photo);
    let window = world.spawn_empty().id();
    let square = world
        .spawn((
            CropView,
            crate::shellkit::focus::Stop::new("settings", "picture-crop"),
        ))
        .id();
    let mut after = |focus: Entity, key: Key| {
        world.insert_resource(InputFocus::from_entity(focus));
        world.write_message(KeyboardInput {
            key_code: KeyCode::ArrowRight,
            logical_key: key,
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window,
        });
        world.run_system_once(crop_keys).expect("runs");
        world.resource_mut::<Messages<KeyboardInput>>().clear();
        desk(&world).photo.as_ref().expect("being cut").crop
    };
    let first = after(window, Key::ArrowRight);
    assert_eq!(first, crop, "the focus is elsewhere");
    let moved = after(square, Key::ArrowRight);
    assert_ne!(moved, first);
    assert_eq!(after(square, Key::ArrowLeft), first, "and back");
    assert_eq!(after(square, Key::Enter), first, "no arrow");
}
