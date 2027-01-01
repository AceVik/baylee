//! Asking GitHub for a newer release, and staging it.
//!
//! One request per check to the releases API, unauthenticated: 60 an hour
//! per address is GitHub's limit, and a client keeps far below it
//! ([`crate::pace`]). The answer's `ETag` is sent back as `If-None-Match`, so an
//! unchanged list costs a `304` that GitHub does not count against it. When
//! GitHub says the limit is spent (`403`/`429` with `x-ratelimit-remaining:
//! 0`, or a `retry-after`), no request is made before the time it names.
//!
//! Staging an offer ([`Checker::run`]) fetches the archive's `.sig` and
//! `.sha256` first (two short lines), then the archive for this build's
//! target into `<base>/.baylee-update/` ([`crate::download`]: resumable,
//! retried, over several connections where the server allows), checking its
//! signature and checksum as the bytes arrive where it can and in one pass
//! after it otherwise; and only once both hold does it unpack it, strip its
//! versioned top folder into `new/`, and record it as staged. An archive
//! whose signature does not verify is deleted and never unpacked.
//!
//! While it does, [`Checker::run_reporting`] says how far it has got
//! ([`Stage`]): what was offered, found, so many bytes of so many, retrying,
//! verifying, unpacking. A [`Sink`] that answers `false` has nobody
//! listening any more, and a download in progress stops there rather than
//! fetching 150 MB for a client that has quit; what arrived is kept for the
//! next start. The player may pause or cancel a download through the
//! [`Control`] the checker shares ([`Checker::control`]).

use crate::apply::{self, Install, Staged, Unplaceable};
use crate::archive::{self, Format};
use crate::download::{self, Control, Failed, Job, Manners, Tuning};
use crate::plan::NEW;
use crate::progress::Stage;
use crate::release::{self, Files, Offer, Release};
use crate::sign::{self, VerifyingKey};
use crate::staging::{self, Package, Pin};
mod channel;
use semver::Version;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The releases of this repository, newest first, ten at a time.
pub const GITHUB_RELEASES: &str = "https://api.github.com/repos/AceVik/baylee/releases?per_page=10";

/// The largest `.sig` or `.sha256` read: both are one short line.
const SMALL_FILE: u64 = 4096;

/// The largest releases answer read: ten releases with their notes and,
/// once updates come in parts, a few dozen assets each.
const RELEASES_LIMIT: u64 = 8 * 1024 * 1024;

/// The longest a spent limit is waited out: GitHub's lasts an hour, and an
/// answer that names a year is not one to believe.
const LONGEST_WAIT: Duration = Duration::from_hours(24);

/// Where a check's [`Stage`]s go, in order. It answers whether anybody
/// still listens: `false`, and a download in progress stops.
pub type Sink<'a> = &'a mut dyn FnMut(Stage) -> bool;

/// Why a download stopped when its [`Sink`] stopped listening.
const NOBODY_LISTENS: &str = "stopped: nobody is waiting for it any more";

/// What one check found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// No release is newer than this build.
    UpToDate,
    /// A newer release exists, and this platform's package has not joined it
    /// yet: nothing to offer, and a reason to look again soon.
    Preparing {
        /// Its version.
        version: String,
    },
    /// A newer release is unpacked, verified, and installs when the client
    /// closes.
    Staged {
        /// Its version.
        version: String,
        /// Its release page.
        page: String,
    },
    /// A newer release exists and will not install itself; the notice
    /// links to its page.
    Available {
        /// Its version.
        version: String,
        /// Its release page.
        page: String,
        /// Why it is a link and not an install.
        why: Manual,
    },
    /// The player paused the download; what arrived is kept, and the next
    /// check (or a resume) continues it.
    Paused {
        /// Its version.
        version: String,
        /// Its release page.
        page: String,
        /// Bytes on disk.
        received: u64,
        /// Bytes in all.
        total: u64,
    },
    /// The player cancelled the download; nothing of it is kept.
    Cancelled {
        /// Its version.
        version: String,
        /// Its release page.
        page: String,
    },
    /// The check itself failed (offline, rate limited). Said nowhere but in
    /// the log: the next check tries again.
    Unknown(String),
}

