//! What is fetched while the gateway serves: the package of the version that
//! runs, and a newer release.

use crate::assemble::{beside, runs, schema_of};
use crate::fetch::{Failed, Source};
use crate::launch::NEEDS_A_PROGRAM;
use crate::parts::PACKAGE_PROGRAMS;
use crate::record::Record;
use crate::store::{Held, Signed, Store};
use crate::supervisor::{Pace, Setup, given_up};
use crate::wire::{Choice, Mode, Trouble};
use baylee_package::Refused;
use baylee_update::check::{CheckError, Checker};
use baylee_update::release::Release;
use baylee_update::version::{is_offered, of_tag};
use ed25519_dalek::VerifyingKey;
use semver::Version;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::{mpsc, watch};

/// What came of an errand.
#[derive(Debug)]
pub(crate) enum News {
    /// The running version's package is in the store, or was not needed.
    Own,
    /// There is none, and why: one sentence.
    NoOwn {
        /// Why.
        why: String,
        /// The next try may well bring it.
        comes: bool,
    },
    /// A look, or a step after it.
    Looked {
        /// A newer release that is out.
        available: Option<String>,
        /// It is being fetched.
        fetching: bool,
        /// What came of it.
        result: String,
        /// Why the newer release is not taken, where that has a name.
        trouble: Option<Trouble>,
        /// It could not be fetched or started, or did not come up here.
        failed: bool,
    },
    /// What GitHub said of the release an administrator goes back to.
    Back {
        /// The order.
        id: String,
        /// That release.
        to: Version,
        /// Its package, where it is not the program the operator started; or
        /// why nobody goes back to it.
        came: Result<Option<Box<Held>>, crate::order::Refused>,
    },
    /// A newer release is here, checked, and runs on this machine.
    Ready {
        /// Its package.
        held: Arc<Held>,
        /// The change to the database that leaves no way back, if one does.
        bars: Option<String>,
    },
}

/// What the errands have to know of what runs.
#[derive(Clone, Debug)]
pub(crate) struct Now {
    /// The version.
    pub(crate) version: Version,
    /// It is a package's, unchanged.
    pub(crate) package: bool,
    /// Its program.
    pub(crate) gateway: PathBuf,
}

/// The errands' common ground.
#[derive(Clone, Debug)]
pub(crate) struct Errands {
    pub(crate) setup: Arc<Setup>,
    pub(crate) store: Store,
    pub(crate) state: PathBuf,
    pub(crate) news: mpsc::Sender<News>,
    /// Ends the pause between two looks.
    pub(crate) wake: Arc<tokio::sync::Notify>,
}

/// Runs what blocks on a thread of its own.
async fn blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(work)
        .await
        .expect("an errand does not panic")
}

/// The package of a version, from the store, from the programs beside the
/// gateway where they are the signed ones, or from GitHub. `None`: nothing of
/// it is needed (`archive` said so). An archive that was refused is not
/// downloaded a second time, not even by a gateway started again.
fn obtain(
    source: &Source,
    store: &Store,
    version: &str,
    from: Option<&Path>,
    archive: impl Fn(&str) -> bool,
) -> Result<Option<Held>, Failed> {
    if let Some(held) = store.held(version) {
        return Ok(Some(held));
    }
    let signed = source.signed(store, version)?;
    let same = |dir: &Path| {
        PACKAGE_PROGRAMS.iter().all(|name| {
            let want = signed.manifest.programs.iter().find(|p| p.name == *name);
            let had = baylee_package::file_id(&dir.join(name)).ok();
            want.zip(had)
                .is_some_and(|(want, (sha, _))| want.sha256 == sha)
        })
    };
    if let Some(dir) = from.filter(|dir| same(dir)) {
        let writing = store.writing().map_err(|e| Failed::Disk(e.to_string()))?;
        if let Ok(held) = writing.copy(&signed, dir) {
            return Ok(Some(held));
        }
    }
    if !archive(&signed.manifest.commit) {
        return Ok(None);
    }
    whole(source, store, &signed).map(Some)
}

/// The package of a checked manifest, unless its archive was refused lately.
fn whole(source: &Source, store: &Store, signed: &Signed) -> Result<Held, Failed> {
    if store.refused(signed) {
        return Err(Failed::Before);
    }
    source.package(store, signed)
}

impl Errands {
    /// Fetches the package of `version`, the one that was started, and tries
    /// again until it is there.
    pub(crate) async fn own(self) {
        let mut wait = self.setup.pace.retry;
        loop {
            let (setup, store) = (self.setup.clone(), self.store.clone());
            let got = blocking(move || {
                obtain(
                    &setup.source,
                    &store,
                    &setup.version.to_string(),
                    Some(&setup.beside),
                    |commit| setup.wants(commit),
                )
                .map(drop)
            })
            .await;
            let news = match &got {
                Ok(()) => News::Own,
                Err(why) => News::NoOwn {
                    why: why.to_string(),
                    comes: why.passes(),
                },
            };
            if self.news.send(news).await.is_err() || got.is_ok() {
                return;
            }
            tokio::time::sleep(wait).await;
            wait = (wait * 2).min(self.setup.pace.retry_most);
        }
    }

