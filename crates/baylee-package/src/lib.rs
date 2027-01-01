//! The server package: the Linux x86-64 server programs the release
//! pipeline builds for a tag, and what `baylee-deploy` installs in place of
//! its own build where `BAYLEE_DEPLOY_FROM=release` (owner, 16.12.2026;
//! `docs/releasing.md` §"The server package",
//! `docs/release/deploy-hooks.md` §"Release packages").
//!
//! Three release assets a tag:
//!
//! - `baylee-server-<version>-x86_64-unknown-linux-gnu.tar.gz`: the programs,
//!   flat, one plain file each, mode 0755, no directory, no link;
//! - `….manifest.json`: [`Manifest`], naming the tag, the commit, the
//!   archive's and every program's SHA-256 and size, the compiler and the
//!   engine profiles;
//! - `….manifest.json.sig`: an Ed25519 signature over the manifest's exact
//!   bytes, one line of base64, as a client archive's `.sig`.
//!
//! The key is the server's own (`BAYLEE_SERVER_SIGNING_KEY`), not the
//! client's update key, and a server pins its public half in a root-owned
//! file. [`verify`] checks, in this order and before it trusts anything of
//! the next step: the signature with the pinned keys (`verify_strict`), the
//! manifest's fields against what the deploy expects (the tag, its commit,
//! the target, the glibc this machine has), the archive's size and SHA-256
//! before a byte of it is parsed, and every program as it is written out.
//! Each refusal is a [`Refused`] of its own, so a test says which check
//! stopped a package, not merely that one did.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use ed25519_dalek::{Signature, Signer as _, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt, fs,
    io::{self, Read as _, Seek as _, Write as _},
    path::{Component, Path},
};

#[cfg(test)]
mod tests;

/// What a manifest says it is.
pub const KIND: &str = "baylee-server-package";
/// The manifest's layout; a deploy takes this one only.
pub const SCHEMA: u32 = 1;
/// Whose release it is.
pub const REPOSITORY: &str = "AceVik/baylee";
/// What the programs run on.
pub const TARGET: &str = "x86_64-unknown-linux-gnu";
/// The newest glibc the programs may need: Ubuntu 22.04's, where they are
/// built (`docs/releasing.md` §"The server package").
pub const GLIBC: &str = "2.35";

/// Every program a package holds, and what this deploy needs from one. The
/// engines are the three profiled variants (`baylee_pgo::EngineArtifact`);
/// the Tower's and Adventure's are installed only where their units are.
pub const PROGRAMS: [&str; 19] = [
    "baylee-gateway",
    "baylee-catalog",
    "run-deploy-hooks",
    "baylee-agent",
    "baylee-deploy",
    "baylee-invite",
    "baylee-reboot",
    "baylee-orders",
    "baylee-feedback",
    "baylee-seat",
    "baylee-seathost",
    "baylee-engine-server",
    "baylee-engine-standard-loops",
    "baylee-engine-tower",
    "baylee-tower-service",
    "baylee-tower-provision",
    "baylee-realm",
    "baylee-world-server",
    "baylee-realm-erase",
];

/// The public keys the pipeline signs with, as the repository records them
/// (`scripts/server/server-release-keys`): the reference copy of what an
/// operator pins in `/etc/baylee/server-release-keys`. The pipeline's
/// signer holds its secret to this list; a deploy never reads it.
pub const REPOSITORY_KEYS: &str = include_str!("../../../scripts/server/server-release-keys");

/// The most a manifest may weigh.
pub const MOST_MANIFEST_BYTES: u64 = 1 << 20;
/// The most a signature may weigh.
pub const MOST_SIGNATURE_BYTES: u64 = 1 << 11;
/// The most an archive may weigh.
pub const MOST_ARCHIVE_BYTES: u64 = 4 << 30;
/// The most one program and all of them together may weigh, unpacked.
const MOST_PROGRAM_BYTES: u64 = 2 << 30;
const MOST_UNPACKED_BYTES: u64 = 8 << 30;
/// The most programs, profiles and trees a manifest, and keys a key file,
/// may name.
const MOST_ENTRIES: usize = 64;
const MOST_KEYS: usize = 16;
/// The most files one tree may hold, and the most directories deep one lies.
const MOST_TREE_FILES: usize = 4096;
const MOST_TREE_DEPTH: usize = 8;

/// The static trees a package holds, each served as it is: the browser
/// client (trunk's `dist`, installed to `/opt/baylee/web/play`) and the
/// feedback service's web UI (vite's `dist`, `/opt/baylee/web/feedback`),
/// so a server that takes packages builds nothing at all.
pub const TREES: [&str; 2] = ["play", "feedback-web"];

/// The manifest, read strictly: a field it does not know refuses it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// [`KIND`].
    pub kind: String,
    /// [`SCHEMA`].
    pub schema: u32,
    /// [`REPOSITORY`].
    pub repository: String,
    /// The release tag, `v` and the version.
    pub tag: String,
    /// The workspace version the tag names.
    pub version: String,
    /// The tagged commit, 40 lowercase hex digits.
    pub commit: String,
    /// [`TARGET`].
    pub target: String,
    /// The newest glibc the programs need, at most: [`GLIBC`] for a release,
    /// the building machine's own for a quick build.
    pub glibc: String,
    /// The workflow run that built it (`GITHUB_RUN_ID`), or empty.
    pub run: String,
    /// `rustc -vV` of the compiler that built it.
    pub rustc: String,
    /// The archive.
    pub archive: FileId,
    /// Every program in the archive.
    pub programs: Vec<FileId>,
    /// The profile each engine variant was built from (merged `.profdata`).
    pub engine_profiles: Vec<ProfileId>,
    /// The static trees ([`TREES`]), each file under `<tree>/` in the archive.
    pub trees: Vec<Tree>,
}