/// Why an update is only linked to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Manual {
    /// The player switched automatic updates off.
    Off,
    /// A development build: it checks, and never replaces itself.
    DevBuild,
    /// The release has no archive for this target.
    NoArchive,
    /// The release's archive has no signature.
    Unsigned,
    /// The signature or the checksum did not verify.
    NotOurs(String),
    /// The installation cannot be replaced by this user.
    NotWritable(String),
    /// There is no installation to replace (a bare binary on macOS, or an
    /// app macOS runs from a read-only copy).
    Unplaceable(Unplaceable),
    /// Installing this version failed before; it is not tried again.
    FailedBefore(String),
    /// The download or the unpacking failed.
    Download(String),
    /// The volume has no room for the download or for unpacking it.
    NoSpace {
        /// Bytes needed free.
        need: u64,
        /// Bytes free.
        free: u64,
    },
    /// The player paused or cancelled the download.
    Interrupted(Interrupt),
}

/// How the player stopped a download.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Interrupt {
    /// Paused: `received` of `total` bytes are kept.
    Paused {
        /// Bytes on disk.
        received: u64,
        /// Bytes in all.
        total: u64,
    },
    /// Cancelled: nothing is kept.
    Cancelled,
}

/// What the client tells a check about itself.
#[derive(Clone, Debug)]
pub struct Context {
    /// This build's version.
    pub current: Version,
    /// This build's target triple.
    pub target: String,
    /// Where it is installed, or why it cannot be replaced.
    pub install: Result<Install, Unplaceable>,
    /// The keys an archive may be signed with.
    pub keys: Vec<VerifyingKey>,
    /// Whether it may install an update at all: a release build of a clean
    /// commit, with automatic updates on. [`Manual::DevBuild`] or
    /// [`Manual::Off`] when not.
    pub installs: Result<(), Manual>,
}

/// Why the releases could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckError {
    /// GitHub's limit is spent until this many seconds from now.
    RateLimited(u64),
    /// Any other answer than `200` or `304`.
    Status(u16),
    /// No answer at all.
    Network(String),
    /// An answer that is not a list of releases.
    Body(String),
}

impl std::fmt::Display for CheckError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::RateLimited(secs) => write!(f, "rate limited for {secs} s"),
            Self::Status(code) => write!(f, "HTTP {code}"),
            Self::Network(err) | Self::Body(err) => f.write_str(err),
        }
    }
}

/// Asks for releases and stages updates. Keeps the last answer and its
/// `ETag` between checks.
pub struct Checker {
    agent: ureq::Agent,
    staging: Option<Pin>,
    api: String,
    user_agent: String,
    etag: Option<String>,
    cached: Vec<Release>,
    not_before: Option<SystemTime>,
    requests: u64,
    control: Arc<Control>,
    tuning: Tuning,
    /// The complete archive that had no room to be unpacked, and how much it
    /// needs: asked of the disk before anything is done with it again.
    short: Option<Short>,
    /// The player asks: a refused archive is fetched again ([`Self::insist`]).
    insisted: bool,
    /// [`download::free_space`], which a test answers itself.
    free: fn(&Path) -> Option<u64>,
}

struct Short {
    asset: String,
    size: u64,
    need: u64,
}

/// An archive whose signature or checksum did not hold, or which is not what
/// its release promised, written beside the staged update. Until
/// [`REFUSED_FOR`] has passed the same one is not fetched again, not even by
/// a client started again.
#[derive(serde::Serialize, serde::Deserialize)]
struct Refused {
    tag: String,
    asset: String,
    size: u64,
    why: String,
    /// Seconds since 1970.
    at: u64,
}

const REFUSED: &str = "refused.json";
/// How long a refused archive is left alone.
const REFUSED_FOR: Duration = Duration::from_hours(6);
/// How long after a release was published this platform's package is taken to
/// be on its way. One that never comes is a link to the release after that.
const FOLLOWS_WITHIN: Duration = Duration::from_hours(24);

/// The time now in seconds since 1970.
fn unix_now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.unwrap_or_default().as_secs()
}