    /// Looks for a newer release, again and again, and fetches it where one
    /// is to be installed.
    pub(crate) async fn look(self, mut now: watch::Receiver<Now>) {
        let setup = self.setup.clone();
        let pace = &setup.pace;
        let mut checker = Checker::new(setup.source.releases.clone(), &setup.version.to_string());
        let mut retry = pace.retry;
        let mut brought: Option<Version> = None;
        let launcher = setup.launcher_keys();
        loop {
            let choice = Choice::read(&self.state);
            let mode = setup.mode(&choice);
            if mode == Mode::Off {
                self.pause(pace.look, &choice, &mut now).await;
                continue;
            }
            let here = now.borrow_and_update().clone();
            let (back, releases) = blocking(move || {
                let releases = checker.releases();
                (checker, releases)
            })
            .await;
            checker = back;
            let releases = match releases {
                Ok(releases) => releases,
                Err(why) => {
                    // A spent limit says itself for how long.
                    let wait = match &why {
                        CheckError::RateLimited(secs) => Duration::from_secs(*secs).max(retry),
                        _ => retry,
                    };
                    // One that was given up here stays so while nobody answers.
                    let bad = given_up(&setup, &Record::read(&self.state)).is_some();
                    let said = format!("GitHub could not be asked: {why}");
                    self.tell(None, false, said, bad).await;
                    retry = (retry * 2).min(pace.look);
                    self.pause(wait, &choice, &mut now).await;
                    continue;
                }
            };
            let Some(newer) = newest(&releases, &here.version) else {
                self.say(None, false, "this is the newest release".into())
                    .await;
                retry = pace.retry;
                self.pause(pace.jittered(), &choice, &mut now).await;
                continue;
            };
            let record = Record::read(&self.state);
            let only_told = mode == Mode::Tell && record.wish != Some(newer.to_string());
            if record.is_bad(&newer.to_string()) || !here.package || only_told {
                self.only_tells(&record, &newer, here.package).await;
            } else if brought.as_ref() != Some(&newer) {
                let (source, store) = (setup.source.clone(), self.store.clone());
                let (version, keys) = (newer.to_string(), launcher.clone());
                let found =
                    blocking(move || find(&source, &store, &version, keys.as_deref())).await;
                if matches!(found, Ok(Found::There(_))) {
                    self.say(Some(&newer), true, format!("{newer} is being fetched"))
                        .await;
                }
                let (source, store) = (setup.source.clone(), self.store.clone());
                let got = match found {
                    Ok(found) => blocking(move || bring(&source, &store, found, &here)).await,
                    Err(why) => Err(why),
                };
                match got {
                    Ok(news) => {
                        brought = Some(newer);
                        let _ = self.news.send(news).await;
                    }
                    Err(Not::Startable) => {
                        let said = format!("{newer} is out; {NEEDS_A_PROGRAM}");
                        self.refuse(&newer, said, Some(Trouble::Program)).await;
                    }
                    Err(Not::Foreign(why)) => {
                        let said = format!("{newer}: {why}");
                        self.refuse(&newer, said, Some(Trouble::Unsigned)).await;
                    }
                    Err(Not::Here(why, trouble)) => {
                        self.refuse(&newer, format!("{newer}: {why}"), trouble)
                            .await;
                        self.pause(retry, &choice, &mut now).await;
                        retry = (retry * 2).min(pace.look);
                        continue;
                    }
                }
            }
            retry = pace.retry;
            self.pause(pace.jittered(), &choice, &mut now).await;
        }
    }

    /// `newer` is out, and why it is not taken here.
    async fn only_tells(&self, record: &Record, newer: &Version, package: bool) {
        let name = newer.to_string();
        let held = record.held.contains_key(&name);
        let bad = record.is_bad(&name);
        let why = if held {
            format!("it {}", record.why_bad(&name))
        } else if bad {
            format!("it {} and is not tried again", record.why_bad(&name))
        } else if package {
            "it is not installed by itself: this gateway only tells".into()
        } else {
            "this gateway is not the release's own program: build or fetch the new one".into()
        };
        let said = format!("{newer} is out; {why}");
        self.tell(Some(newer), false, said, bad && !held).await;
    }

    async fn say(&self, available: Option<&Version>, fetching: bool, result: String) {
        self.tell(available, fetching, result, false).await;
    }

    async fn tell(
        &self,
        available: Option<&Version>,
        fetching: bool,
        result: String,
        failed: bool,
    ) {
        let _ = self
            .news
            .send(News::Looked {
                available: available.map(ToString::to_string),
                fetching,
                result,
                trouble: None,
                failed,
            })
            .await;
    }

