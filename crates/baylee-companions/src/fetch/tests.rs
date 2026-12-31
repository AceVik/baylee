use super::*;
use crate::parts::PACKAGE_PROGRAMS;
use crate::testkit::{Answer, Release, Server, key};
use baylee_update::check::Checker;
use baylee_update::download::Tuning;

const VERSION: &str = "0.5.4-beta.o1";
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

struct Place {
    state: tempfile::TempDir,
    server: Server,
    source: Source,
    store: Store,
    release: Release,
}

fn place() -> Place {
    let state = tempfile::tempdir().unwrap();
    let server = Server::start();
    let source = Source::test(&server.base, key().verifying_key());
    let store = Store::open(state.path(), source.keys().to_vec()).unwrap();
    let release = Release::pack(VERSION, COMMIT, Path::new("/nowhere"), &key());
    release.publish(&server);
    Place {
        state,
        server,
        source,
        store,
        release,
    }
}

impl Place {
    fn fetch(&self) -> Result<Held, Failed> {
        let signed = self.source.signed(&self.store, VERSION)?;
        self.source.package(&self.store, &signed)
    }

    fn archive(&self) -> String {
        self.release.path(&Names::of(VERSION).archive)
    }

    /// Removes every package nobody runs. A program another test starts at
    /// this moment holds this process's locks until it is itself, so once may
    /// not be enough.
    fn sweep_all(&self) {
        for _ in 0..100 {
            self.store.sweep(|_, _| false);
            if self.left().is_empty() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }

    /// What lies in the store but its own lock.
    fn left(&self) -> Vec<String> {
        std::fs::read_dir(self.state.path().join("packages"))
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .filter(|name| name != ".writing" && !name.starts_with(".refused-"))
            .collect()
    }
}

fn why<T>(got: Result<T, Failed>) -> String {
    got.err().expect("a refusal").to_string()
}

#[test]
fn a_package_is_fetched_once_and_checked_each_time() {
    let place = place();
    let held = place.fetch().unwrap();
    assert_eq!(held.manifest.commit, COMMIT);
    assert_eq!(place.left(), [format!("{VERSION}-0123456789ab")]);
    for name in PACKAGE_PROGRAMS {
        assert!(held.program(name).is_file(), "{name}");
    }
    assert!(!held.program("baylee-realm").exists());

    let asked = place.server.asked().len();
    place.fetch().unwrap();
    assert_eq!(place.server.asked().len(), asked + 2, "no second archive");

    std::fs::write(held.program("baylee-agent"), "changed").unwrap();
    assert!(place.store.held(VERSION).is_none());
    // And fetched again, over the changed one.
    drop(held);
    place.fetch().unwrap();
    assert!(place.store.held(VERSION).is_some());
}

#[test]
fn nothing_but_what_was_signed_for_this_version_is_taken() {
    let place = place();
    let manifest = place.release.path(&Names::of(VERSION).manifest);
    let signature_at = place.release.path(&Names::of(VERSION).signature);

    let other = ed25519_dalek::SigningKey::from_bytes(&[9; 32]);
    let forged = baylee_package::sign(&other, &place.release.manifest);
    place
        .server
        .put(&signature_at, Answer::Whole(forged.into_bytes()));
    assert!(why(place.fetch()).contains("no pinned key"));
    let damaged = baylee_package::sign(&key(), b"another manifest");
    for signature in [Answer::Whole(damaged.into_bytes()), Answer::Missing] {
        place.server.put(&signature_at, signature);
        assert!(why(place.fetch()).contains("damaged or not all there yet"));
    }

    // An older release's files under this version's names.
    let old = Release::pack("0.5.3", COMMIT, Path::new("/nowhere"), &key());
    place.server.put(&manifest, Answer::Whole(old.manifest));
    place
        .server
        .put(&signature_at, Answer::Whole(old.signature));
    assert!(why(place.fetch()).contains("manifest's tag"));

    // Another archive of the right length.
    place.release.publish(&place.server);
    let mut bent = place.release.archive.clone();
    let middle = bent.len() / 2;
    bent[middle] ^= 1;
    place.server.put(&place.archive(), Answer::Whole(bent));
    assert!(why(place.fetch()).contains("not the one the manifest names"));
    assert_eq!(place.left(), Vec::<String>::new());
    // Nobody asked for an archive before its manifest was checked.
    let asked = place.server.asked();
    assert_eq!(asked.iter().filter(|p| **p == place.archive()).count(), 1);
}

/// The gateway may be started again in the middle: the store is opened anew
/// each time here, as it is then.
#[test]
fn half_an_archive_is_gone_on_with_and_never_begun_anew() {
    let mut place = place();
    let archive = place.archive();
    let whole = place.release.archive.clone();
    let again = |place: &mut Place| {
        place.store = Store::open(place.state.path(), place.source.keys().to_vec()).unwrap();
    };
    place.server.put(&archive, Answer::Half(whole.clone()));
    for _ in 0..2 {
        assert!(why(place.fetch()).contains("cut short"));
        again(&mut place);
    }
    place.server.put(&archive, Answer::Whole(whole.clone()));
    place.fetch().unwrap();
    assert_eq!(place.left(), [format!("{VERSION}-0123456789ab")]);
    let (asked, from) = (place.server.asked(), place.server.from());
    let of_it: Vec<_> = asked
        .iter()
        .zip(from)
        .filter(|(path, _)| **path == archive)
        .map(|(_, from)| from)
        .collect();
    let half = whole.len() / 2;
    assert_eq!(of_it, [0, half, half + (whole.len() - half) / 2]);
}

#[test]
fn a_half_that_does_not_fit_is_fetched_anew() {
    let place = place();
    let archive = place.archive();
    let whole = place.release.archive.clone();
    // Whoever answers sends it whole all the same.
    place.server.put(&archive, Answer::Half(whole.clone()));
    assert!(why(place.fetch()).contains("cut short"));
    place.server.put(&archive, Answer::Unranged(whole.clone()));
    drop(place.fetch().unwrap());
    place.sweep_all();

    // Another half: that proves nothing about what is published.
    let mut bent = whole.clone();
    bent[3] ^= 1;
    place.server.put(&archive, Answer::Half(bent));
    assert!(why(place.fetch()).contains("cut short"));
    place.server.put(&archive, Answer::Whole(whole));
    assert!(why(place.fetch()).contains("fetched anew"));
    place.fetch().unwrap();
}

/// A source that gives halves of different pieces in turn costs two downloads,
/// and no more, also of a gateway that is started again in between.
#[test]
fn halves_that_never_fit_are_given_up() {
    let mut place = place();
    let archive = place.archive();
    let whole = place.release.archive.clone();
    let mut bent = whole.clone();
    bent[3] ^= 1;
    for round in 0..2 {
        place.server.put(&archive, Answer::Half(bent.clone()));
        assert!(why(place.fetch()).contains("cut short"), "round {round}");
        place.store = Store::open(place.state.path(), place.source.keys().to_vec()).unwrap();
        place.server.put(&archive, Answer::Whole(whole.clone()));
        let said = why(place.fetch());
        assert_eq!(said.contains("fetched anew"), round == 0, "{said}");
    }
    let signed = place.source.signed(&place.store, VERSION).unwrap();
    assert!(place.store.refused(&signed));
    // Only the note is left, and no doubt beside it.
    let noted: Vec<_> = std::fs::read_dir(place.state.path().join("packages"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.starts_with(".doubted-") || name.starts_with(".part-"))
        .collect();
    assert_eq!(noted, Vec::<String>::new());
}

/// Nor is one longer than was signed fetched for ever.
#[test]
fn an_archive_that_never_ends_is_given_up() {
    let place = place();
    let mut long = place.release.archive.clone();
    long.push(0);
    place.server.put(&place.archive(), Answer::Whole(long));
    assert!(why(place.fetch()).contains("does not end"));
    assert!(why(place.fetch()).contains("was refused"));
    let signed = place.source.signed(&place.store, VERSION).unwrap();
    assert!(place.store.refused(&signed));
}

/// Two manifests may say the same in other bytes. The signature of one does
/// not fit the other, so the package that is here keeps its own.
#[test]
fn a_manifest_of_the_same_words_and_other_bytes_is_another() {
    let place = place();
    drop(place.fetch().unwrap());
    let names = Names::of(VERSION);
    let mut other = place.release.manifest.clone();
    other.push(b'\n');
    let signature = baylee_package::sign(&key(), &other).into_bytes();
    let put = |name: &str, bytes| {
        place
            .server
            .put(&place.release.path(name), Answer::Whole(bytes));
    };
    put(&names.manifest, other);
    put(&names.signature, signature);
    drop(place.fetch().unwrap());
    assert!(place.store.held(VERSION).is_some(), "it is still whole");
}

/// Nor is one that was refused asked for again by a gateway started again.
#[test]
fn a_refused_archive_stays_refused_for_a_day() {
    let place = place();
    let mut bent = place.release.archive.clone();
    bent[3] ^= 1;
    place.server.put(&place.archive(), Answer::Whole(bent));
    assert!(matches!(place.fetch(), Err(Failed::Refused(_))));
    let store = Store::open(place.state.path(), place.source.keys().to_vec()).unwrap();
    let signed = place.source.signed(&store, VERSION).unwrap();
    assert!(store.refused(&signed));
    let note = std::fs::read_dir(place.state.path().join("packages"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.display().to_string().contains(".refused-"))
        .unwrap();
    let old = std::time::SystemTime::now() - Duration::from_hours(25);
    std::fs::File::options()
        .write(true)
        .open(note)
        .unwrap()
        .set_modified(old)
        .unwrap();
    assert!(!store.refused(&signed));
}

#[test]
fn an_answer_that_does_not_end_is_given_up() {
    let place = place();
    place.server.put(&place.archive(), Answer::Endless);
    assert!(why(place.fetch()).contains("does not end"));
    let manifest = place.release.path(&Names::of(VERSION).manifest);
    place.server.put(&manifest, Answer::Endless);
    assert!(why(place.fetch()).contains("does not end"));
    // Nor does one that only drips keep the next look from coming.
    place.server.put(&manifest, Answer::Drips);
    let began = Instant::now();
    assert!(why(place.fetch()).contains("timeout"));
    place.server.put("/releases", Answer::Drips);
    let mut checker = Checker::new(place.source.releases.clone(), VERSION);
    checker.tune(Tuning {
        list_within: Duration::from_secs(1),
        ..Tuning::default()
    });
    assert!(checker.releases().is_err());
    assert!(began.elapsed() < Duration::from_secs(10));
}

#[test]
fn a_redirect_leads_only_to_where_packages_are() {
    let place = place();
    let archive = place.archive();
    let whole = Answer::Whole(place.release.archive.clone());
    place.server.put("/elsewhere", whole);
    let to = format!("{}/elsewhere", place.server.base);
    place.server.put(&archive, Answer::Redirect(to));
    place.fetch().unwrap();

    for to in ["http://127.0.0.2/x", "https://127.0.0.1/x", "file:///etc/x"] {
        assert!(place.source.may_ask(to).is_err(), "{to}");
    }
    let real = Source::release();
    real.may_ask("https://release-assets.githubusercontent.com/a?sig=b")
        .unwrap();
    for to in [
        "http://github.com/a",
        "https://github.com.example.org/a",
        "https://github.com@example.org/a",
        "https://github.com:8443/a",
        "https://127.0.0.1/a",
        "/a",
    ] {
        assert!(real.may_ask(to).is_err(), "{to}");
    }
    let circle = format!("{}{archive}", place.server.base);
    place.server.put(&archive, Answer::Redirect(circle));
    let signed = place.source.signed(&place.store, VERSION).unwrap();
    std::fs::remove_dir_all(place.state.path().join("packages")).unwrap();
    std::fs::create_dir(place.state.path().join("packages")).unwrap();
    assert!(why(place.source.package(&place.store, &signed)).contains("too many"));
}

#[test]
fn an_unpublished_version_is_not_there() {
    let place = place();
    assert!(matches!(
        place.source.signed(&place.store, "0.6.0"),
        Err(Failed::NotThere)
    ));
}

#[test]
fn two_gateways_at_once_fetch_one_archive() {
    let place = place();
    std::thread::scope(|threads| {
        for _ in 0..4 {
            threads.spawn(|| place.fetch().unwrap());
        }
    });
    let archive = place.archive();
    let asked = place.server.asked();
    assert_eq!(asked.iter().filter(|p| **p == archive).count(), 1);
}

/// An installed package's programs lie beside the gateway: they are copied,
/// and one that was changed is refused.
#[test]
fn an_installed_package_needs_no_download() {
    let place = place();
    let beside = tempfile::tempdir().unwrap();
    let held = place.fetch().unwrap();
    for name in PACKAGE_PROGRAMS {
        std::fs::copy(held.program(name), beside.path().join(name)).unwrap();
    }
    drop(held);
    place.sweep_all();
    assert_eq!(place.left(), Vec::<String>::new());

    let signed = place.source.signed(&place.store, VERSION).unwrap();
    let writing = place.store.writing().unwrap();
    writing.copy(&signed, beside.path()).unwrap();
    place.sweep_all();
    std::fs::write(beside.path().join("baylee-agent"), "mine").unwrap();
    assert_eq!(
        writing.copy(&signed, beside.path()).unwrap_err(),
        Refused::ProgramDigest("baylee-agent".into())
    );
    assert_eq!(place.left(), Vec::<String>::new());
}

#[test]
fn a_package_somebody_runs_or_names_is_not_removed() {
    let place = place();
    let held = place.fetch().unwrap();
    assert!(!place.store.sweep(|_, _| false));
    assert_eq!(place.left().len(), 1, "it is run");
    drop(held);
    assert!(place.store.sweep(|version, commit| {
        assert_eq!(version, VERSION);
        COMMIT.starts_with(commit)
    }));
    assert_eq!(place.left().len(), 1, "it is named");
    place.sweep_all();
    assert_eq!(place.left(), Vec::<String>::new());
}

#[test]
fn a_machine_no_package_fits_hears_what_to_do() {
    let fits = Source::release().fits();
    if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        assert_eq!(fits, Ok(()));
    } else {
        assert!(fits.unwrap_err().contains("cargo build-servers"));
    }
}