/// One agent for every request a checker makes: its connections are kept
/// and reused (several at once to one host, for a download shared between
/// connections), TLS always verified, and a read that waits longer than
/// `stall` for a byte fails the connection rather than the whole body
/// having a deadline: a 150 MB download over a slow line may take as long
/// as it takes, a silent one may not.
fn agent(stall: Duration, staging: bool) -> ureq::Agent {
    use ureq::tls::{RootCerts, TlsConfig};
    let mut config = ureq::Agent::config_builder();
    if staging {
        config = config.max_redirects(0).proxy(None);
    }
    config
        // Always verified, in a debug build too: nothing about GitHub
        // needs a development exception, and the signature is checked
        // anyway.
        .tls_config(TlsConfig::builder().root_certs(RootCerts::WebPki).build())
        .http_status_as_error(false)
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .timeout_per_read(Some(stall))
        .max_idle_connections_per_host(Tuning::MAX_STREAMS + 2)
        .build()
        .new_agent()
}

impl Checker {
    /// A checker asking `api` (normally [`GITHUB_RELEASES`]) as
    /// `Baylee/<version>`.
    #[must_use]
    pub fn new(api: impl Into<String>, version: &str) -> Self {
        Self::with_control(api, version, Arc::default())
    }

    /// [`Self::new`], obeying `control` while it downloads.
    #[must_use]
    pub fn with_control(api: impl Into<String>, version: &str, control: Arc<Control>) -> Self {
        let tuning = Tuning::default();
        Self {
            agent: agent(tuning.stall, false),
            staging: None,
            api: api.into(),
            user_agent: format!("Baylee/{version}"),
            etag: None,
            cached: Vec::new(),
            not_before: None,
            requests: 0,
            control,
            tuning,
            short: None,
            insisted: false,
            free: download::free_space,
        }
    }

    /// Downloads made from now on use `tuning`.
    pub fn tune(&mut self, tuning: Tuning) {
        if tuning.stall != self.tuning.stall {
            self.agent = agent(tuning.stall, self.is_staging());
        }
        self.tuning = tuning;
    }

    /// Whether a download may be shared between several connections (the
    /// player's "parallel downloads" switch). On by default, and heard by one
    /// under way.
    pub fn set_parallel(&mut self, parallel: bool) {
        self.control.share(parallel);
    }

    /// Takes the volume's free space from `free` when an archive is to be
    /// unpacked, in place of asking the system.
    #[doc(hidden)]
    pub fn free_as(&mut self, free: fn(&Path) -> Option<u64>) {
        self.free = free;
    }

    /// Whether the player asked for the looks from now on: then an archive
    /// that was refused is fetched again.
    pub fn insist(&mut self, insisted: bool) {
        self.insisted = insisted;
    }

    /// What pauses and cancels this checker's downloads.
    #[must_use]
    pub fn control(&self) -> Arc<Control> {
        Arc::clone(&self.control)
    }

    /// How long GitHub asked for no request at all, if it still does.
    #[must_use]
    pub fn held(&self) -> Option<Duration> {
        self.not_before?.duration_since(SystemTime::now()).ok()
    }

    /// How many requests this checker has made, every one counted: what
    /// "no request at all" is measured by. A download shared between
    /// connections counts as one.
    #[must_use]
    pub fn requests(&self) -> u64 {
        self.requests
    }

    fn get(&mut self, url: &str) -> Result<ureq::http::Response<ureq::Body>, CheckError> {
        self.requests += 1;
        self.agent
            .get(url)
            .header("User-Agent", &self.user_agent)
            .call()
            .map_err(|err| CheckError::Network(err.to_string()))
    }