    /// `newer` is out and is not taken. What has a name is nobody's failure
    /// here: another program is needed, or it is not Baylee's.
    async fn refuse(&self, newer: &Version, result: String, trouble: Option<Trouble>) {
        let _ = self
            .news
            .send(News::Looked {
                available: Some(newer.to_string()),
                fetching: false,
                result,
                failed: trouble.is_none(),
                trouble,
            })
            .await;
    }

    /// Waits; an administrator who changes the switch or orders a look, or the
    /// news that this is a release's own program, ends it at once.
    async fn pause(&self, wait: Duration, choice: &Choice, now: &mut watch::Receiver<Now>) {
        let until = tokio::time::Instant::now() + wait;
        while tokio::time::Instant::now() < until {
            tokio::select! {
                () = tokio::time::sleep(self.setup.pace.tick) => {}
                () = self.wake.notified() => return,
                changed = now.changed() => {
                    if changed.is_err() {
                        // The supervisor is ending, and this task with it.
                        std::future::pending::<()>().await;
                    }
                    return;
                }
            }
            if Choice::read(&self.state) != *choice {
                return;
            }
        }
    }
}

/// Why a newer release is not to be had.
enum Not {
    /// A key this program knows signed it, and none the operator's own knows.
    Startable,
    /// Nobody known here signed it. It is whole, so nothing is on its way.
    Foreign(String),
    /// It is not here, is damaged, or does not run here.
    Here(String, Option<Trouble>),
}

impl From<&str> for Not {
    fn from(why: &str) -> Self {
        Self::Here(why.into(), None)
    }
}

impl From<Failed> for Not {
    fn from(why: Failed) -> Self {
        match why {
            Failed::Refused(Refused::UnknownKey) => Self::Foreign(why.to_string()),
            _ => Self::Here(why.to_string(), why.unsigned().then_some(Trouble::Unsigned)),
        }
    }
}

/// Where a newer release is to be had.
enum Found {
    /// In the store.
    Here(Box<Held>),
    /// On its release page. So much of it is checked.
    There(Box<Signed>),
}

/// Looks for `version` in the store, then at what is published of it. That is
/// two small files, read anew each time: a release that cannot be taken as it
/// is may be mended, or signed with one key more. `launcher`: the keys of the
/// program that will have to start it, where that is another. It is asked
/// before the archive is fetched.
fn find(
    source: &Source,
    store: &Store,
    version: &str,
    launcher: Option<&[VerifyingKey]>,
) -> Result<Found, Not> {
    let known = |held: &Held| launcher.is_none_or(|keys| held.signed_by(keys));
    if let Some(held) = store.held(version).filter(known) {
        return Ok(Found::Here(Box::new(held)));
    }
    let signed = source.signed(store, version)?;
    if let Some(keys) = launcher {
        signed.known_to(keys).map_err(|why| match why {
            Refused::UnknownKey => Not::Startable,
            why => Failed::Refused(why).into(),
        })?;
    }
    Ok(Found::There(Box::new(signed)))
}

/// Fetches the release, asks its programs whether they run here and its
/// gateway what it does to the database the running one works on.
fn bring(source: &Source, store: &Store, found: Found, old: &Now) -> Result<News, Not> {
    let held = match found {
        Found::Here(held) => *held,
        Found::There(signed) => whole(source, store, &signed)?,
    };
    if !runs(&held) {
        return Err("its programs do not run here: a library may be missing".into());
    }
    let was =
        schema_of(&old.gateway).ok_or("the gateway does not say what its database is like")?;
    let becomes = schema_of(&held.program("baylee-gateway"))
        .ok_or("the new gateway does not say what it does to the database")?;
    let bars = becomes
        .bars_the_way_back(&was, &old.version)
        .map(str::to_owned);
    Ok(News::Ready {
        held: Arc::new(held),
        bars,
    })
}

/// The newest release `current` is offered: a published one, by the client's
/// own rule for versions and channels. The releases of its server package and
/// its Android package have no version for a tag, and are passed over.
fn newest(releases: &[Release], current: &Version) -> Option<Version> {
    releases
        .iter()
        .filter(|release| !release.draft)
        .filter(|release| !release.prerelease || !current.pre.is_empty())
        .filter_map(|release| of_tag(&release.tag_name))
        .filter(|version| is_offered(version, current))
        .max_by(Version::cmp_precedence)
}

impl Pace {
    /// The pause between two looks, a fifth more or less: gateways started
    /// together do not ask, or restart, together.
    pub(crate) fn jittered(&self) -> Duration {
        let mut byte = [0; 1];
        let _ = getrandom::fill(&mut byte);
        self.look.mul_f64(0.8 + 0.4 * f64::from(byte[0]) / 255.0)
    }
}

/// Now, in Unix seconds.
pub(crate) fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// Whether the parts beside the gateway are all there.
pub(crate) fn siblings(setup: &Setup) -> bool {
    PACKAGE_PROGRAMS[1..]
        .iter()
        .all(|name| beside(setup, name).is_some())
}
