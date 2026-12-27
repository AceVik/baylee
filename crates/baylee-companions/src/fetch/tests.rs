use super::*;
use crate::parts::PACKAGE_PROGRAMS;
use crate::testkit::{Answer, Release, Server, key};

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
            .filter(|name| name != ".writing")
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
    let signature = place.release.path(&Names::of(VERSION).signature);

    let other = ed25519_dalek::SigningKey::from_bytes(&[9; 32]);
    let forged = baylee_package::sign(&other, &place.release.manifest);
    place
        .server
        .put(&signature, Answer::Whole(forged.into_bytes()));
    assert!(why(place.fetch()).contains("no pinned key"));

    // An older release's files under this version's names.
    let old = Release::pack("0.5.3", COMMIT, Path::new("/nowhere"), &key());
    place.server.put(&manifest, Answer::Whole(old.manifest));
    place.server.put(&signature, Answer::Whole(old.signature));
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

#[test]
fn half_an_archive_and_an_endless_one_leave_nothing_behind() {
    let place = place();
    let archive = place.archive();
    place
        .server
        .put(&archive, Answer::Half(place.release.archive.clone()));
    assert!(why(place.fetch()).contains("cut short"));
    assert_eq!(place.left(), Vec::<String>::new());

    place.server.put(&archive, Answer::Endless);
    assert!(why(place.fetch()).contains("does not end"));
    assert_eq!(place.left(), Vec::<String>::new());

    let manifest = place.release.path(&Names::of(VERSION).manifest);
    place.server.put(&manifest, Answer::Endless);
    assert!(why(place.fetch()).contains("does not end"));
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
        place.source.signed(&place.store, "0.5.5"),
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
    place.store.sweep(|_, _| false);
    assert_eq!(place.left().len(), 1, "it is run");
    drop(held);
    place.store.sweep(|version, commit| {
        assert_eq!(version, VERSION);
        COMMIT.starts_with(commit)
    });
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