    /// The releases, fresh or, when GitHub says nothing changed, the last
    /// ones it sent.
    ///
    /// # Errors
    ///
    /// [`CheckError`].
    pub fn releases(&mut self) -> Result<Vec<Release>, CheckError> {
        let now = SystemTime::now();
        if let Some(until) = self.not_before
            && now < until
        {
            return Err(CheckError::RateLimited(
                until.duration_since(now).unwrap_or_default().as_secs(),
            ));
        }
        self.requests += 1;
        let mut request = self
            .agent
            .get(&self.api)
            .config()
            .timeout_global(Some(self.tuning.list_within))
            .build()
            .header("User-Agent", &self.user_agent)
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28");
        if let Some(etag) = &self.etag {
            request = request.header("If-None-Match", etag);
        }
        let mut response = request
            .call()
            .map_err(|err| CheckError::Network(err.to_string()))?;
        let header = |name: &str| {
            response
                .headers()
                .get(name)
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned)
        };
        match response.status().as_u16() {
            200 => {
                let etag = header("etag");
                let body = response
                    .body_mut()
                    .with_config()
                    .limit(RELEASES_LIMIT)
                    .read_to_string()
                    .map_err(|err| CheckError::Body(err.to_string()))?;
                let releases =
                    release::parse(&body).map_err(|err| CheckError::Body(err.to_string()))?;
                self.etag = etag;
                self.cached.clone_from(&releases);
                Ok(releases)
            }
            304 => Ok(self.cached.clone()),
            code @ (403 | 429) => {
                let wait = limit_wait(
                    header("retry-after").as_deref(),
                    header("x-ratelimit-remaining").as_deref(),
                    header("x-ratelimit-reset").as_deref(),
                    now,
                );
                match wait {
                    Some(wait) => {
                        self.not_before = Some(now + wait);
                        Err(CheckError::RateLimited(wait.as_secs()))
                    }
                    None => Err(CheckError::Status(code)),
                }
            }
            code => Err(CheckError::Status(code)),
        }
    }

    /// One check: the newest offer for this build, staged if it may be.
    pub fn run(&mut self, context: &Context) -> Outcome {
        self.run_reporting(context, &mut |_| true)
    }

    /// [`Self::run`], saying into `report` how far staging has got.
    pub fn run_reporting(&mut self, context: &Context, report: Sink<'_>) -> Outcome {
        if let Some(pin) = self.staging {
            return self.check_staging(context, pin, report);
        }
        let releases = match self.releases() {
            Ok(releases) => releases,
            Err(err) => return Outcome::Unknown(err.to_string()),
        };
        let Some(offer) = release::newest(&releases, &context.current, &context.target) else {
            return Outcome::UpToDate;
        };
        // A development build is told about any release, whatever it holds.
        if offer.files.is_none()
            && context.installs != Err(Manual::DevBuild)
            && offer
                .published
                .as_deref()
                .and_then(release::published_secs)
                .is_some_and(|at| unix_now().abs_diff(at) < FOLLOWS_WITHIN.as_secs())
        {
            return Outcome::Preparing {
                version: offer.version.to_string(),
            };
        }
        self.offer(context, &offer, None, report)
    }

    fn offer(
        &mut self,
        context: &Context,
        offer: &Offer,
        package: Option<&Package>,
        report: Sink<'_>,
    ) -> Outcome {
        let _ = report(Stage::Offered(offer.details(&context.target)));
        let available = |why| Outcome::Available {
            version: offer.version.to_string(),
            page: offer.page.clone(),
            why,
        };
        if let Err(why) = &context.installs {
            return available(why.clone());
        }
        let install = match &context.install {
            Ok(install) => install,
            Err(why) => return available(Manual::Unplaceable(why.clone())),
        };
        let staged = self.stage_verified(install, offer, &context.keys, package, report);
        match staged {
            Ok(staged) => Outcome::Staged {
                version: staged.version,
                page: staged.page,
            },
            Err(Manual::Interrupted(Interrupt::Paused { received, total })) => Outcome::Paused {
                version: offer.version.to_string(),
                page: offer.page.clone(),
                received,
                total,
            },
            Err(Manual::Interrupted(Interrupt::Cancelled)) => Outcome::Cancelled {
                version: offer.version.to_string(),
                page: offer.page.clone(),
            },
            Err(why) => available(why),
        }
    }

    /// Downloads, verifies and unpacks `offer` into the staging directory.
    ///
    /// # Errors
    ///
    /// Why it was not staged; nothing unverified is left behind.
    pub fn stage(
        &mut self,
        install: &Install,
        offer: &Offer,
        keys: &[VerifyingKey],
    ) -> Result<Staged, Manual> {
        self.stage_reporting(install, offer, keys, &mut |_| true)
    }

    /// [`Self::stage`], saying into `report` how far it has got: found once
    /// nothing but the download stands in the way, then the bytes as they
    /// arrive, then verifying and unpacking.
    ///
    /// # Errors
    ///
    /// Why it was not staged. A download that was paused, or whose client
    /// stopped listening, leaves its part for the next attempt, and one that
    /// arrived whole and could not be unpacked its archive, which is verified
    /// again before it is used. An older package that was staged stays until
    /// this one takes its place.
    pub fn stage_reporting(
        &mut self,
        install: &Install,
        offer: &Offer,
        keys: &[VerifyingKey],
        report: Sink<'_>,
    ) -> Result<Staged, Manual> {
        self.stage_verified(install, offer, keys, None, report)
    }

    #[allow(clippy::too_many_lines)] // the whole staging, step by step
    fn stage_verified(
        &mut self,
        install: &Install,
        offer: &Offer,
        keys: &[VerifyingKey],
        package: Option<&Package>,
        report: Sink<'_>,
    ) -> Result<Staged, Manual> {
        if self.is_staging() != package.is_some() || self.is_staging() != staging::separate(install)
        {
            return Err(Manual::NotOurs("wrong update channel".into()));
        }
        let files = offer.files.as_ref().ok_or(Manual::NoArchive)?;
        if package.is_none()
            && (staging::build(&offer.version.to_string()).is_some()
                || files.archive.name.starts_with("baylee-staging-"))
        {
            return Err(Manual::NotOurs("a staging package is not a release".into()));
        }
        if package.is_none() && files.signature.is_none() {
            return Err(Manual::Unsigned);
        }
        let pinned = self.staging.map(|pin| [pin.key()]);
        let keys = pinned.as_ref().map_or(keys, |only| only.as_slice());
        let version = offer.version.to_string();
        // One stager per directory; the service is the only caller, so a
        // claim already held means a check is still running.
        let _claim = apply::Claim::take(&install.stage()).map_err(|err| {
            if err.kind() == io::ErrorKind::WouldBlock {
                Manual::Download("another process owns the update directory".into())
            } else {
                Manual::NotWritable(err.to_string())
            }
        })?;
        if let Some(package) = package {
            channel::still_listed(install, package)
                .map_err(|err| Manual::Download(err.to_string()))?;
        }
        if install.stage().join("journal.json").exists()
            || install.stage().join("activation.json").exists()
        {
            return Err(Manual::Download(
                "installation recovery must finish first".into(),
            ));
        }
        if let Some(failed) = apply::failed(install)
            && failed.version == version
        {
            return Err(Manual::FailedBefore(failed.reason));
        }
        if let Some(staged) = apply::staged(install)
            && staged.tag == offer.tag
            && staged.asset == files.archive.name
            && staged.size == files.archive.size
        {
            return Ok(staged);
        }
        if !self.insisted
            && let Some(why) = refused_lately(&install.stage(), offer, files)
        {
            return Err(Manual::NotOurs(why));
        }
        install
            .writable()
            .map_err(|err| Manual::NotWritable(err.to_string()))?;
        let format = Format::of_name(&files.archive.name).ok_or(Manual::NoArchive)?;
        let stage = install.stage();
        // What an earlier attempt at this very archive left stays, to be
        // resumed; everything else from before goes.
        clear_staging(install, Some(&files.archive.name));
        let download = |err: &dyn std::fmt::Display| Manual::Download(err.to_string());
        let archive_path = stage.join(&files.archive.name);
        let arrived =
            fs::metadata(&archive_path).is_ok_and(|kept| kept.len() == files.archive.size);
        if arrived
            && let Some(short) = &self.short
            && short.asset == files.archive.name
            && short.size == files.archive.size
        {
            download::room_among((self.free)(&stage), short.need)
                .map_err(|full| no_space(&full))?;
        }
        let going_on = if arrived {
            Stage::Verifying
        } else {
            Stage::Found {
                version: version.clone(),
                page: offer.page.clone(),
                size: files.archive.size,
            }
        };
        if !report(going_on) {
            return Err(Manual::Download(NOBODY_LISTENS.into()));
        }

        let (sig, checksum) = if let Some(package) = package {
            let checksum = format!("{}  {}", package.sha256, package.file);
            (
                package.signature.as_bytes().to_vec(),
                Some(checksum.into_bytes()),
            )
        } else {
            let signature = files.signature.as_ref().ok_or(Manual::Unsigned)?;
            let sig = self
                .small(&signature.browser_download_url)
                .map_err(|err| download(&err))?;
            let checksum = files
                .checksum
                .as_ref()
                .map(|asset| self.small(&asset.browser_download_url))
                .transpose()
                .map_err(|err| download(&err))?;
            (sig, checksum)
        };

        // One that arrived whole before is not fetched again.
        let as_it_came = if arrived {
            None
        } else {
            self.requests += 1;
            let fetched = download::fetch(
                Job {
                    agent: &self.agent,
                    user_agent: &self.user_agent,
                    url: &files.archive.browser_download_url,
                    size: files.archive.size,
                    tag: &offer.tag,
                    asset: &files.archive.name,
                    to: &archive_path,
                    tuning: self.tuning,
                    control: &self.control,
                    verifier: Some(sign::Verifier::new(&sig, keys)),
                },
                report,
            )
            .map_err(|failed| match failed {
                Failed::Paused { received } => Manual::Interrupted(Interrupt::Paused {
                    received,
                    total: files.archive.size,
                }),
                Failed::Cancelled => Manual::Interrupted(Interrupt::Cancelled),
                Failed::Off => Manual::Off,
                Failed::NobodyListens => Manual::Download(NOBODY_LISTENS.into()),
                Failed::NoSpace { need, free } => Manual::NoSpace { need, free },
                Failed::Io(err) => download(&err),
            })?;
            let _ = report(Stage::Verifying);
            fetched.verifier
        };
        let (digest, signer) = match as_it_came {
            Some(verifier) => verifier.finish(),
            None => sign::verify_file(&archive_path, &sig, keys).map_err(|err| download(&err))?,
        };
        if let Err(why) = verify(files, checksum.as_deref(), &digest, signer) {
            let _ = fs::remove_file(&archive_path);
            if arrived {
                // It did hold once: what is on the disk now is not what came.
                return Err(Manual::Download(why));
            }
            return Err(refuse(&stage, offer, files, why));
        }

        let _ = report(Stage::Unpacking);
        let unpacked = stage.join("unpack");
        let expected_root = files
            .archive
            .name
            .strip_suffix(".tar.gz")
            .or_else(|| files.archive.name.strip_suffix(".zip"))
            .ok_or(Manual::NoArchive)?;
        // Room for what it unpacks to, said before a byte of it is written.
        if let Ok(need) = archive::unpacked_size(&archive_path, format) {
            self.short = Some(Short {
                asset: files.archive.name.clone(),
                size: files.archive.size,
                need,
            });
            download::room_among((self.free)(&stage), need).map_err(|full| no_space(&full))?;
            self.short = None;
        }
        let whole = unpack(
            &archive_path,
            format,
            &unpacked,
            install,
            expected_root,
            // One core's work at most beside a game.
            (self.control.manners() != Manners::Free).then_some(1),
        );
        let staged = Staged {
            version,
            tag: offer.tag.clone(),
            page: offer.page.clone(),
            asset: files.archive.name.clone(),
            size: files.archive.size,
        };
        let done = whole.and_then(|whole| {
            if package.is_some() {
                channel::check_stamp(&whole, install, &staged.version)?;
            }
            take_the_place(install, &whole, &staged)
        });
        let _ = fs::remove_dir_all(&unpacked);
        if let Err(err) = done {
            // Signed, and all the same not what this release promised: no
            // second try makes it that. Anything else is this device's trouble,
            // and the archive is there when it is over.
            return Err(if err.kind() == io::ErrorKind::InvalidData {
                let _ = fs::remove_file(&archive_path);
                refuse(&stage, offer, files, err.to_string())
            } else {
                download(&err)
            });
        }
        // Only now is the archive of no more use.
        let _ = fs::remove_file(&archive_path);
        let _ = fs::remove_file(stage.join(REFUSED));
        Ok(staged)
    }

    /// A `.sig` or `.sha256`: one short line, tried again a few times
    /// over a line that fails.
    fn small(&mut self, url: &str) -> io::Result<Vec<u8>> {
        let attempts = self.tuning.attempts.clamp(1, 3);
        let mut attempt = 1;
        loop {
            let answer = match self.get(url) {
                Ok(mut response) => match response.status().as_u16() {
                    200 => {
                        return response
                            .body_mut()
                            .with_config()
                            .limit(SMALL_FILE)
                            .read_to_vec()
                            .map_err(io::Error::other);
                    }
                    code @ (408 | 425 | 429 | 500..=599) => format!("HTTP {code}"),
                    code => return Err(io::Error::other(format!("HTTP {code}"))),
                },
                Err(CheckError::Network(_)) => "network error".to_owned(),
                Err(err) => return Err(io::Error::other(err.to_string())),
            };
            if attempt >= attempts {
                return Err(io::Error::other(answer));
            }
            std::thread::sleep(self.tuning.backoff.saturating_mul(attempt));
            attempt += 1;
        }
    }
}

