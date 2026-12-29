//! The release's server package from GitHub: the manifest and its signature
//! first, and the archive only once those are checked. HTTPS alone, to
//! GitHub's own hosts alone, redirects included, and no answer read past what
//! it may weigh.

use crate::store::{Held, Part, Signed, Store};
use baylee_package::{Names, REPOSITORY_KEYS, Refused, release_tag};
use ed25519_dalek::VerifyingKey;
use std::fmt;
use std::io::{self, Read, Write as _};
use std::path::Path;
use std::time::{Duration, Instant};
use ureq::http::{StatusCode, Uri};

/// Where the packages are published.
const FILES: &str = "https://github.com/AceVik/baylee/releases/download";
/// Where the releases are listed. More than the ten the client asks for:
/// a release's server package is an entry of its own, and so is a revision of
/// the media.
const RELEASES: &str = "https://api.github.com/repos/AceVik/baylee/releases?per_page=30";
/// Where GitHub sends a download on to.
const HOSTS: &[&str] = &[
    "github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
];
const MOST_REDIRECTS: usize = 5;
/// The longest a whole download may take: a line of a megabit manages it,
/// and one that only drips does not hold the fetch for ever.
const LONGEST: Duration = Duration::from_hours(6);
/// The longest a manifest or a signature may take.
const SMALL: Duration = Duration::from_mins(2);
/// What stays free on the disk besides the package.
const SPARE: u64 = 512 << 20;

/// Where packages come from and who signs them.
#[derive(Clone, Debug)]
pub struct Source {
    /// The list of releases (`baylee_update::check::Checker`).
    pub releases: String,
    files: String,
    keys: Vec<VerifyingKey>,
    /// The longest a small file may take.
    small: Duration,
    /// A test's own server on loopback, for a machine no package fits.
    test: bool,
}

/// Why there is no package.
#[derive(Debug)]
pub enum Failed {
    /// Nothing is published for this version, or not yet.
    NotThere,
    /// GitHub did not answer as it should; later it may.
    Network(String),
    /// The disk is too full or refused.
    Disk(String),
    /// What came is not what was signed, or not for here. The same archive is
    /// not asked for again.
    Refused(Refused),
    /// It is still the package that was refused before.
    Before,
}

impl Failed {
    /// Whether the next try may well succeed.
    #[must_use]
    pub const fn passes(&self) -> bool {
        matches!(self, Self::Network(_))
    }

    /// Whether what is published is not what somebody known here signed, or
    /// not whole.
    pub(crate) const fn unsigned(&self) -> bool {
        matches!(
            self,
            Self::Before
                | Self::Refused(
                    Refused::NoSignature
                        | Refused::MalformedSignature
                        | Refused::BadSignature
                        | Refused::UnknownKey
                        | Refused::ArchiveSize { .. }
                        | Refused::ArchiveDigest
                        | Refused::Entry(_)
                        | Refused::ProgramSize(_)
                        | Refused::ProgramDigest(_)
                        | Refused::Absent(_)
                )
        )
    }
}

impl fmt::Display for Failed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotThere => f.write_str("no package is published for this version"),
            Self::Network(why) => write!(f, "GitHub: {why}"),
            Self::Disk(why) => write!(f, "{why}"),
            Self::Refused(
                why @ (Refused::BadSignature | Refused::MalformedSignature | Refused::NoSignature),
            ) => write!(
                f,
                "what is published is damaged or not all there yet ({why}); it is looked at again"
            ),
            Self::Refused(why @ Refused::UnknownKey) => write!(
                f,
                "what is published is not signed by Baylee, or is damaged ({why}): nothing is \
                 installed, and there is nothing for you to do. Baylee's programs come from \
                 github.com/AceVik/baylee alone, and this gateway checks the signature of each"
            ),
            Self::Refused(why) => write!(f, "the package was refused: {why}"),
            Self::Before => f.write_str("the same package as before, which was refused"),
        }
    }
}