/// A static tree: its name and every file in it, by its path inside the
/// tree (`assets/fonts/x.ttf`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tree {
    /// [`TREES`]' name for it.
    pub name: String,
    /// Its files, each by its path inside the tree.
    pub files: Vec<FileId>,
}

/// A file by name, SHA-256 (lowercase hex) and size.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileId {
    /// The file name: no directory for a program, its path inside the tree
    /// for a tree's file.
    pub name: String,
    /// Its SHA-256, lowercase hex.
    pub sha256: String,
    /// Its size in bytes.
    pub size: u64,
}

/// One engine variant's profile.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileId {
    /// `standard`, `standard-loops` or `tower`.
    pub variant: String,
    /// The program built from it.
    pub program: String,
    /// The merged profile's SHA-256, lowercase hex.
    pub sha256: String,
    /// Its size in bytes.
    pub size: u64,
}

/// The GitHub release a tag's server package is published under:
/// `server/<tag>`, a pre-release of its own, never "latest", published as soon
/// as it is signed and while the client rows still build. Not a version (the
/// updater skips a tag it cannot read as one) and not one plain segment
/// (Central's download page and changelog skip a tag with a `/`), so it is
/// never offered as a client release (`docs/releasing.md` §"The server
/// package").
#[must_use]
pub fn release_tag(tag: &str) -> String {
    format!("server/{tag}")
}

/// What a quick build's version says after the workspace's own, as `SemVer`
/// build metadata.
const QUICK: &str = "+quick.";

/// The version a quick build of `commit` is packed under (docs/staging.md):
/// the workspace's own and `+quick.` with the commit's first twelve digits.
/// So the manifest says it in the fields it always had: no release tag reads
/// like this, and a deploy of a release refuses it at `tag`, one from before
/// quick builds too.
#[must_use]
pub fn quick_version(version: &str, commit: &str) -> String {
    format!("{version}{QUICK}{}", commit.get(..12).unwrap_or(commit))
}

/// Whether a version is a quick build's ([`quick_version`]).
#[must_use]
pub fn is_quick(version: &str) -> bool {
    version.contains(QUICK)
}

/// The three file names of a version's package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Names {
    /// The programs.
    pub archive: String,
    /// What they are.
    pub manifest: String,
    /// The manifest's signature.
    pub signature: String,
}

impl Names {
    /// The names of `version`'s package.
    #[must_use]
    pub fn of(version: &str) -> Self {
        let stem = format!("baylee-server-{version}-{TARGET}");
        Self {
            archive: format!("{stem}.tar.gz"),
            manifest: format!("{stem}.manifest.json"),
            signature: format!("{stem}.manifest.json.sig"),
        }
    }
}

/// Why a package, or the pinned keys, were refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The pinned key file names no key.
    NoKeys,
    /// The pinned key file is not one base64 Ed25519 key a line.
    KeyFile(String),
    /// The release has a manifest but no signature beside it.
    NoSignature,
    /// The signature file has no line that fits, and one that cannot be read.
    MalformedSignature,
    /// A signature does not fit these manifest bytes: one of the two is
    /// damaged, or only half of a new pair is published.
    BadSignature,
    /// The signatures fit, and each names a key that is not pinned here.
    UnknownKey,
    /// The signed manifest does not parse as one.
    MalformedManifest(String),
    /// A field names something other than what this deploy expects.
    Field {
        /// Which.
        field: &'static str,
        /// What the manifest says.
        found: String,
        /// What the deploy expects.
        expected: String,
    },
    /// A quick build where only a release's package is taken.
    Quick(String),
    /// The programs need a newer glibc than this machine has.
    GlibcTooNew {
        /// The manifest's floor.
        needs: String,
        /// This machine's.
        has: String,
    },
    /// A program's name is not one a package may hold.
    BadName(String),
    /// A name stands twice.
    Duplicate(String),
    /// A program this deploy needs is not in the manifest.
    Missing(String),
    /// The release has a manifest but no archive beside it.
    NoArchive,
    /// The archive is not the size the manifest gives.
    ArchiveSize {
        /// The archive's size.
        found: u64,
        /// The manifest's.
        expected: u64,
    },
    /// The archive is not the bytes the manifest names.
    ArchiveDigest,
    /// An entry of the archive is not a plain file the manifest names.
    Entry(String),
    /// A program is not the size the manifest gives.
    ProgramSize(String),
    /// A program is not the bytes the manifest names.
    ProgramDigest(String),
    /// A program the manifest names is not in the archive.
    Absent(String),
    /// Reading or writing failed (a full disk, say).
    Io(String),
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoKeys => f.write_str("the pinned key file names no key"),
            Self::KeyFile(why) => write!(f, "the pinned key file: {why}"),
            Self::NoSignature => f.write_str("the manifest has no signature beside it"),
            Self::MalformedSignature => f.write_str("the signature cannot be read"),
            Self::BadSignature => f.write_str("the signature does not fit this manifest"),
            Self::UnknownKey => f.write_str("no pinned key signed this manifest"),
            Self::MalformedManifest(why) => write!(f, "the manifest does not parse: {why}"),
            Self::Field {
                field,
                found,
                expected,
            } => write!(f, "the manifest's {field} is {found:?}, not {expected:?}"),
            Self::Quick(version) => write!(
                f,
                "{version} is a quick build, which only a staging machine takes"
            ),
            Self::GlibcTooNew { needs, has } => {
                write!(f, "the programs need glibc {needs}; this machine has {has}")
            }
            Self::BadName(name) => write!(f, "{name:?} is not a program's name"),
            Self::Duplicate(name) => write!(f, "{name} stands twice"),
            Self::Missing(name) => write!(f, "the package has no {name}"),
            Self::NoArchive => f.write_str("the manifest has no archive beside it"),
            Self::ArchiveSize { found, expected } => {
                write!(f, "the archive has {found} bytes, not {expected}")
            }
            Self::ArchiveDigest => f.write_str("the archive is not the one the manifest names"),
            Self::Entry(why) => write!(f, "the archive holds {why}"),
            Self::ProgramSize(name) => write!(f, "{name} is not the size the manifest gives"),
            Self::ProgramDigest(name) => write!(f, "{name} is not the one the manifest names"),
            Self::Absent(name) => write!(f, "{name} is named but not in the archive"),
            Self::Io(why) => write!(f, "{why}"),
        }
    }
}