/// Throws away a download in progress for `install` (the player cancelled
/// one that was paused). Waits for nothing: a download running now holds
/// the claim, and its own cancel removes its part.
pub fn discard_partial(install: &Install) {
    let stage = install.stage();
    let Ok(_claim) = apply::Claim::take(&stage) else {
        return;
    };
    if let Ok(entries) = fs::read_dir(&stage) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let part = Path::new(&name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("part"));
            if part || name.to_ascii_lowercase().ends_with(".part.json") {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
}

/// Checks a downloaded archive by its `digest`: its `.sha256` if the release
/// has one, then the signature's verdict. The refusal in words.
fn verify(
    files: &Files,
    checksum: Option<&[u8]>,
    digest: &[u8; 32],
    signer: Result<usize, sign::Refused>,
) -> Result<(), String> {
    if let Some(text) = checksum {
        let text = String::from_utf8_lossy(text);
        sign::checksum_matches(&text, &files.archive.name, digest)
            .map_err(|err| err.to_string())?;
    }
    signer.map(|_| ()).map_err(|err| err.to_string())
}

fn no_space(failed: &Failed) -> Manual {
    match *failed {
        Failed::NoSpace { need, free } => Manual::NoSpace { need, free },
        _ => Manual::Download("no room to unpack it".into()),
    }
}

/// Writes down that this archive is refused, and why.
fn refuse(stage: &Path, offer: &Offer, files: &Files, why: String) -> Manual {
    let note = Refused {
        tag: offer.tag.clone(),
        asset: files.archive.name.clone(),
        size: files.archive.size,
        why: why.clone(),
        at: unix_now(),
    };
    let _ = apply::write_json(&stage.join(REFUSED), &note);
    Manual::NotOurs(why)
}

/// Why this very archive was refused, while that is not long ago.
fn refused_lately(stage: &Path, offer: &Offer, files: &Files) -> Option<String> {
    let note: Refused = apply::read_json(&stage.join(REFUSED))?;
    (note.tag == offer.tag
        && note.asset == files.archive.name
        && note.size == files.archive.size
        && unix_now().abs_diff(note.at) < REFUSED_FOR.as_secs())
    .then_some(note.why)
}

/// Puts the unpacked version at `whole` where the exit takes it from, in the
/// place of an older one. The record goes first and comes last, so it never
/// speaks of another version than the one that lies there; stopped anywhere
/// between, nothing is staged and the archive is still there.
fn take_the_place(install: &Install, whole: &Path, staged: &Staged) -> io::Result<()> {
    let stage = install.stage();
    let gone = |result: io::Result<()>| match result {
        Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err),
        _ => Ok(()),
    };
    gone(fs::remove_file(stage.join(apply::STAGED)))?;
    apply::sync_dir(&stage);
    gone(fs::remove_dir_all(stage.join(NEW)))?;
    fs::rename(whole, stage.join(NEW))?;
    apply::mark_staged(install, staged)
}