impl Source {
    /// The release's: GitHub, and the keys this program was built with.
    ///
    /// # Panics
    /// The keys in the repository do not parse, which its tests rule out.
    #[must_use]
    pub fn release() -> Self {
        Self {
            releases: RELEASES.into(),
            files: FILES.into(),
            keys: baylee_package::parse_keys(REPOSITORY_KEYS).expect("the repository's keys"),
            small: SMALL,
            test: false,
        }
    }

    /// A test's own: a server on loopback with `releases` and
    /// `download/<tag>/<file>`, and the test's key.
    #[cfg(any(test, feature = "test-source"))]
    #[must_use]
    pub fn test(base: &str, key: VerifyingKey) -> Self {
        Self::test_of(base, vec![key])
    }

    /// The same for a program that knows more than one key.
    #[cfg(any(test, feature = "test-source"))]
    pub(crate) fn test_of(base: &str, keys: Vec<VerifyingKey>) -> Self {
        Self {
            releases: format!("{base}/releases"),
            files: format!("{base}/download"),
            keys,
            small: Duration::from_secs(1),
            test: true,
        }
    }

    /// `BAYLEE_TEST_PACKAGES=<base url> <base64 key>...` in a build for tests,
    /// else the release's.
    ///
    /// # Panics
    /// The variable is set and is not that.
    #[must_use]
    pub fn chosen() -> Self {
        #[cfg(feature = "test-source")]
        if let Ok(said) = std::env::var("BAYLEE_TEST_PACKAGES") {
            let (base, keys) = said.split_once(' ').expect("a base and a key");
            let keys = keys.split(' ').map(baylee_package::public_key);
            return Self::test_of(base, keys.collect::<Option<_>>().expect("keys"));
        }
        Self::release()
    }

    /// Who signs its packages.
    #[must_use]
    pub fn keys(&self) -> &[VerifyingKey] {
        &self.keys
    }

    /// Whether a package runs on this machine at all.
    ///
    /// # Errors
    /// One sentence with what to do instead.
    pub fn fits(&self) -> Result<(), String> {
        let built = cfg!(all(
            target_os = "linux",
            target_arch = "x86_64",
            target_env = "gnu"
        ));
        if built || self.test {
            return Ok(());
        }
        Err(format!(
            "there is no server package for {}: build the rest beside the gateway with \
             `cargo build-servers --release`, from the source the gateway was built from",
            baylee_build::TARGET
        ))
    }

    /// The manifest of `version`'s package and its signature, checked.
    ///
    /// # Errors
    /// [`Failed`].
    pub fn signed(&self, store: &Store, version: &str) -> Result<Signed, Failed> {
        let names = Names::of(version);
        let small = |name: &str, most: u64| {
            let mut bytes = Vec::new();
            self.get(version, name, 0, Some(self.small))?
                .1
                .take(most + 1)
                .read_to_end(&mut bytes)
                .map_err(|e| Failed::Network(format!("{name}: {e}")))?;
            if bytes.len() as u64 > most {
                return Err(Failed::Network(format!("{name} does not end")));
            }
            Ok(bytes)
        };
        let manifest = small(&names.manifest, baylee_package::MOST_MANIFEST_BYTES)?;
        let signature = small(&names.signature, baylee_package::MOST_SIGNATURE_BYTES).map_err(
            |why| match why {
                Failed::NotThere => Failed::Refused(Refused::NoSignature),
                why => why,
            },
        )?;
        store
            .signed(version, manifest, signature, glibc().as_deref())
            .map_err(Failed::Refused)
    }