impl std::error::Error for Refused {}

/// What a deploy expects of a package.
#[derive(Clone, Copy, Debug)]
pub struct Expect<'a> {
    /// The tag being deployed, `v<version>`.
    pub tag: &'a str,
    /// The commit that tag names here, from git.
    pub commit: &'a str,
    /// The glibc this machine has (`getconf GNU_LIBC_VERSION`), or `None`
    /// where nothing runs the programs (the pipeline's own checks).
    pub glibc: Option<&'a str>,
    /// Whether a quick build may pass ([`is_quick`]). Only a folder an
    /// operator names (`baylee-deploy stage <rev> --from <dir>`) may hold
    /// one; a release never does, whoever signed it.
    pub quick: bool,
}

/// A package as downloaded: the manifest's bytes and, where they came, the
/// signature's and the archive.
#[derive(Clone, Copy, Debug)]
pub struct Package<'a> {
    /// The manifest's bytes.
    pub manifest: &'a [u8],
    /// The `.sig`'s, `None` where the release has none.
    pub signature: Option<&'a [u8]>,
    /// The archive, `None` where the release has none.
    pub archive: Option<&'a Path>,
}

/// The keys of a key file: one base64 Ed25519 public key a line, `#` lines
/// and blank lines ignored. Any other line refuses the whole file.
///
/// # Errors
/// [`Refused::KeyFile`] for a line that is not a key, a key of small order,
/// or too many; [`Refused::NoKeys`] for none.
pub fn parse_keys(text: &str) -> Result<Vec<VerifyingKey>, Refused> {
    let mut keys = Vec::new();
    for (at, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let key = public_key(line).ok_or_else(|| {
            Refused::KeyFile(format!(
                "line {} is not a base64 Ed25519 public key",
                at + 1
            ))
        })?;
        keys.push(key);
        if keys.len() > MOST_KEYS {
            return Err(Refused::KeyFile(format!("more than {MOST_KEYS} keys")));
        }
    }
    if keys.is_empty() {
        return Err(Refused::NoKeys);
    }
    Ok(keys)
}

/// One public key from its base64 text; never one of small order.
#[must_use]
pub fn public_key(text: &str) -> Option<VerifyingKey> {
    let bytes: [u8; 32] = STANDARD.decode(text.trim()).ok()?.try_into().ok()?;
    VerifyingKey::from_bytes(&bytes)
        .ok()
        .filter(|key| !key.is_weak())
}

/// A public key's base64 text, as a key file holds it.
#[must_use]
pub fn public_text(key: &VerifyingKey) -> String {
    STANDARD.encode(key.to_bytes())
}

/// The signing key a seed's base64 text holds (the secret's format).
#[must_use]
pub fn signing_key(seed_text: &str) -> Option<SigningKey> {
    let seed: [u8; 32] = STANDARD.decode(seed_text.trim()).ok()?.try_into().ok()?;
    Some(SigningKey::from_bytes(&seed))
}

/// A fresh seed from the system's generator, as base64 text.
///
/// # Errors
/// When the system has no entropy to give.
pub fn new_seed_text() -> Result<String, getrandom::Error> {
    let mut seed = [0u8; 32];
    getrandom::fill(&mut seed)?;
    let text = STANDARD.encode(seed);
    seed.fill(0);
    Ok(text)
}

/// The first key of all, of 17.12.2026, signs without its name. The
/// `baylee-deploy` of 0.5.4 reads nothing but one bare signature, and every
/// program that is ever offered a release signed by this key knows it. It goes
/// when the key leaves the repository's list. No other key may do the same: an
/// unnamed signature is held to this one alone.
const UNNAMED: &str = "jsX4+DJ38w5pu6PoG4W2oj4FxM56KNj/vANGei/rb1g=";

