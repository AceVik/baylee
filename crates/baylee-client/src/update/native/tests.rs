//! The start and the exit on a real folder, and what an outcome shows.

use super::*;
use baylee_update::apply::Staged;
use baylee_update::plan::NEW;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::AtomicU32;

fn updater(install: &Install, allowed: bool) -> Updater {
    Updater {
        service: Mutex::new(None),
        install: Some(install.clone()),
        version: "0.1.0-beta.2".into(),
        dev: false,
        allowed: AtomicBool::new(allowed),
        deferred: AtomicBool::new(false),
        games: Games::beside(Some(install)),
    }
}

/// What winit does on macOS's "Quit" (`bevy_winit`'s `exiting`): it clears
/// the world, and that alone has to install the update.
#[test]
fn clearing_the_world_as_quit_does_installs_the_update() {
    let (base, install) = installed();
    stage(&install);
    let mut world = World::new();
    world.insert_resource(updater(&install, true));
    world.clear_all();
    assert_eq!(program(&base), "new");
    let _ = fs::remove_dir_all(base);
}

/// A still newer version was downloading when the player quit: the exit waits
/// for it to let go of the folder and installs the one that is ready.
#[test]
fn an_exit_during_a_newer_download_installs_what_is_ready() {
    let (base, install) = installed();
    stage(&install);
    let lock = fs::File::create(install.stage().join("mutation.lock")).unwrap();
    lock.lock().unwrap();
    let download = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        drop(lock);
    });
    let said = exit_with(&install, "0.1.0-beta.2", true, false, false);
    assert!(said.is_some_and(|said| said.starts_with("installed ")));
    download.join().unwrap();
    assert_eq!(program(&base), "new");
    let _ = fs::remove_dir_all(base);
}

/// Quit, or ⌘Q, in the middle of a networked game: the version that comes
/// back is the one the table knows. The exit after the game installs.
#[test]
fn a_networked_game_that_goes_on_leaves_the_update_staged() {
    use baylee_client_core::updating::games::RANKED;
    let (base, install) = installed();
    stage(&install);
    let quit = |updater: Updater| {
        let mut world = World::new();
        world.insert_resource(updater);
        world.clear_all();
    };
    let at_a_table = updater(&install, true);
    at_a_table
        .games
        .change(|kept| kept.sits(RANKED, "match", games::now()));
    at_a_table.games.wait(true);
    quit(at_a_table);
    assert_eq!(program(&base), "old");
    assert!(apply::staged(&install).is_some(), "kept for later");
    // Started again and closed at the front door, with nobody signed in.
    quit(updater(&install, true));
    assert_eq!(program(&base), "old");

    let after = updater(&install, true);
    after.games.change(|kept| kept.over(RANKED, "match"));
    after.games.wait(false);
    quit(after);
    assert_eq!(program(&base), "new");
    let _ = fs::remove_dir_all(base);
}

#[test]
fn switching_installing_off_is_what_the_exit_obeys() {
    let (base, install) = installed();
    stage(&install);
    let mut app = App::new();
    app.add_message::<UpdateRequest>()
        .insert_resource(updater(&install, true))
        .add_systems(Update, forward);
    app.world_mut()
        .write_message(UpdateRequest::Prefs(UpdatePrefs {
            check: true,
            install: false,
            parallel: true,
        }));
    app.update();
    drop(app);
    assert_eq!(program(&base), "old");
    assert!(apply::staged(&install).is_some());
    let _ = fs::remove_dir_all(base);
}

