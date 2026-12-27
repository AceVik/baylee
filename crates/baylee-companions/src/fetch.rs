//! The release's server package from GitHub: the manifest and its signature
//! first, and the archive only once those are checked. HTTPS alone, to
//! GitHub's own hosts alone, redirects included, and no answer read past what
//! it may weigh.

use crate::store::{Held, Signed, Store};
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
/// What stays free on the disk besides the package.
const SPARE: u64 = 512 << 20;

/// Where packages come from and who signs them.
#[derive(Clone, Debug)]
pub struct Source {
    /// The list of releases (`baylee_update::check::Checker`).
    pub releases: String,
    files: String,
    keys: Vec<VerifyingKey>,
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
    /// What came is not what was signed, or not for here. The same bytes are
    /// not asked for again.
    Refused(Refused),
}

impl fmt::Display for Failed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotThere => f.write_str("no package is published for this version"),
            Self::Network(why) => write!(f, "GitHub: {why}"),
            Self::Disk(why) => write!(f, "{why}"),
            Self::Refused(why) => write!(f, "the package was refused: {why}"),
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
            test: false,
        }
    }

    /// A test's own: a server on loopback with `releases` and
    /// `download/<tag>/<file>`, and the test's key.
    #[cfg(any(test, feature = "test-source"))]
    #[must_use]
    pub fn test(base: &str, key: VerifyingKey) -> Self {
        Self {
            releases: format!("{base}/releases"),
            files: format!("{base}/download"),
            keys: vec![key],
            test: true,
        }
    }

    /// `BAYLEE_TEST_PACKAGES=<base url> <base64 key>` in a build for tests,
    /// else the release's.
    ///
    /// # Panics
    /// The variable is set and is not that.
    #[must_use]
    pub fn chosen() -> Self {
        #[cfg(feature = "test-source")]
        if let Ok(said) = std::env::var("BAYLEE_TEST_PACKAGES") {
            let (base, key) = said.split_once(' ').expect("a base and a key");
            return Self::test(base, baylee_package::public_key(key).expect("a key"));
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
            self.get(version, name)?
                .take(most + 1)
                .read_to_end(&mut bytes)
                .map_err(|e| Failed::Network(e.to_string()))?;
            if bytes.len() as u64 > most {
                return Err(Failed::Network(format!("{name} does not end")));
            }
            Ok(bytes)
        };
        let manifest = small(&names.manifest, baylee_package::MOST_MANIFEST_BYTES)?;
        let signature = small(&names.signature, baylee_package::MOST_SIGNATURE_BYTES)?;
        store
            .signed(version, manifest, signature, glibc().as_deref())
            .map_err(Failed::Refused)
    }

    /// Downloads the archive of a checked manifest into the store. Another
    /// gateway of this user that is just fetching it is waited for, and its
    /// package taken.
    ///
    /// # Errors
    /// [`Failed`]; nothing half stays behind.
    pub fn package(&self, store: &Store, signed: &Signed) -> Result<Held, Failed> {
        let disk = |e: io::Error| Failed::Disk(e.to_string());
        let writing = store.writing().map_err(disk)?;
        let manifest = &signed.manifest;
        if let Some(held) = store.held(&manifest.version)
            && held.manifest == *manifest
        {
            return Ok(held);
        }
        let mut file = writing.download().map_err(disk)?;
        let size = manifest.archive.size;
        let kept: u64 = manifest
            .programs
            .iter()
            .filter(|p| crate::parts::PACKAGE_PROGRAMS.contains(&p.name.as_str()))
            .map(|p| p.size)
            .sum();
        room(file.path(), size.saturating_add(kept))?;
        let mut from = self
            .get(&manifest.version, &manifest.archive.name)?
            .take(size + 1);
        let until = Instant::now() + LONGEST;
        let mut buffer = vec![0; 256 << 10];
        let mut came = 0_u64;
        loop {
            let n = match from.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(Failed::Network(format!("cut short: {e}"))),
            };
            came += n as u64;
            if came > size {
                return Err(Failed::Network("the archive does not end".into()));
            }
            if Instant::now() > until {
                return Err(Failed::Network("the archive took too long".into()));
            }
            file.write_all(&buffer[..n]).map_err(disk)?;
        }
        if came < size {
            return Err(Failed::Network(format!(
                "cut short at {came} of {size} bytes"
            )));
        }
        file.flush().map_err(disk)?;
        writing
            .unpack(signed, file.path())
            .map_err(|why| match why {
                Refused::Io(why) => Failed::Disk(why),
                why => Failed::Refused(why),
            })
    }

    /// One file of `version`'s package, each redirect followed by hand so
    /// that none leads anywhere but to GitHub.
    fn get(&self, version: &str, name: &str) -> Result<impl Read, Failed> {
        use ureq::tls::{RootCerts, TlsConfig};
        let agent = ureq::Agent::config_builder()
            .tls_config(TlsConfig::builder().root_certs(RootCerts::WebPki).build())
            .http_status_as_error(false)
            .max_redirects(0)
            .max_redirects_will_error(false)
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_recv_response(Some(Duration::from_secs(30)))
            .timeout_per_read(Some(Duration::from_secs(60)))
            .build()
            .new_agent();
        let mut url = format!(
            "{}/{}/{name}",
            self.files,
            release_tag(&format!("v{version}"))
        );
        for _ in 0..=MOST_REDIRECTS {
            self.may_ask(&url)?;
            let answer = agent
                .get(&url)
                .header("User-Agent", "Baylee-Gateway")
                .call()
                .map_err(|e| Failed::Network(e.to_string()))?;
            match answer.status() {
                StatusCode::OK => return Ok(answer.into_body().into_reader()),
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