/// So many lines of a `.sig` file are read at most, and none longer than a
/// signature, a space and a key.
const MOST_SIGNATURES: usize = 8;
const LONGEST_LINE: usize = 88 + 1 + 44;

/// One line of a `.sig` file for `manifest`: the signature in base64 and,
/// after a space, the public key it was made with. The form is for good
/// (docs/releasing.md §"Rotating the server key"): the first programs of the
/// gateways in the field read it and are never replaced from here.
#[must_use]
pub fn sign(key: &SigningKey, manifest: &[u8]) -> String {
    sign_line(key, manifest, UNNAMED)
}

fn sign_line(key: &SigningKey, manifest: &[u8], unnamed: &str) -> String {
    let signature = STANDARD.encode(key.sign(manifest).to_bytes());
    match public_text(&key.verifying_key()) {
        name if name == unnamed => format!("{signature}\n"),
        name => format!("{signature} {name}\n"),
    }
}

/// Which of `keys` signed `manifest`, by its place in the list.
/// `verify_strict`, which also refuses the weak and malleable encodings a
/// lenient verifier lets through.
///
/// One line that fits is enough, whatever the others are: while the key
/// changes, a release is signed with the old one and the new, and each program
/// finds the one it knows. A name earns no trust. It says which pinned key the
/// line is held to, and, where none fits, whether the release is damaged or
/// signed by somebody this program does not know.
///
/// # Errors
/// [`Refused::MalformedSignature`], [`Refused::BadSignature`] or
/// [`Refused::UnknownKey`].
pub fn check_signature(
    manifest: &[u8],
    signature: &[u8],
    keys: &[VerifyingKey],
) -> Result<usize, Refused> {
    check_lines(manifest, signature, keys, UNNAMED)
}

fn check_lines(
    manifest: &[u8],
    signature: &[u8],
    keys: &[VerifyingKey],
    unnamed: &str,
) -> Result<usize, Refused> {
    let unnamed = public_key(unnamed);
    let read = |line: &[u8]| {
        let line = std::str::from_utf8(line).ok()?;
        let mut words = line.split_ascii_whitespace();
        let bytes = STANDARD.decode(words.next()?).ok()?.try_into().ok()?;
        let by = words.next().map_or(unnamed, public_key)?;
        let whole = words.next().is_none();
        whole.then(|| (Signature::from_bytes(&bytes), by))
    };
    let lines: Vec<_> = signature
        .split(|byte| *byte == b'\n')
        .map(<[u8]>::trim_ascii)
        .filter(|line| !line.is_empty())
        .take(MOST_SIGNATURES)
        .map(|line| (line.len() <= LONGEST_LINE).then(|| read(line)).flatten())
        .collect();
    let fits =
        |(signature, by): &(Signature, VerifyingKey)| by.verify_strict(manifest, signature).is_ok();
    let known = |by: &VerifyingKey| keys.iter().position(|key| key == by);
    let signed = lines.iter().flatten().filter(|line| fits(line));
    if let Some(at) = signed.filter_map(|(_, by)| known(by)).min() {
        return Ok(at);
    }
    // An unnamed line is of a key every program knows that meets one.
    let foreign = |line: &(Signature, VerifyingKey)| {
        Some(line.1) != unnamed && known(&line.1).is_none() && fits(line)
    };
    Err(if lines.is_empty() || lines.contains(&None) {
        Refused::MalformedSignature
    } else if lines.iter().flatten().all(foreign) {
        Refused::UnknownKey
    } else {
        Refused::BadSignature
    })
}

/// The whole check a deploy makes, and the programs written to `dest`, a
/// directory that must not exist yet. Nothing of the manifest is read
/// before its signature verifies, and nothing of the archive before its
/// digest matches the signed one.
///
/// # Errors
/// The first [`Refused`]; `dest` is removed again.
pub fn verify(
    package: &Package<'_>,
    keys: &[VerifyingKey],
    expect: &Expect<'_>,
    dest: &Path,
) -> Result<Manifest, Refused> {
    if keys.is_empty() {
        return Err(Refused::NoKeys);
    }
    let signature = package.signature.ok_or(Refused::NoSignature)?;
    check_signature(package.manifest, signature, keys)?;
    check_signed(package, expect, dest)
}

/// Everything [`verify`] checks after the signature: what the pipeline
/// asks of a package before it signs it, and with a key of its own before
/// it uploads one (`baylee-server-package selftest`).
///
/// # Errors
/// The first [`Refused`]; `dest` is removed again.
pub fn check_signed(
    package: &Package<'_>,
    expect: &Expect<'_>,
    dest: &Path,
) -> Result<Manifest, Refused> {
    let manifest: Manifest = serde_json::from_slice(package.manifest)
        .map_err(|e| Refused::MalformedManifest(e.to_string()))?;
    check_fields(&manifest, expect, &PROGRAMS)?;
    let archive = package.archive.ok_or(Refused::NoArchive)?;
    unpack_only(archive, &manifest, dest, None)?;
    Ok(manifest)
}