/// Removes what earlier downloads and unpackings left, keeping the records
/// `apply` reads (a journal above all), an older package that is staged, and
/// what has arrived of `keep`, the archive being fetched now.
fn clear_staging(install: &Install, keep: Option<&str>) {
    let stage = &install.stage();
    let _ = fs::remove_dir_all(stage.join("unpack"));
    let staged = apply::staged(install).is_some();
    if !staged {
        let _ = fs::remove_dir_all(stage.join(NEW));
    }
    let kept = keep.map(|name| (format!("{name}.part"), format!("{name}.part.json")));
    if let Ok(entries) = fs::read_dir(stage) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if kept
                .as_ref()
                .is_some_and(|(part, record)| name == *part || name == *record)
                || Some(name.as_str()) == keep
            {
                continue;
            }
            let lower = name.to_ascii_lowercase();
            if Format::of_name(&name).is_some()
                || Path::new(&name)
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("part"))
                || lower.ends_with(".part.json")
                || lower.ends_with(".json.tmp")
                || name == ".probe"
                || (!staged && name == apply::STAGED)
            {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
}

/// Unpacks into `unpacked` and checks it holds one versioned folder with this
/// system's program in it: that folder. `InvalidData` for any other.
fn unpack(
    archive: &Path,
    format: Format,
    unpacked: &Path,
    install: &Install,
    expected_root: &str,
    threads: Option<usize>,
) -> io::Result<PathBuf> {
    let not_it = |why: String| io::Error::new(io::ErrorKind::InvalidData, why);
    let _ = fs::remove_dir_all(unpacked);
    fs::create_dir_all(unpacked)?;
    match threads {
        Some(threads) => archive::unpack_over(archive, format, unpacked, threads)?,
        None => archive::unpack(archive, format, unpacked)?,
    }
    let mut tops = fs::read_dir(unpacked)?
        .filter_map(Result::ok)
        .filter(|e| !e.file_name().to_string_lossy().starts_with("__MACOSX"))
        .collect::<Vec<_>>();
    let top = match (tops.pop(), tops.is_empty()) {
        (Some(top), true) if top.path().is_dir() => top.path(),
        _ => return Err(not_it("the archive is not one folder".into())),
    };
    if top.file_name().and_then(|name| name.to_str()) != Some(expected_root) {
        return Err(not_it(
            "signed archive version/target does not match the offer".into(),
        ));
    }
    let program = staging::program(install);
    if !top.join(program).exists() {
        return Err(not_it(format!("the archive has no {program}")));
    }
    Ok(top)
}