    /// Downloads the archive of a checked manifest into the store. Another
    /// gateway of this user that is just fetching it is waited for, and its
    /// package taken; what an earlier fetch got of it is gone on from.
    ///
    /// # Errors
    /// [`Failed`]; no half package stays behind, and of the archive what the
    /// next fetch goes on from.
    pub fn package(&self, store: &Store, signed: &Signed) -> Result<Held, Failed> {
        let disk = |e: io::Error| Failed::Disk(e.to_string());
        let writing = store.writing().map_err(disk)?;
        let manifest = &signed.manifest;
        if let Some(held) = store.held(&manifest.version)
            && held.is_of(signed)
        {
            // It may have been signed anew since, with a key more.
            held.sign_anew(signed).map_err(disk)?;
            return Ok(held);
        }
        let mut part = writing.part(signed).map_err(disk)?;
        let size = manifest.archive.size;
        if part.came > size {
            part.restart().map_err(disk)?;
        }
        let resumed = part.came > 0;
        let kept: u64 = manifest
            .programs
            .iter()
            .filter(|p| crate::parts::PACKAGE_PROGRAMS.contains(&p.name.as_str()))
            .map(|p| p.size)
            .sum();
        room(&part.path, (size - part.came).saturating_add(kept))?;
        if part.came < size {
            self.archive(store, signed, &mut part)?;
        }
        let placed = writing.unpack(signed, &part.path);
        drop(part.file);
        match placed {
            Ok(held) => {
                let _ = std::fs::remove_file(&part.path);
                store.trust(signed);
                Ok(held)
            }
            Err(Refused::Io(why)) => Err(Failed::Disk(why)),
            Err(why) => {
                let _ = std::fs::remove_file(&part.path);
                if resumed && !doubted(store, signed) {
                    // The two halves may not have been of one piece: that says
                    // nothing yet about what is published. A second time it
                    // does, or each look would download it all again.
                    return Err(Failed::Network(format!(
                        "what was gone on with did not hold ({why}), and is fetched anew"
                    )));
                }
                writing_refuses(store, signed);
                Err(Failed::Refused(why))
            }
        }
    }

    /// Fetches what is missing of the archive.
    fn archive(&self, store: &Store, signed: &Signed, part: &mut Part) -> Result<(), Failed> {
        let disk = |e: io::Error| Failed::Disk(e.to_string());
        let manifest = &signed.manifest;
        let size = manifest.archive.size;
        let (from, body) = self.get(&manifest.version, &manifest.archive.name, part.came, None)?;
        if from == 0 && part.came > 0 {
            // Whoever answers does not go on where it is asked to.
            part.restart().map_err(disk)?;
        }
        let mut from = body.take(size - part.came + 1);
        let until = Instant::now() + LONGEST;
        let mut buffer = vec![0; 256 << 10];
        loop {
            let n = match from.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(Failed::Network(format!("cut short: {e}"))),
            };
            if part.came + n as u64 > size {
                // Nothing of it is of use.
                part.restart().map_err(disk)?;
                if doubted(store, signed) {
                    writing_refuses(store, signed);
                    return Err(Failed::Refused(Refused::ArchiveDigest));
                }
                return Err(Failed::Network("the archive does not end".into()));
            }
            if Instant::now() > until {
                return Err(Failed::Network("the archive took too long".into()));
            }
            part.file.write_all(&buffer[..n]).map_err(disk)?;
            part.came += n as u64;
        }
        if part.came < size {
            return Err(Failed::Network(format!(
                "cut short at {} of {size} bytes",
                part.came
            )));
        }
        // It is read again from the disk to be checked.
        part.file.sync_all().map_err(disk)
    }

    /// One file of `version`'s package from byte `from` on, and where the
    /// answer begins: at `from`, or at the start where whoever answers sends
    /// it whole. Each redirect is followed by hand so that none leads anywhere
    /// but to GitHub. `within`: the longest it may take in all.
    fn get(
        &self,
        version: &str,
        name: &str,
        from: u64,
        within: Option<Duration>,
    ) -> Result<(u64, impl Read), Failed> {
        use ureq::tls::{RootCerts, TlsConfig};
        let agent = ureq::Agent::config_builder()
            .tls_config(TlsConfig::builder().root_certs(RootCerts::WebPki).build())
            .http_status_as_error(false)
            .max_redirects(0)
            .max_redirects_will_error(false)
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_recv_response(Some(Duration::from_secs(30)))
            .timeout_per_read(Some(Duration::from_secs(60)))
            .timeout_global(within)
            .build()
            .new_agent();
        let mut url = format!(
            "{}/{}/{name}",
            self.files,
            release_tag(&format!("v{version}"))
        );
        for _ in 0..=MOST_REDIRECTS {
            self.may_ask(&url)?;
            let mut request = agent.get(&url).header("User-Agent", "Baylee-Gateway");
            if from > 0 {
                request = request.header("Range", format!("bytes={from}-"));
            }
            let answer = request.call().map_err(|e| Failed::Network(e.to_string()))?;
            match answer.status() {
                StatusCode::OK => return Ok((0, answer.into_body().into_reader())),
                StatusCode::PARTIAL_CONTENT => {
                    let begins = answer
                        .headers()
                        .get("content-range")
                        .and_then(|range| range.to_str().ok())
                        .and_then(|range| range.strip_prefix("bytes "))
                        .and_then(|range| range.split('-').next())
                        .and_then(|begins| begins.parse().ok());
                    if begins != Some(from) {
                        return Err(Failed::Network(format!("{name}: another piece of it came")));
                    }
                    return Ok((from, answer.into_body().into_reader()));
                }
                StatusCode::NOT_FOUND => return Err(Failed::NotThere),
                status if status.is_redirection() => {
                    let to = answer.headers().get("location");
                    url = to
                        .and_then(|to| to.to_str().ok())
                        .map(str::to_owned)
                        .ok_or_else(|| Failed::Network("a redirect to nowhere".into()))?;
                }
                status => return Err(Failed::Network(format!("{name}: {status}"))),
            }
        }
        Err(Failed::Network("too many redirects".into()))
    }

    fn may_ask(&self, url: &str) -> Result<(), Failed> {
        let uri: Option<Uri> = url.parse().ok();
        let ok = uri.as_ref().is_some_and(|uri| {
            let host = uri.host().unwrap_or_default();
            if self.test {
                uri.scheme_str() == Some("http") && host == "127.0.0.1"
            } else {
                uri.scheme_str() == Some("https")
                    && HOSTS.contains(&host)
                    && uri.port_u16().is_none_or(|port| port == 443)
            }
        });
        if ok {
            return Ok(());
        }
        // The whole address may be a signed one: its host says enough.
        let host = uri.as_ref().and_then(Uri::host).unwrap_or("nowhere");
        Err(Failed::Network(format!(
            "it leads to {host}, which is not GitHub's"
        )))
    }
}