/// The manifest alone, checked as [`verify`] checks it (the signature before
/// a byte is parsed, then every field), for a gateway that fetches its own
/// package: it knows no commit to expect, since a self-built one may stand
/// past the tag, so tag, version and signature decide and the signed commit
/// is taken over. `needs` are the programs it wants of the package.
///
/// # Errors
/// The first [`Refused`].
pub fn signed_manifest(
    manifest: &[u8],
    signature: &[u8],
    keys: &[VerifyingKey],
    tag: &str,
    glibc: Option<&str>,
    needs: &[&str],
) -> Result<Manifest, Refused> {
    if keys.is_empty() {
        return Err(Refused::NoKeys);
    }
    check_signature(manifest, signature, keys)?;
    let manifest: Manifest =
        serde_json::from_slice(manifest).map_err(|e| Refused::MalformedManifest(e.to_string()))?;
    let commit = manifest.commit.clone();
    let expect = Expect {
        tag,
        commit: &commit,
        glibc,
        quick: false,
    };
    check_fields(&manifest, &expect, needs)?;
    Ok(manifest)
}

/// Unpacks `archive` as [`verify`] does, every byte of it held to the checked
/// `manifest`, and writes only the programs in `keep` to `dest` (all of it
/// for `None`), a directory that must not exist yet.
///
/// # Errors
/// The first [`Refused`]; `dest` is removed again.
pub fn unpack_only(
    archive: &Path,
    manifest: &Manifest,
    dest: &Path,
    keep: Option<&[&str]>,
) -> Result<(), Refused> {
    let unpacked = unpack(archive, manifest, dest, keep);
    if unpacked.is_err() {
        let _ = fs::remove_dir_all(dest);
    }
    unpacked
}

fn field(field: &'static str, found: &str, expected: &str) -> Result<(), Refused> {
    if found == expected {
        Ok(())
    } else {
        Err(Refused::Field {
            field,
            found: found.to_owned(),
            expected: expected.to_owned(),
        })
    }
}

/// The manifest against what the deploy expects, and its names and digests
/// against what a package may hold; `needs` is what it must.
fn check_fields(manifest: &Manifest, expect: &Expect<'_>, needs: &[&str]) -> Result<(), Refused> {
    field("kind", &manifest.kind, KIND)?;
    field("schema", &manifest.schema.to_string(), &SCHEMA.to_string())?;
    field("repository", &manifest.repository, REPOSITORY)?;
    if !expect.quick && (is_quick(&manifest.version) || is_quick(&manifest.tag)) {
        return Err(Refused::Quick(manifest.version.clone()));
    }
    field("tag", &manifest.tag, expect.tag)?;
    field(
        "version",
        &manifest.version,
        expect.tag.strip_prefix('v').unwrap_or_default(),
    )?;
    if !valid_version(&manifest.version) {
        return Err(Refused::Field {
            field: "version",
            found: manifest.version.clone(),
            expected: "a version".into(),
        });
    }
    field("commit", &manifest.commit, expect.commit)?;
    if !is_hex(&manifest.commit, 40) {
        return Err(Refused::Field {
            field: "commit",
            found: manifest.commit.clone(),
            expected: "40 lowercase hex digits".into(),
        });
    }
    field("target", &manifest.target, TARGET)?;
    let floor = glibc(&manifest.glibc).ok_or_else(|| Refused::Field {
        field: "glibc",
        found: manifest.glibc.clone(),
        expected: "a glibc version".into(),
    })?;
    if let Some(has) = expect.glibc {
        let ok = glibc(has).is_some_and(|has| floor <= has);
        if !ok {
            return Err(Refused::GlibcTooNew {
                needs: manifest.glibc.clone(),
                has: has.to_owned(),
            });
        }
    }
    field(
        "archive name",
        &manifest.archive.name,
        &Names::of(&manifest.version).archive,
    )?;
    digest_shape(&manifest.archive.sha256, "archive")?;
    if manifest.programs.len() > MOST_ENTRIES || manifest.engine_profiles.len() > MOST_ENTRIES {
        return Err(Refused::Entry(format!(
            "more than {MOST_ENTRIES} programs or profiles"
        )));
    }
    let mut names = BTreeSet::new();
    let mut total = 0_u64;
    for program in &manifest.programs {
        if !program_name(&program.name) {
            return Err(Refused::BadName(program.name.clone()));
        }
        if !names.insert(program.name.as_str()) {
            return Err(Refused::Duplicate(program.name.clone()));
        }
        digest_shape(&program.sha256, &program.name)?;
        if program.size > MOST_PROGRAM_BYTES {
            return Err(Refused::ProgramSize(program.name.clone()));
        }
        total = total.saturating_add(program.size);
    }
    total = total.saturating_add(check_trees(manifest, &names)?);
    if total > MOST_UNPACKED_BYTES {
        return Err(Refused::Entry(format!(
            "programs and trees of {total} bytes together"
        )));
    }
    for needed in needs {
        if !names.contains(*needed) {
            return Err(Refused::Missing((*needed).to_owned()));
        }
    }
    for profile in &manifest.engine_profiles {
        if !names.contains(profile.program.as_str()) {
            return Err(Refused::Missing(profile.program.clone()));
        }
        digest_shape(&profile.sha256, &profile.variant)?;
    }
    Ok(())
}