/// How long GitHub asks to wait, from a `403`/`429`'s headers. `None` when
/// the answer is not about the rate limit.
fn limit_wait(
    retry_after: Option<&str>,
    remaining: Option<&str>,
    reset: Option<&str>,
    now: SystemTime,
) -> Option<Duration> {
    if let Some(secs) = retry_after.and_then(|v| v.trim().parse::<u64>().ok()) {
        return Some(Duration::from_secs(secs).min(LONGEST_WAIT));
    }
    if remaining.map(str::trim) == Some("0") {
        let now = now.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let reset = reset
            .and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(now + 3600);
        return Some(Duration::from_secs(reset.saturating_sub(now).max(60)).min(LONGEST_WAIT));
    }
    None
}

#[cfg(test)]
mod staging_tests;

#[cfg(test)]
mod staging_feed;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spent_limit_waits_until_its_reset() {
        let now = UNIX_EPOCH + Duration::from_secs(1_000_000);
        assert_eq!(
            limit_wait(None, Some("0"), Some("1000600"), now),
            Some(Duration::from_secs(600))
        );
        // A reset already past still waits a minute rather than asking at
        // once and being refused again.
        assert_eq!(
            limit_wait(None, Some("0"), Some("999000"), now),
            Some(Duration::from_secs(60))
        );
        assert_eq!(
            limit_wait(Some("120"), Some("5"), None, now),
            Some(Duration::from_secs(120))
        );
        // A 403 that is not about the limit is not waited out.
        assert_eq!(limit_wait(None, Some("12"), Some("1000600"), now), None);
        assert_eq!(limit_wait(None, None, None, now), None);
    }
}