/// Without the note the same archive is only fetched and refused once more.
fn writing_refuses(store: &Store, signed: &Signed) {
    if let Err(e) = store.refuse(signed) {
        tracing::warn!("a refused package cannot be noted: {e}");
    }
}

/// [`Store::doubt`]; where that cannot be noted it is always the first time.
fn doubted(store: &Store, signed: &Signed) -> bool {
    store.doubt(signed).unwrap_or_else(|e| {
        tracing::warn!("a doubtful package cannot be noted: {e}");
        false
    })
}

/// Whether `needs` bytes fit beside `file`, with [`SPARE`] left over.
fn room(file: &Path, needs: u64) -> Result<(), Failed> {
    #[cfg(unix)]
    {
        let disk = rustix::fs::statvfs(file).map_err(|e| Failed::Disk(e.to_string()))?;
        let free = disk.f_bavail.saturating_mul(disk.f_frsize);
        if free < needs.saturating_add(SPARE) {
            return Err(Failed::Disk(format!(
                "the package needs {} MB on the disk and {} MB are free",
                needs.saturating_add(SPARE) >> 20,
                free >> 20
            )));
        }
    }
    #[cfg(not(unix))]
    let _ = (file, needs);
    Ok(())
}

/// This machine's glibc, where it says so. Where it does not, a program that
/// does not run here is found out by asking it for its identity.
fn glibc() -> Option<String> {
    let said = std::process::Command::new("getconf")
        .arg("GNU_LIBC_VERSION")
        .stdin(std::process::Stdio::null())
        .output()
        .ok()?;
    let text = String::from_utf8(said.stdout).ok()?;
    let text = text.trim();
    (said.status.success() && baylee_package::glibc(text).is_some()).then(|| text.to_owned())
}

#[cfg(test)]
mod tests;