/// The trees' names and paths, and their files' bytes together.
fn check_trees(manifest: &Manifest, programs: &BTreeSet<&str>) -> Result<u64, Refused> {
    if manifest.trees.len() > MOST_ENTRIES {
        return Err(Refused::Entry(format!("more than {MOST_ENTRIES} trees")));
    }
    let mut trees = BTreeSet::new();
    let mut total = 0_u64;
    for tree in &manifest.trees {
        if !program_name(&tree.name) || programs.contains(tree.name.as_str()) {
            return Err(Refused::BadName(tree.name.clone()));
        }
        if !trees.insert(tree.name.as_str()) {
            return Err(Refused::Duplicate(tree.name.clone()));
        }
        if tree.files.len() > MOST_TREE_FILES {
            return Err(Refused::Entry(format!(
                "a tree of more than {MOST_TREE_FILES} files"
            )));
        }
        let mut paths = BTreeSet::new();
        for file in &tree.files {
            let path = format!("{}/{}", tree.name, file.name);
            if !tree_path(&file.name) {
                return Err(Refused::BadName(path));
            }
            if !paths.insert(file.name.as_str()) {
                return Err(Refused::Duplicate(path));
            }
            digest_shape(&file.sha256, &path)?;
            if file.size > MOST_PROGRAM_BYTES {
                return Err(Refused::ProgramSize(path));
            }
            total = total.saturating_add(file.size);
        }
        // A file and a directory of one name cannot both be written out.
        for file in &tree.files {
            let mut at = file.name.as_str();
            while let Some((parent, _)) = at.rsplit_once('/') {
                if paths.contains(parent) {
                    return Err(Refused::Duplicate(format!("{}/{parent}", tree.name)));
                }
                at = parent;
            }
        }
    }
    Ok(total)
}

/// A path inside a tree: one to [`MOST_TREE_DEPTH`] parts parted by `/`,
/// each `[A-Za-z0-9_-][A-Za-z0-9._-]*` of at most 128 bytes: no `.` or `..`,
/// no hidden file, no absolute path, nothing a shell or URL reads otherwise.
#[must_use]
pub fn tree_path(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    (1..=MOST_TREE_DEPTH).contains(&parts.len())
        && parts.iter().all(|part| {
            let mut bytes = part.bytes();
            part.len() <= 128
                && bytes
                    .next()
                    .is_some_and(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
                && bytes.all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        })
}

fn digest_shape(digest: &str, of: &str) -> Result<(), Refused> {
    if is_hex(digest, 64) {
        Ok(())
    } else {
        Err(Refused::MalformedManifest(format!(
            "{of}'s SHA-256 is not 64 lowercase hex digits"
        )))
    }
}

fn is_hex(text: &str, len: usize) -> bool {
    text.len() == len
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `[a-z0-9][a-z0-9-]*`, at most 64: what a program's file name may be.
#[must_use]
pub fn program_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    name.len() <= 64
        && bytes
            .next()
            .is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// `1.2.3` and `SemVer`'s pre-release and build parts (`0.4.2-beta.o1`): the
/// release workflow's own rule for a version.
#[must_use]
pub fn valid_version(version: &str) -> bool {
    let core_end = version.find(['-', '+']).unwrap_or(version.len());
    let (core, rest) = version.split_at(core_end);
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
        && rest
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'+' | b'.'))
        && version.len() <= 64
}

/// A glibc version, `2.35` or `glibc 2.35` (`getconf GNU_LIBC_VERSION`), as
/// numbers compared part by part.
#[must_use]
pub fn glibc(text: &str) -> Option<Vec<u32>> {
    let text = text.trim();
    let text = text.strip_prefix("glibc ").unwrap_or(text);
    let parts: Option<Vec<u32>> = text.split('.').map(|p| p.parse().ok()).collect();
    parts.filter(|p| p.len() >= 2)
}

/// Lowercase hex, as `sha256sum` prints a digest.
#[must_use]
pub fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::with_capacity(64), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

/// The SHA-256 of `bytes`, lowercase hex.
#[must_use]
pub fn digest(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// A file's SHA-256 and size, read once.
///
/// # Errors
/// The read's.
pub fn file_id(path: &Path) -> io::Result<(String, u64)> {
    let mut file = fs::File::open(path)?;
    let mut sha = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    let mut size = 0_u64;
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        sha.update(&buf[..n]);
        size += n as u64;
    }
    let digest: [u8; 32] = sha.finalize().into();
    Ok((hex(&digest), size))
}

fn io_refusal(what: &str) -> impl Fn(io::Error) -> Refused + '_ {
    move |e| Refused::Io(format!("{what}: {e}"))
}

