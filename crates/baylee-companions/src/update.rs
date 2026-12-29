//! What is fetched while the gateway serves: the package of the version that
//! runs, and a newer release.

use crate::assemble::{beside, runs, schema_of};
use crate::fetch::{Failed, Source};
use crate::parts::PACKAGE_PROGRAMS;
use crate::store::{Held, Store};
use crate::supervisor::{Pace, Setup};
use crate::wire::{Choice, Mode, read_whole, write_whole};
use baylee_update::check::{CheckError, Checker};
use baylee_update::release::Release;
use baylee_update::version::{is_offered, of_tag};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::{mpsc, watch};

/// The state directory's record of what was installed (`install.json`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Record {
    /// The installed version, once it came up. Started in place of an older
    /// program of the operator's, whose file is never written over.
    pub(crate) current: Option<String>,
    /// The one before it.
    pub(crate) previous: Option<String>,
    /// Versions that did not come up here, and are not tried again.
    pub(crate) bad: Vec<String>,
    /// The newest version that was ever started: the database may hold its
    /// changes, whatever runs now. Written before it is started.
    pub(crate) newest: Option<String>,
    /// The oldest version that can still read the database: a release after
    /// which there was no way back, installed with the administrator's yes.
    pub(crate) oldest: Option<String>,
}

impl Record {
    const FILE: &'static str = "install.json";

    pub(crate) fn read(state: &Path) -> Self {
        read_whole(&state.join(Self::FILE)).unwrap_or_default()
    }

    pub(crate) fn write(&self, state: &Path) -> std::io::Result<()> {
        write_whole(&state.join(Self::FILE), self)
    }

    /// Whether the database may know changes `version` does not, and can
    /// read it all the same. One that cannot is told nothing and refuses the
    /// database itself.
    pub(crate) fn reads_later(&self, version: &Version) -> bool {
        let newer = |than: &Option<String>| {
            than.as_deref()
                .and_then(|than| Version::parse(than).ok())
                .is_some_and(|than| than > *version)
        };
        newer(&self.newest) && !newer(&self.oldest)
    }
}

/// What came of an errand.
#[derive(Debug)]
pub(crate) enum News {
    /// The running version's package is in the store, or was not needed.
    Own,
    /// There is none, and why: one sentence.
    NoOwn(String),
    /// A look, or a step after it.
    Looked {
        /// A newer release that is out.
        available: Option<String>,
        /// It is being fetched.
        fetching: bool,
        /// What came of it.
        result: String,
        /// It is a release that is refused, or did not come up here.
        trouble: bool,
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
}

/// Runs what blocks on a thread of its own.
async fn blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(work)
        .await
        .expect("an errand does not panic")
}

/// The package of a version, from the store, from the programs beside the
/// gateway where they are the signed ones, or from GitHub. `None`: nothing of
/// it is needed (`archive` said so). A package that was refused is not
/// downloaded a second time.
fn obtain(
    source: &Source,
    store: &Store,
    version: &str,
    from: Option<&Path>,
    archive: impl Fn(&str) -> bool,
    refused: &mut Option<Vec<u8>>,
) -> Result<Option<Held>, Failed> {
    if let Some(held) = store.held(version) {
        return Ok(Some(held));
    }
    let signed = source.signed(store, version)?;
    if refused.as_ref() == Some(&signed.bytes) {
        return Err(Failed::Network(
            "the same package as before, which was refused".into(),
        ));
    }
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
    let got = source.package(store, &signed);
    if matches!(got, Err(Failed::Refused(_))) {
        *refused = Some(signed.bytes);
    }
    got.map(Some)
}

impl Errands {
    /// Fetches the package of `version`, the one that was started, and tries
    /// again until it is there.
    pub(crate) async fn own(self) {
        let mut wait = self.setup.pace.retry;
        let mut refused = None;
        loop {
            let (setup, store) = (self.setup.clone(), self.store.clone());
            let (got, back) = blocking(move || {
                let got = obtain(
                    &setup.source,
                    &store,
                    &setup.version.to_string(),
                    Some(&setup.beside),
                    |commit| setup.wants(commit),
                    &mut refused,
                );
                (got.map(drop), refused)
            })
            .await;
            refused = back;
            let news = match &got {
                Ok(()) => News::Own,
                Err(why) => News::NoOwn(why.to_string()),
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
        let mut refused = None;
        let mut brought: Option<Version> = None;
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
                    self.say(None, false, format!("GitHub could not be asked: {why}"))
                        .await;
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
            let bad = Record::read(&self.state).bad.contains(&newer.to_string());
            if bad || !here.package || mode == Mode::Tell {
                let why = if bad {
                    "it did not come up here and is not tried again"
                } else if here.package {
                    "it is not installed by itself: this gateway only tells"
                } else {
                    "this gateway is not the release's own program: build or fetch the new one"
                };
                self.tell(Some(&newer), false, format!("{newer} is out; {why}"), bad)
                    .await;
            } else if brought.as_ref() != Some(&newer) {
                self.say(Some(&newer), true, format!("{newer} is being fetched"))
                    .await;
                let (source, store) = (setup.source.clone(), self.store.clone());
                let version = newer.clone();
                let (got, back) = blocking(move || {
                    let got = bring(&source, &store, &version, &here, &mut refused);
                    (got, refused)
                })
                .await;
                refused = back;
                match got {
                    Ok(news) => {
                        brought = Some(newer);
                        let _ = self.news.send(news).await;
                    }
                    Err(why) => {
                        self.tell(Some(&newer), false, format!("{newer}: {why}"), true)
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

    async fn say(&self, available: Option<&Version>, fetching: bool, result: String) {
        self.tell(available, fetching, result, false).await;
    }

    async fn tell(
        &self,
        available: Option<&Version>,
        fetching: bool,
        result: String,
        trouble: bool,
    ) {
        let _ = self
            .news
            .send(News::Looked {
                available: available.map(ToString::to_string),
                fetching,
                result,
                trouble,
            })
            .await;
    }

    /// Waits; an administrator who changes the switch, or another gateway
    /// program that runs now, ends it at once.
    async fn pause(&self, wait: Duration, choice: &Choice, now: &mut watch::Receiver<Now>) {
        let until = tokio::time::Instant::now() + wait;
        while tokio::time::Instant::now() < until {
            tokio::select! {
                () = tokio::time::sleep(self.setup.pace.tick) => {}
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

/// Fetches `version`, asks its programs whether they run here and its
/// gateway what it does to the database the running one works on.
fn bring(
    source: &Source,
    store: &Store,
    version: &Version,
    old: &Now,
    refused: &mut Option<Vec<u8>>,
) -> Result<News, String> {
    let held = obtain(source, store, &version.to_string(), None, |_| true, refused)
        .map_err(|why| why.to_string())?
        .ok_or("nothing came")?;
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
/// own rule for versions and channels. A server package's own release and a
/// revision of the media have no version for a tag, and are passed over.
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