/// A fresh folder with an "installed" Linux client in it (the plan is the
/// same renames on every system; the per-system trees are
/// `baylee-update`'s tests).
fn installed() -> (PathBuf, Install) {
    static N: AtomicU32 = AtomicU32::new(0);
    let base = std::env::temp_dir().join(format!(
        "baylee-client-update-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).expect("a scratch folder");
    fs::write(base.join("baylee-runtime"), "old").expect("the old program");
    let install = Install {
        state: None,
        os: Os::Linux,
        base: base.clone(),
        program: "baylee-client".into(),
    };
    (base, install)
}

/// Puts version `beta.3` in the stage as a finished check would.
fn stage(install: &Install) {
    let new = install.stage().join(NEW);
    fs::create_dir_all(&new).expect("the stage");
    fs::write(new.join("baylee-runtime"), "new").expect("the new program");
    apply::mark_staged(
        install,
        &Staged {
            version: "0.1.0-beta.3".into(),
            tag: "v0.1.0-beta.3".into(),
            page: "https://github.com/AceVik/baylee/releases/tag/v0.1.0-beta.3".into(),
            asset: "baylee-0.1.0-beta.3-x86_64-unknown-linux-gnu.tar.gz".into(),
            size: 3,
        },
    )
    .expect("the record");
}

fn build(install: &Install, dev: bool) -> Build {
    Build {
        version: Version::parse("0.1.0-beta.2").expect("a version"),
        target: "x86_64-unknown-linux-gnu".into(),
        api: "http://127.0.0.1:9/".into(),
        keys: Vec::new(),
        dev,
        install: Ok(install.clone()),
    }
}

fn program(base: &std::path::Path) -> String {
    let install = Install {
        state: None,
        os: Os::Linux,
        base: base.to_path_buf(),
        program: "baylee-client".into(),
    };
    fs::read_to_string(launch::selected(&install).unwrap()).expect("a program")
}

#[test]
fn a_test_build_is_a_development_build() {
    assert!(!is_release_build());
}

#[test]
fn the_exit_installs_and_the_next_start_says_so_once() {
    let (base, install) = installed();
    stage(&install);
    assert_eq!(
        on_start(&build(&install, false), &mut Notes::default()).shown,
        Some(Shown::Ready {
            version: "0.1.0-beta.3".into(),
            page: "https://github.com/AceVik/baylee/releases/tag/v0.1.0-beta.3".into(),
        }),
        "a staged update is announced before any check"
    );

    let said = exit_with(&install, "0.1.0-beta.2", true, false, false).expect("something staged");
    assert!(said.starts_with("installed 0.1.0-beta.3"), "{said}");
    assert_eq!(program(&base), "new");

    let first = on_start(&build(&install, false), &mut Notes::default());
    assert_eq!(
        first.shown,
        Some(Shown::Updated {
            version: "0.1.0-beta.3".into(),
            page: Some("https://github.com/AceVik/baylee/releases/tag/v0.1.0-beta.3".into()),
        })
    );
    assert_eq!(
        on_start(&build(&install, false), &mut Notes::default()).shown,
        None,
        "only once"
    );
    assert!(
        install.stage().join("current.json").exists(),
        "the launcher retains its pointer"
    );
    assert!(
        !base.join("baylee-client.old").exists(),
        "the old one is gone"
    );
    let _ = fs::remove_dir_all(base);
}

#[test]
fn a_development_build_never_installs() {
    let (base, install) = installed();
    stage(&install);
    let said = exit_with(&install, "0.1.0-beta.2", true, true, false).expect("something staged");
    assert!(said.contains("development build"), "{said}");
    assert_eq!(program(&base), "old");
    assert!(
        matches!(
            on_start(&build(&install, true), &mut Notes::default()).shown,
            Some(Shown::Available {
                why: Why::DevBuild,
                ..
            })
        ),
        "and says so"
    );
    let _ = fs::remove_dir_all(base);
}

#[test]
fn installing_off_leaves_the_update_staged() {
    let (base, install) = installed();
    stage(&install);
    let said = exit_with(&install, "0.1.0-beta.2", false, false, false).expect("something staged");
    assert!(said.contains("off"), "{said}");
    assert_eq!(program(&base), "old");
    assert!(apply::staged(&install).is_some());
    let _ = fs::remove_dir_all(base);
}

#[test]
fn nothing_staged_is_nothing_to_do() {
    let (base, install) = installed();
    assert_eq!(
        exit_with(&install, "0.1.0-beta.2", true, false, false),
        None
    );
    assert_eq!(
        on_start(&build(&install, false), &mut Notes::default()),
        UpdateNotice::default()
    );
    assert_eq!(program(&base), "old");
    let _ = fs::remove_dir_all(base);
}

#[test]
fn an_outcome_reaches_the_notice_and_answers_a_check_the_player_asked_for() {
    let mut notice = UpdateNotice {
        asked: Some(Asked::Checking),
        ..UpdateNotice::default()
    };
    finish(&mut notice, Outcome::UpToDate);
    assert_eq!(notice.asked, Some(Asked::UpToDate));
    assert_eq!(notice.shown, None);

    notice.asked = Some(Asked::Checking);
    finish(&mut notice, Outcome::Unknown("offline".into()));
    assert_eq!(notice.asked, Some(Asked::Failed));

    notice.asked = None;
    notice.hidden = true;
    finish(
        &mut notice,
        Outcome::Available {
            version: "0.1.0-beta.3".into(),
            page: "p".into(),
            why: Manual::NotOurs("stranger".into()),
        },
    );
    assert_eq!(
        notice.shown,
        Some(Shown::Available {
            version: "0.1.0-beta.3".into(),
            page: "p".into(),
            why: Why::NotVerified,
        })
    );
    assert!(!notice.hidden, "news shows again");
    assert_eq!(notice.asked, None, "a scheduled check answers nobody");

    notice.hidden = true;
    finish(
        &mut notice,
        Outcome::Available {
            version: "0.1.0-beta.3".into(),
            page: "p".into(),
            why: Manual::NotOurs("stranger".into()),
        },
    );
    assert!(notice.hidden, "the same news stays hidden");

    notice.asked = Some(Asked::Checking);
    finish(
        &mut notice,
        Outcome::Staged {
            version: "0.1.0-beta.3".into(),
            page: "p".into(),
        },
    );
    assert_eq!(notice.asked, Some(Asked::Found));
    assert!(matches!(notice.shown, Some(Shown::Ready { .. })));
}

fn seen(writable: bool, blocked: Option<Blocked>, translocated: bool) -> Seen {
    Seen {
        writable,
        blocked,
        translocated,
    }
}

/// Where the launcher's word becomes the face's: an app that installs in
/// place offers nothing; a read-only folder names itself and offers the
/// move (both destinations only where `/Applications` is writable); a
/// translocated app that installs anyway still offers the move.
#[test]
fn the_place_follows_what_the_launcher_said() {
    let fine = place_of(Some(&seen(true, None, false)), true, || unreachable!());
    assert_eq!(fine, UpdatePlace::default());

    let read_only = Some(Blocked::ReadOnly {
        folder: "/Applications".into(),
        error: "Permission denied (os error 13)".into(),
    });
    let place = place_of(Some(&seen(false, read_only.clone(), false)), true, || false);
    assert_eq!(
        place.read_only,
        Some((
            "/Applications".into(),
            "Permission denied (os error 13)".into()
        ))
    );
    assert_eq!(place.moves, [MoveTo::Home]);
    let place = place_of(Some(&seen(false, read_only, false)), true, || true);
    assert_eq!(place.moves, [MoveTo::Home, MoveTo::System]);

    let translocated = place_of(Some(&seen(true, None, true)), true, || false);
    assert!(translocated.translocated);
    assert_eq!(translocated.moves, [MoveTo::Home]);

    let unknown = place_of(
        Some(&seen(false, Some(Blocked::Translocated), true)),
        true,
        || false,
    );
    assert!(unknown.translocated);
    assert_eq!(unknown.moves, [MoveTo::Home]);

    // A launcher that predates the reasons: still the move, no words.
    let old = place_of(Some(&seen(false, None, false)), true, || false);
    assert_eq!(old.read_only, None);
    assert_eq!(old.moves, [MoveTo::Home]);

    // Not a bundle (Linux, Windows, `cargo run`), or no launcher: no move.
    let place = place_of(Some(&seen(false, None, true)), false, || true);
    assert!(place.moves.is_empty());
    assert_eq!(place_of(None, true, || true), UpdatePlace::default());
}

/// The move copies under the original's name, so a renamed app keeps its
/// name, and says why when there is nothing to copy.
#[cfg(unix)]
#[test]
fn the_move_keeps_the_originals_name() {
    let root = std::env::temp_dir().join(format!("baylee-client-move-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let source = root.join("mount/Baylee.app");
    fs::create_dir_all(source.join("Contents/MacOS")).unwrap();
    let mover = Mover {
        trash: Box::new(FakeTrash::default()),
        source: Some(source.clone()),
        original: Some(root.join("Downloads/Baylee Beta.app")),
        home: Some(root.join("home")),
    };
    if cfg!(target_os = "macos") {
        // An unsigned bundle is refused by the signature check, and nothing
        // is left behind; the signed path is `relocate`'s own test.
        let err = mover.copy(MoveTo::Home).unwrap_err();
        assert!(err.contains("signature"), "{err}");
        assert_eq!(
            fs::read_dir(root.join("home/Applications"))
                .unwrap()
                .count(),
            0
        );
    } else {
        let to = mover.copy(MoveTo::Home).unwrap();
        assert_eq!(to, root.join("home/Applications/Baylee Beta.app"));
    }
    let nothing = Mover {
        source: None,
        ..mover
    };
    assert!(nothing.copy(MoveTo::Home).is_err());
    fs::remove_dir_all(root).unwrap();
}

/// The Trash, faked: records what it was given, or refuses.
#[derive(Clone, Default)]
struct FakeTrash {
    taken: std::sync::Arc<Mutex<Vec<PathBuf>>>,
    refuse: bool,
}

impl Trash for FakeTrash {
    fn trash(&self, item: &Path) -> std::io::Result<PathBuf> {
        if self.refuse {
            return Err(std::io::Error::other("the volume has no Trash"));
        }
        self.taken.lock().unwrap().push(item.to_path_buf());
        Ok(Path::new("/Trash").join(item.file_name().unwrap()))
    }
}

fn mover_app(trash: FakeTrash) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<bevy::picking::events::PointerClick>()
        .add_message::<AppExit>()
        .add_plugins(UpdatePlugin)
        .insert_resource(Mover {
            trash: Box::new(trash),
            source: None,
            original: None,
            home: None,
        })
        .add_systems(Update, relocate_on_request);
    app
}

/// "Move old copy to Trash" hands the old copy to the Trash and stops
/// asking; a refusal is said, and the question stays.
#[test]
fn the_old_copy_goes_to_the_trash_or_says_why_not() {
    let trash = FakeTrash::default();
    let mut app = mover_app(trash.clone());
    let moved = Some(("/new/Baylee.app".to_owned(), "/old/Baylee.app".to_owned()));
    app.world_mut().resource_mut::<UpdatePlace>().moved = moved.clone();
    app.world_mut().write_message(UpdateRequest::TrashOld);
    app.update();
    assert_eq!(
        *trash.taken.lock().unwrap(),
        [PathBuf::from("/old/Baylee.app")]
    );
    assert_eq!(app.world().resource::<UpdatePlace>().moved, None);

    let mut app = mover_app(FakeTrash {
        refuse: true,
        ..FakeTrash::default()
    });
    app.world_mut().resource_mut::<UpdatePlace>().moved = moved.clone();
    app.world_mut().write_message(UpdateRequest::TrashOld);
    app.update();
    let place = app.world().resource::<UpdatePlace>();
    assert_eq!(place.moved, moved, "still asked");
    assert_eq!(
        place.failed.as_deref(),
        Some(
            "It could not be moved to the Trash (the volume has no Trash); drag it there yourself if you like."
        )
    );
}

/// The buttons' requests reach the handler: a move that cannot copy says
/// why in the place and does not quit; keeping the old copy stops asking.
#[test]
fn a_failed_move_is_said_and_does_not_quit() {
    let mut app = mover_app(FakeTrash::default());
    app.world_mut()
        .write_message(UpdateRequest::Move(MoveTo::Home));
    app.update();
    let failed = app.world().resource::<UpdatePlace>().failed.clone();
    assert_eq!(
        failed.as_deref(),
        Some("Baylee could not be moved: Baylee is not running from an app bundle")
    );
    let exits = app.world().resource::<Messages<AppExit>>();
    assert!(exits.is_empty(), "a failed move never quits");

    app.world_mut().resource_mut::<UpdatePlace>().moved =
        Some(("/new/Baylee.app".into(), "/old/Baylee.app".into()));
    app.world_mut().write_message(UpdateRequest::KeepOld);
    app.update();
    let place = app.world().resource::<UpdatePlace>();
    assert_eq!(place.moved, None);
    assert_eq!(place.failed, None);
}

#[test]
fn every_reason_is_worded() {
    for (manual, why) in [
        (Manual::Off, Why::Off),
        (Manual::DevBuild, Why::DevBuild),
        (Manual::NotWritable("ro".into()), Why::Folder),
        (Manual::Unplaceable(Unplaceable::Translocated), Why::MoveApp),
        (Manual::Unplaceable(Unplaceable::NotABundle), Why::Other),
        (Manual::Unsigned, Why::NotVerified),
        (Manual::NotOurs("x".into()), Why::NotVerified),
        (Manual::NoArchive, Why::Other),
        (Manual::FailedBefore("x".into()), Why::Other),
        (Manual::Download("x".into()), Why::Other),
        (
            Manual::NoSpace {
                need: 100,
                free: 10,
            },
            Why::Other,
        ),
        (Manual::Interrupted(Interrupt::Cancelled), Why::Cancelled),
        (
            Manual::Interrupted(Interrupt::Paused {
                received: 5,
                total: 10,
            }),
            Why::Other,
        ),
    ] {
        assert_eq!(why_of(&manual), why, "{manual:?}");
    }
}

/// A check that downloads, report by report: found shows the card with an
/// empty bar, readings move only the progress, and a card the player hid
/// stays hidden through the download's stages and comes back once it is
/// ready.
#[test]
#[allow(clippy::too_many_lines)] // traces the full lifecycle offered -> ready
fn a_download_reaches_the_card_report_by_report() {
    use baylee_update::progress::{Retry, Transfer};
    use baylee_update::release::Details;
    let mut notice = UpdateNotice::default();
    take(
        &mut notice,
        Report::Checking {
            at: std::time::Instant::now(),
        },
    );
    assert_eq!(
        notice,
        UpdateNotice::default(),
        "a check begun says nothing"
    );
    take(
        &mut notice,
        Report::Stage(Stage::Offered(Details {
            version: "0.1.0-beta.9".into(),
            tag: "v0.1.0-beta.9".into(),
            page: "p".into(),
            notes: Some("- Faster downloads".into()),
            published: Some("2026-11-29T18:00:00Z".into()),
            size: Some(150),
            asset: Some("baylee.tar.gz".into()),
            target: "x86_64-unknown-linux-gnu".into(),
        })),
    );
    assert_eq!(
        notice.offered.as_ref().and_then(|o| o.notes.as_deref()),
        Some("- Faster downloads")
    );
    take(
        &mut notice,
        Report::Stage(Stage::Found {
            version: "0.1.0-beta.9".into(),
            page: "p".into(),
            size: 150,
        }),
    );
    assert!(matches!(
        notice.shown,
        Some(Shown::Fetching {
            stage: Fetch::Downloading,
            ..
        })
    ));
    assert_eq!(
        notice.progress.map(|p| (p.received, p.total)),
        Some((0, 150))
    );
    notice.hidden = true;
    let shown = notice.shown.clone();
    take(
        &mut notice,
        Report::Stage(Stage::Downloading(Transfer {
            received: 60,
            total: 150,
            rate: Some(30),
            left: Some(3),
            average: Some(30),
            peak: Some(40),
            elapsed_ms: 2_000,
            streams: 4,
            reused_bytes: 10,
            retries: 0,
        })),
    );
    assert_eq!(notice.shown, shown, "a reading is not a new card");
    assert_eq!(
        notice.progress,
        Some(Progress {
            received: 60,
            total: 150,
            rate: Some(30),
            left: Some(3),
            average: Some(30),
            peak: Some(40),
            elapsed_ms: 2_000,
            streams: 4,
            reused: 10,
            retries: 0,
        })
    );
    assert_eq!(notice.speeds.len(), 1);
    take(
        &mut notice,
        Report::Stage(Stage::Retrying(Retry {
            attempt: 2,
            of: 6,
            wait_secs: 2,
            why: "HTTP 503".into(),
        })),
    );
    assert!(notice.retry.is_some());
    // Bytes advancing clears the retry banner.
    take(
        &mut notice,
        Report::Stage(Stage::Downloading(Transfer {
            received: 90,
            total: 150,
            rate: Some(30),
            left: Some(2),
            elapsed_ms: 3_000,
            ..Transfer::default()
        })),
    );
    assert!(notice.retry.is_none());
    assert_eq!(notice.speeds.len(), 2);
    take(&mut notice, Report::Stage(Stage::Verifying));
    take(&mut notice, Report::Stage(Stage::Unpacking));
    assert!(matches!(
        notice.shown,
        Some(Shown::Fetching {
            stage: Fetch::Unpacking,
            ..
        })
    ));
    assert!(notice.hidden, "a stage is not news");
    assert!(
        notice.progress.is_some(),
        "kept while it verifies and unpacks"
    );
    take(
        &mut notice,
        Report::Done(Outcome::Staged {
            version: "0.1.0-beta.9".into(),
            page: "p".into(),
        }),
    );
    assert!(matches!(notice.shown, Some(Shown::Ready { .. })));
    assert!(!notice.hidden, "ready is news");
    assert_eq!(notice.progress, None);
    assert!(notice.last.is_some(), "kept for details panel");
    assert!(notice.checked.is_some(), "last checked recorded");
}

/// A download that fails is said as one, and the next check retries it
/// quietly for a player who hid the failure.
#[test]
fn a_failed_download_is_said_and_retried_quietly() {
    let mut failed = UpdateNotice::default();
    take(
        &mut failed,
        Report::Done(Outcome::Available {
            version: "0.1.0-beta.9".into(),
            page: "p".into(),
            why: Manual::Download("connection reset".into()),
        }),
    );
    assert_eq!(
        failed.shown,
        Some(Shown::Failed {
            version: "0.1.0-beta.9".into(),
            page: "p".into(),
            reason: "connection reset".into(),
            fault: Fault::Network,
        })
    );
    // The next check retries it: the same version downloading again is
    // not news to a player who hid the failure.
    failed.hidden = true;
    take(
        &mut failed,
        Report::Stage(Stage::Found {
            version: "0.1.0-beta.9".into(),
            page: "p".into(),
            size: 150,
        }),
    );
    assert!(failed.hidden);
}

/// "Remind me later" (`UpdateRequest::Defer`) leaves a staged update in
/// place and skips installing it on this exit.
#[test]
fn deferring_skips_install_on_exit_and_keeps_staged() {
    let (base, install) = installed();
    stage(&install);
    let mut app = App::new();
    app.add_message::<UpdateRequest>()
        .insert_resource(updater(&install, true))
        .add_systems(Update, forward);
    app.world_mut().write_message(UpdateRequest::Defer);
    app.update();
    drop(app);
    assert_eq!(program(&base), "old");
    assert!(apply::staged(&install).is_some());
    let _ = fs::remove_dir_all(base);
}

/// Paused, cancelled and out-of-space outcomes map to their face states.
#[test]
fn paused_cancelled_and_no_space_outcomes_reach_the_notice() {
    let mut notice = UpdateNotice::default();
    take(
        &mut notice,
        Report::Done(Outcome::Paused {
            version: "0.2.5".into(),
            page: "p".into(),
            received: 40,
            total: 100,
        }),
    );
    assert_eq!(
        notice.shown,
        Some(Shown::Fetching {
            version: "0.2.5".into(),
            page: "p".into(),
            stage: Fetch::Paused,
        })
    );
    assert_eq!(
        notice.progress.map(|p| (p.received, p.total)),
        Some((40, 100))
    );
    assert!(notice.checked.is_some());

    take(
        &mut notice,
        Report::Done(Outcome::Cancelled {
            version: "0.2.5".into(),
            page: "p".into(),
        }),
    );
    assert_eq!(
        notice.shown,
        Some(Shown::Available {
            version: "0.2.5".into(),
            page: "p".into(),
            why: Why::Cancelled,
        })
    );

    take(
        &mut notice,
        Report::Done(Outcome::Available {
            version: "0.2.5".into(),
            page: "p".into(),
            why: Manual::NoSpace {
                need: 420,
                free: 180,
            },
        }),
    );
    assert!(matches!(
        notice.shown,
        Some(Shown::Failed {
            fault: Fault::Disk {
                need: 420,
                free: 180
            },
            ..
        })
    ));
}

/// A host whose answers are late, on a line that went away just now.
struct Late(std::sync::Arc<AtomicBool>);

impl crate::host::DuelHost for Late {
    fn seat(&self) -> baylee_core::ids::PlayerId {
        baylee_core::ids::PlayerId::new(0)
    }
    fn poll(&mut self) -> Vec<crate::host::HostMessage> {
        Vec::new()
    }
    fn submit(&mut self, _: baylee_engine::choice::PlayerAction) {}
    fn ready(&mut self) {}
    fn measure(&mut self, on: bool) {
        self.0.store(on, Ordering::Relaxed);
    }
}

/// The table's line is measured while an update is downloaded beside the game,
/// and at no other time.
#[test]
fn the_line_is_measured_for_a_download_only() {
    let (base, install) = installed();
    let measured = std::sync::Arc::new(AtomicBool::new(false));
    let mut app = App::new();
    app.add_plugins((bevy::time::TimePlugin, bevy::state::app::StatesPlugin))
        .insert_state(crate::DuelPhase::Playing)
        .insert_resource(crate::InstalledHost(Box::new(Late(measured.clone()))))
        .insert_resource(updater(&install, false))
        .init_resource::<UpdateNotice>()
        .add_systems(Update, mind_the_game);
    let fetching = |stage| Shown::Fetching {
        version: "0.1.0-beta.3".into(),
        page: String::new(),
        stage,
    };
    for (shown, expected) in [
        (None, false),
        (Some(fetching(Fetch::Downloading)), true),
        (Some(fetching(Fetch::Paused)), false),
        (Some(fetching(Fetch::Downloading)), true),
        (Some(fetching(Fetch::Unpacking)), false),
    ] {
        let mut notice = app.world_mut().resource_mut::<UpdateNotice>();
        notice.shown = shown.clone();
        app.update();
        assert_eq!(measured.load(Ordering::Relaxed), expected, "{shown:?}");
    }
    let _ = fs::remove_dir_all(base);
}

/// "Comes by itself" is true of an installation that can be replaced, with the
/// switch on, and never of a development build.
#[test]
fn an_update_is_promised_only_where_it_installs_itself() {
    let (base, install) = installed();
    assert!(updater(&install, true).installs());
    assert!(!updater(&install, false).installs());
    let mut development = updater(&install, true);
    development.dev = true;
    assert!(!development.installs());
    let mut unplaceable = updater(&install, true);
    unplaceable.install = None;
    assert!(!unplaceable.installs());
    let _ = fs::remove_dir_all(base);
}

/// Gentle during a game, still while its connection suffers and for a few
/// seconds after, and free again the moment it is over.
#[test]
fn a_download_minds_the_game_and_its_connection() {
    let mut suffered = None;
    let mut at =
        |playing, late, secs| manners(playing, late, Duration::from_secs(secs), &mut suffered);
    assert_eq!(at(false, Some(0), 0), Manners::Free);
    assert_eq!(
        at(true, None, 1),
        Manners::Hold,
        "the line is measured first"
    );
    assert_eq!(at(true, Some(LATE_MS), 2), Manners::Quiet);
    assert_eq!(at(true, Some(LATE_MS + 1), 3), Manners::Yield);
    assert_eq!(at(true, Some(0), 7), Manners::Yield, "not well for long");
    assert_eq!(at(true, Some(0), 8), Manners::Quiet);
    assert_eq!(at(true, Some(900), 9), Manners::Yield);
    assert_eq!(at(false, Some(900), 10), Manners::Free);
    assert_eq!(at(true, Some(0), 11), Manners::Quiet, "another game");
}

/// Each time the download comes back and is in the way at once, it stays away
/// for longer; a line that was well for a while has its first patience back.
#[test]
fn a_download_that_is_in_the_way_again_stays_away_for_longer() {
    let mut suffered = None;
    let mut at = |late, secs| manners(true, Some(late), Duration::from_secs(secs), &mut suffered);
    let mut now = 10;
    for alone in [5, 10, 20, 40, 80, 120, 120] {
        assert_eq!(at(900, now), Manners::Yield);
        assert_eq!(at(900, now + 1), Manners::Yield, "still the same trouble");
        assert_eq!(at(0, now + alone), Manners::Yield, "{alone} s");
        assert_eq!(at(0, now + alone + 1), Manners::Quiet, "{alone} s");
        now += alone + 3;
    }
    now += 60;
    assert_eq!(at(900, now), Manners::Yield);
    assert_eq!(at(0, now + 5), Manners::Quiet, "well for a minute");
}

/// A client that is started again is the one it was.
#[test]
fn a_restart_keeps_a_staging_client_on_staging() {
    let of = |here, resume| again_with(here, resume);
    assert!(of(Deployment::Live, false).is_empty());
    assert_eq!(of(Deployment::Live, true), ["--resume"]);
    for resume in [false, true] {
        let args = of(Deployment::Staging, resume);
        assert!(baylee_update::staging::asked(&args), "{args:?}");
        assert_eq!(args.len(), 1 + usize::from(resume));
    }
}

/// Releases are live's: nothing ever asks for one in a staging client, whatever its
/// player's switches say.
#[test]
fn a_staging_client_has_nothing_that_looks_for_updates() {
    let (base, install) = installed();
    let started = |here| {
        let prefs = UpdatePrefs {
            check: false,
            install: false,
            parallel: false,
        };
        let build = build(&install, false);
        start(here, &build, prefs, &mut Notes::default()).is_some()
    };
    assert!(started(Deployment::Live));
    assert!(!started(Deployment::Staging));
    let _ = fs::remove_dir_all(base);
}