/// Checks the archive's size and digest, then writes every program and
/// every tree's file it holds to a new `dest`, each held to the manifest as
/// it is written: programs at the top, a tree's files under `dest/<tree>/`.
/// With `keep`, any other file is read and held to the manifest all the same,
/// and not written.
fn unpack(
    archive: &Path,
    manifest: &Manifest,
    dest: &Path,
    keep: Option<&[&str]>,
) -> Result<(), Refused> {
    let mut file = fs::File::open(archive).map_err(io_refusal("opening the archive"))?;
    let meta = file.metadata().map_err(io_refusal("reading the archive"))?;
    if !meta.is_file() {
        return Err(Refused::NoArchive);
    }
    if meta.len() != manifest.archive.size {
        return Err(Refused::ArchiveSize {
            found: meta.len(),
            expected: manifest.archive.size,
        });
    }
    // The digest of the open file, then the same file from its start: the
    // name cannot be pointed at other bytes in between.
    let mut sha = Sha256::new();
    io::copy(&mut (&mut file).take(meta.len()), &mut HashWriter(&mut sha))
        .map_err(io_refusal("reading the archive"))?;
    let digest: [u8; 32] = sha.finalize().into();
    if hex(&digest) != manifest.archive.sha256 {
        return Err(Refused::ArchiveDigest);
    }
    file.rewind().map_err(io_refusal("reading the archive"))?;

    create_private_dir(dest).map_err(io_refusal("making the unpack directory"))?;
    let wanted = files_of(manifest);
    let mut seen = BTreeSet::new();
    let gz = flate2::read::GzDecoder::new(io::BufReader::new(file));
    let mut tar = tar::Archive::new(gz);
    let entries = tar
        .entries()
        .map_err(|e| Refused::Entry(format!("no tar stream ({e})")))?;
    for entry in entries {
        let mut entry = entry.map_err(|e| Refused::Entry(format!("a broken entry ({e})")))?;
        if entry.header().entry_type() != tar::EntryType::Regular {
            return Err(Refused::Entry(format!(
                "an entry of type {:?}",
                entry.header().entry_type()
            )));
        }
        let path = entry
            .path()
            .map_err(|e| Refused::Entry(format!("an unreadable name ({e})")))?
            .into_owned();
        let parts: Option<Vec<&str>> = path
            .components()
            .map(|part| match part {
                Component::Normal(part) => part.to_str(),
                _ => None,
            })
            .collect();
        let Some(name) = parts.map(|parts| parts.join("/")).filter(|n| !n.is_empty()) else {
            return Err(Refused::Entry(format!(
                "{} (not a plain path)",
                path.display()
            )));
        };
        let Some(&(want, mode)) = wanted.get(&name) else {
            return Err(Refused::Entry(format!(
                "{name}, which the manifest does not name"
            )));
        };
        if !seen.insert(name.clone()) {
            return Err(Refused::Duplicate(name));
        }
        if entry.size() != want.size {
            return Err(Refused::ProgramSize(name));
        }
        let kept = keep.is_none_or(|keep| keep.contains(&name.as_str()));
        let mut sha = Sha256::new();
        let bytes = (&mut entry).take(want.size);
        // Directories only this unpack made: the archive holds no link and
        // `dest` was empty, so nothing on the way points elsewhere.
        let cut = |e| Refused::Entry(format!("{name} cut short ({e})"));
        let copied = if kept {
            let out = dest.join(&name);
            if let Some(parent) = out.parent().filter(|p| *p != dest) {
                fs::create_dir_all(parent).map_err(io_refusal("making a tree's directory"))?;
            }
            let mut written = create_file(&out, mode).map_err(io_refusal("writing a file"))?;
            let copied = copy(bytes, &mut Tee(&mut written, &mut sha)).map_err(cut)?;
            written.sync_all().map_err(io_refusal("writing a file"))?;
            copied
        } else {
            copy(bytes, &mut HashWriter(&mut sha)).map_err(cut)?
        };
        if copied != want.size {
            return Err(Refused::ProgramSize(name));
        }
        let digest: [u8; 32] = sha.finalize().into();
        if hex(&digest) != want.sha256 {
            return Err(Refused::ProgramDigest(name));
        }
    }
    for name in wanted.keys() {
        if !seen.contains(name) {
            return Err(Refused::Absent(name.clone()));
        }
    }
    Ok(())
}

/// Every file the archive must hold, by its path in it: a program at the
/// top, a tree's file under its tree; and the mode it is written with.
fn files_of(manifest: &Manifest) -> BTreeMap<String, (&FileId, u32)> {
    let programs = manifest.programs.iter();
    let mut wanted: BTreeMap<_, _> = programs
        .map(|program| (program.name.clone(), (program, 0o755)))
        .collect();
    for tree in &manifest.trees {
        for file in &tree.files {
            wanted.insert(format!("{}/{}", tree.name, file.name), (file, 0o644));
        }
    }
    wanted
}

fn copy(mut from: impl io::Read, to: &mut impl io::Write) -> io::Result<u64> {
    io::copy(&mut from, to)
}

struct HashWriter<'a>(&'a mut Sha256);

impl io::Write for HashWriter<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.update(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

struct Tee<'a>(&'a mut fs::File, &'a mut Sha256);

impl io::Write for Tee<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let n = self.0.write(buf)?;
        self.1.update(&buf[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

/// A directory only its owner may enter; one that exists already is an
/// error, so nothing of an earlier attempt is taken for this one.
///
/// # Errors
/// The creation's.
pub fn create_private_dir(dir: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(dir)
}

fn create_file(path: &Path, mode: u32) -> io::Result<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, mode);
    #[cfg(not(unix))]
    let _ = mode;
    options.open(path)
}

/// What the pipeline built, for [`pack`].
#[derive(Clone, Debug)]
pub struct Built<'a> {
    /// Where the programs are (`target/release`).
    pub programs: &'a Path,
    /// The workspace version.
    pub version: &'a str,
    /// The commit built, 40 lowercase hex digits.
    pub commit: &'a str,
    /// The newest glibc the programs may need: [`GLIBC`] where the release
    /// builds them, the machine's own where a quick build is made.
    pub glibc: &'a str,
    /// The workflow run (`GITHUB_RUN_ID`), or empty.
    pub run: &'a str,
    /// `rustc -vV`.
    pub rustc: &'a str,
    /// Each engine variant's name, program and merged profile.
    pub profiles: &'a [(&'a str, &'a str, &'a Path)],
    /// Each static tree's name ([`TREES`]) and directory.
    pub trees: &'a [(&'a str, &'a Path)],
}

/// One archive entry: a plain file at `mode`, owned by nobody in particular,
/// dated 1970, its path a GNU long name where it needs one.
fn append<W: io::Write>(
    tar: &mut tar::Builder<W>,
    name: &str,
    path: &Path,
    mode: u32,
) -> io::Result<FileId> {
    let (sha256, size) = file_id(path)?;
    let mut header = tar::Header::new_gnu();
    header.set_entry_type(tar::EntryType::Regular);
    header.set_size(size);
    header.set_mode(mode);
    header.set_mtime(0);
    header.set_uid(0);
    header.set_gid(0);
    tar.append_data(&mut header, name, fs::File::open(path)?.take(size))?;
    Ok(FileId {
        name: name.to_owned(),
        sha256,
        size,
    })
}

/// Every plain file under `dir`, by its path inside it, in byte order. A
/// link, a device or a name [`tree_path`] refuses stops the packing: a deploy
/// would refuse the package.
fn tree_files(dir: &Path) -> io::Result<Vec<(String, std::path::PathBuf)>> {
    let mut found = Vec::new();
    let mut pending = vec![(String::new(), dir.to_path_buf())];
    while let Some((prefix, at)) = pending.pop() {
        for entry in fs::read_dir(&at)? {
            let entry = entry?;
            let name = entry.file_name().into_string().map_err(|name| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("{} is not UTF-8", name.display()),
                )
            })?;
            let rel = if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            };
            let kind = entry.file_type()?;
            if kind.is_dir() {
                pending.push((rel, entry.path()));
            } else if kind.is_file() && tree_path(&rel) {
                found.push((rel, entry.path()));
            } else {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!(
                        "{}: not a plain file with a plain name",
                        entry.path().display()
                    ),
                ));
            }
        }
    }
    found.sort();
    if found.len() > MOST_TREE_FILES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{} holds more than {MOST_TREE_FILES} files", dir.display()),
        ));
    }
    Ok(found)
}

/// Writes the archive and the unsigned manifest into `out`, a directory
/// that must not exist yet, and answers the manifest's bytes: the programs
/// (mode 0755) in the order of [`PROGRAMS`], then each tree's files (0644)
/// under `<tree>/` in byte order.
///
/// # Errors
/// A read or write that failed, or a version, commit or tree no deploy
/// would take.
pub fn pack(built: &Built<'_>, out: &Path) -> io::Result<Vec<u8>> {
    let invalid = |what: &str| io::Error::new(io::ErrorKind::InvalidInput, what.to_owned());
    if !valid_version(built.version) {
        return Err(invalid("not a version"));
    }
    if !is_hex(built.commit, 40) {
        return Err(invalid("not a full lowercase commit"));
    }
    if glibc(built.glibc).is_none() {
        return Err(invalid("not a glibc version"));
    }
    if built
        .trees
        .iter()
        .any(|(name, _)| !program_name(name) || PROGRAMS.contains(name))
    {
        return Err(invalid("not a tree's name"));
    }
    let names = Names::of(built.version);
    fs::create_dir(out)?;
    let archive = out.join(&names.archive);
    let mut programs = Vec::new();
    let mut trees = Vec::new();
    {
        let file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&archive)?;
        // A quick build goes to one machine once: packing it well would take
        // longer than sending it.
        let level = if is_quick(built.version) {
            flate2::Compression::fast()
        } else {
            flate2::Compression::default()
        };
        let gz = flate2::write::GzEncoder::new(file, level);
        let mut tar = tar::Builder::new(gz);
        for name in PROGRAMS {
            programs.push(append(&mut tar, name, &built.programs.join(name), 0o755)?);
        }
        for (tree, dir) in built.trees {
            let mut files = Vec::new();
            for (rel, path) in tree_files(dir)? {
                let mut id = append(&mut tar, &format!("{tree}/{rel}"), &path, 0o644)?;
                id.name = rel;
                files.push(id);
            }
            trees.push(Tree {
                name: (*tree).to_owned(),
                files,
            });
        }
        let gz = tar.into_inner()?;
        gz.finish()?.sync_all()?;
    }
    let (sha256, size) = file_id(&archive)?;
    let mut engine_profiles = Vec::new();
    for (variant, program, path) in built.profiles {
        let (sha256, size) = file_id(path)?;
        engine_profiles.push(ProfileId {
            variant: (*variant).to_owned(),
            program: (*program).to_owned(),
            sha256,
            size,
        });
    }
    let manifest = Manifest {
        kind: KIND.into(),
        schema: SCHEMA,
        repository: REPOSITORY.into(),
        tag: format!("v{}", built.version),
        version: built.version.into(),
        commit: built.commit.into(),
        target: TARGET.into(),
        glibc: built.glibc.into(),
        run: built.run.into(),
        rustc: built.rustc.into(),
        archive: FileId {
            name: names.archive.clone(),
            sha256,
            size,
        },
        programs,
        engine_profiles,
        trees,
    };
    let mut bytes = serde_json::to_vec_pretty(&manifest).map_err(io::Error::other)?;
    bytes.push(b'\n');
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(out.join(&names.manifest))?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    Ok(bytes)
}
