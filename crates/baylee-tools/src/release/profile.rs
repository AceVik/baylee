//! The client's profile as a release asset (`docs/releasing.md` §"The client's
//! profile"): what a profiled row built from, the checksum beside the profile, and
//! the release notes' section on rebuilding the release.
//!
//! `pgo client ship` writes [`RECORD`] beside the binaries it stands: the profile's
//! name and SHA-256 and the exact compiler of that build. The row hands it on as
//! an artifact of its own, so its packages stay as they are. The notes job reads
//! the records with `release profile-notes`, checks each profile in the release
//! against its record, writes its `.sha256` and prints the section. Another
//! compiler version changes every symbol, so a rebuild needs this very one, and
//! only the row that built knows it: every job asks for `stable` by itself, and
//! on 27.11.2026 that was 1.100.1 on the runners and 1.100.0 on the Mac.

use super::artifacts::{checksum, digest};
use super::mobile;
use super::policy::TARGETS;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
};

/// What `pgo client ship` writes beside the binaries it stands.
pub(crate) const RECORD: &str = "profile-build.json";

/// What a release row without a client profile and without `dsymutil` (the
/// Linux and Windows arm rows) builds on top of `dist`, each as a `--config`
/// (`client-packages.yml`): the renderer's two largest crates at three
/// codegen units, so its rebuilding command names them.
pub(super) const UNPROFILED_UNITS: [&str; 2] = [
    "profile.dist.package.baylee-client.codegen-units=3",
    "profile.dist.package.baylee-client-table.codegen-units=3",
];

/// The compiler of a build, from `rustc -vV`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Toolchain {
    release: String,
    commit_hash: String,
    commit_date: String,
    llvm: String,
}

impl Toolchain {
    fn parse(verbose: &str) -> Result<Self> {
        let field = |name: &str| {
            verbose
                .lines()
                .find_map(|line| line.strip_prefix(name)?.strip_prefix(": "))
                .map(|value| value.trim().to_owned())
                .with_context(|| format!("rustc -vV names no {name}"))
        };
        Ok(Self {
            release: field("release")?,
            commit_hash: field("commit-hash")?,
            commit_date: field("commit-date")?,
            llvm: field("LLVM version")?,
        })
    }

    /// As `rustc -V` names it: `1.100.1 (20ddd0171 2026-11-25)`.
    fn named(&self) -> String {
        let short: String = self.commit_hash.chars().take(9).collect();
        format!("{} (`{short} {}`)", self.release, self.commit_date)
    }
}

/// What one profiled row built from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Build {
    schema: u32,
    target: String,
    /// The row's variant (`v2`, the fallback for older x86-64 CPUs), empty for
    /// the main line. A variant builds from its target's profile: the counts
    /// are the same program's, and a profile applies across `-Ctarget-cpu`
    /// (§"The client's profile").
    #[serde(default, skip_serializing_if = "String::is_empty")]
    variant: String,
    profile: String,
    sha256: String,
    rustc: Toolchain,
}

/// Writes [`RECORD`] into `to`: the row built `target` (in `variant`, empty
/// for the main line) from `profile` with the compiler `rustc -vV` describes.
pub(crate) fn record(
    profile: &Path,
    target: &str,
    variant: &str,
    rustc_verbose: &str,
    to: &Path,
) -> Result<()> {
    let name = profile
        .file_name()
        .and_then(|name| name.to_str())
        .context("a profile names a file")?;
    let build = Build {
        schema: 1,
        target: target.to_owned(),
        variant: variant.to_owned(),
        profile: name.to_owned(),
        sha256: digest(profile)?,
        rustc: Toolchain::parse(rustc_verbose)?,
    };
    fs::write(
        to.join(RECORD),
        format!("{}\n", serde_json::to_string_pretty(&build)?),
    )?;
    Ok(())
}

/// How the notes call a target's client.
fn label(target: &str) -> &str {
    match target {
        "aarch64-apple-darwin" => "Apple silicon",
        "x86_64-apple-darwin" => "Intel Mac",
        "x86_64-pc-windows-msvc" => "Windows x64",
        "aarch64-pc-windows-msvc" => "Windows on Arm",
        "x86_64-unknown-linux-gnu" => "Linux x86-64",
        "aarch64-unknown-linux-gnu" => "Linux Arm",
        other => other,
    }
}

/// Every [`RECORD`] under `builds`, one artifact a folder.
fn records(builds: &Path) -> Result<Vec<(PathBuf, Build)>> {
    let mut found = Vec::new();
    if !builds.exists() {
        return Ok(found);
    }
    let mut folders = vec![builds.to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder)? {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                folders.push(path);
            } else if entry.file_name() == RECORD {
                let build: Build = serde_json::from_slice(&fs::read(&path)?)
                    .with_context(|| format!("reading {}", path.display()))?;
                found.push((path, build));
            }
        }
    }
    found.sort_by(|a, b| (&a.1.target, &a.1.variant).cmp(&(&b.1.target, &b.1.variant)));
    Ok(found)
}

/// The profiles among `out`'s files.
fn profiles(out: &Path) -> Result<BTreeSet<String>> {
    let mut found = BTreeSet::new();
    for entry in fs::read_dir(out)? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if name.ends_with(".profdata") {
            found.insert(name);
        }
    }
    Ok(found)
}

/// `release profile-notes OUT BUILDS COMMIT TAG`: checks every profile in `out`
/// against the record of the row that built from it, writes its `.sha256`, and
/// answers the notes' section on rebuilding. `commit` is the profile's commit,
/// empty for a release without one, which must then carry no profile and gets
/// no section.
pub(super) fn notes(out: &Path, builds: &Path, commit: &str, tag: &str) -> Result<String> {
    let records = records(builds)?;
    let attached = profiles(out)?;
    if commit.is_empty() {
        ensure!(
            records.is_empty() && attached.is_empty(),
            "a release without a profile carries one: {attached:?}, records {:?}",
            records.iter().map(|(path, _)| path).collect::<Vec<_>>()
        );
        return Ok(String::new());
    }
    ensure!(
        commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit()),
        "not a commit: {commit}"
    );
    ensure!(
        !records.is_empty(),
        "the release builds from the profile of {commit}, and no row says it did"
    );
    // A row is its target and variant; the main line and its variant build
    // from the one profile of their target, every other row from its own.
    let mut named = BTreeSet::new();
    let mut rows = BTreeSet::new();
    for (path, build) in &records {
        ensure!(
            build.schema == 1,
            "{}: schema {}",
            path.display(),
            build.schema
        );
        ensure!(
            TARGETS.iter().any(|(target, _)| *target == build.target),
            "{}: no package target {}",
            path.display(),
            build.target
        );
        let expected = format!("client-{}-{commit}.profdata", build.target);
        ensure!(
            build.profile == expected,
            "{}: the row built from {}, not {expected}",
            path.display(),
            build.profile
        );
        ensure!(
            rows.insert((build.target.as_str(), build.variant.as_str())),
            "two records for the {} row",
            row_label(build)
        );
        named.insert(build.profile.clone());
        let file = out.join(&build.profile);
        ensure!(
            fs::symlink_metadata(&file).is_ok_and(|meta| meta.file_type().is_file()),
            "the release lacks {}, which its {} row built from",
            build.profile,
            build.target
        );
        let sha = digest(&file)?;
        ensure!(
            sha == build.sha256,
            "{} is not the profile the {} row built from ({sha}, the row says {})",
            build.profile,
            build.target,
            build.sha256
        );
        fs::write(
            out.join(format!("{}.sha256", build.profile)),
            checksum(&sha, &build.profile),
        )?;
    }
    if let Some(stray) = attached.difference(&named).next() {
        bail!("{stray} is in the release, and no row built from it");
    }
    Ok(section(&records, commit, tag))
}

/// A row as the notes call it: its target's client, and its variant.
fn row_label(build: &Build) -> String {
    if build.variant.is_empty() {
        label(&build.target).to_owned()
    } else {
        format!("{} (`-{}`)", label(&build.target), build.variant)
    }
}

fn section(records: &[(PathBuf, Build)], commit: &str, tag: &str) -> String {
    let builds: Vec<&Build> = records.iter().map(|(_, build)| build).collect();
    // One profile a target, which its variant shares: each is named once.
    let mut seen = BTreeSet::new();
    let shared: Vec<&Build> = builds
        .iter()
        .copied()
        .filter(|build| seen.insert(build.profile.as_str()))
        .collect();
    let labels: Vec<&str> = shared.iter().map(|build| label(&build.target)).collect();
    let files: Vec<String> = shared
        .iter()
        .map(|build| format!("`{}`, SHA-256 `{}`", build.profile, build.sha256))
        .collect();
    let mut text = String::from("## Rebuilding this release\n\n");
    if let [file] = files.as_slice() {
        let _ = write!(
            text,
            "The {} client is built with profile-guided optimisation, so rebuilding it \
             needs its profile. The profile is attached: {file}. It holds only call counts \
             from the synthetic training scenes of `cargo tools pgo client`, and no player \
             data.\n\n",
            labels[0]
        );
    } else {
        let _ = write!(
            text,
            "The {} clients are built with profile-guided optimisation, so rebuilding them \
             needs their profiles. The profiles are attached: {}. They hold only call counts \
             from the synthetic training scenes of `cargo tools pgo client`, and no player \
             data.\n\n",
            and(&labels),
            files.join("; ")
        );
    }
    let _ = writeln!(text, "- Source: commit `{commit}` (tag `{tag}`).");
    let toolchains: BTreeSet<String> = builds.iter().map(|build| build.rustc.named()).collect();
    if toolchains.len() == 1 {
        let _ = writeln!(
            text,
            "- Toolchain: Rust {} with `llvm-tools`. Another compiler version changes every \
             symbol, and the profile then matches nothing.",
            builds[0].rustc.named()
        );
    } else {
        let each: Vec<String> = builds
            .iter()
            .map(|build| {
                format!(
                    "Rust {} for the {} client",
                    build.rustc.named(),
                    row_label(build)
                )
            })
            .collect();
        let _ = writeln!(
            text,
            "- Toolchain: {}, each with `llvm-tools`. Another compiler version changes every \
             symbol, and a profile then matches nothing.",
            each.join("; ")
        );
    }
    text.push_str(
        "- Environment: as in `.github/workflows/client-packages.yml` (`BAYLEE_RELEASE_BUILD=1` \
         and the two public report URLs).\n",
    );
    for build in &builds {
        let variant = if build.variant.is_empty() {
            String::new()
        } else {
            format!(
                ", with that row's `BAYLEE_TARGET_VARIANT={}` and `-Ctarget-cpu`",
                build.variant
            )
        };
        let _ = writeln!(
            text,
            "- {}: `cargo tools pgo client ship <profile> --target {}`{variant}, then `cargo tools \
             package client target/{}/dist …`.",
            row_label(build),
            build.target,
            build.target
        );
    }
    let units: Vec<String> = UNPROFILED_UNITS
        .iter()
        .map(|setting| format!("--config {setting}"))
        .collect();
    let _ = write!(
        text,
        "- Every other row: `cargo build-client --profile dist --target <triple>`, the Linux \
         and Windows ones with `{}`.\n\n\
         Bit-for-bit identical archives are not verified yet. The build stamp names the CI run, \
         and paths, timestamps and signatures still differ (`docs/releasing.md`).\n",
        units.join(" ")
    );
    text
}

/// `a`, `a and b`, `a, b and c`.
fn and(words: &[&str]) -> String {
    match words {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// A checksum or signature alone is not a reason to publish a file. Only
/// desktop targets publish their profiles; the mobile profiles stay private.
fn desktop_asset(name: &str) -> bool {
    let file = name
        .strip_suffix(".sha256")
        .or_else(|| name.strip_suffix(".sig"))
        .unwrap_or(name);
    if let Some(profile) = file.strip_suffix(".profdata") {
        return profile
            .strip_prefix("client-")
            .and_then(|name| name.rsplit_once('-'))
            .is_some_and(|(target, commit)| {
                TARGETS.iter().any(|(known, _)| *known == target)
                    && commit.len() == 40
                    && commit.bytes().all(|b| b.is_ascii_hexdigit())
            });
    }
    // The updater and the case-sensitive GitHub URLs require the exact spelling.
    [
        ("baylee-client-", ".zip"),
        ("baylee-client-", ".tar.gz"),
        ("Baylee-", ".dmg"),
        ("Baylee-", ".exe"),
        ("Baylee-", ".AppImage"),
        ("baylee_", ".deb"),
    ]
    .iter()
    .any(|(prefix, suffix)| file.starts_with(prefix) && file.ends_with(suffix))
}

/// What `publish` uploads, one path a line. `out` is named as given, so the
/// lines are paths in the job that reads them.
pub(super) fn assets(out: &Path, given: &str) -> Result<String> {
    let mut names = BTreeSet::new();
    let mut mobile_files = BTreeSet::new();
    for entry in fs::read_dir(out)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if !entry.file_type()?.is_file() {
            continue;
        }
        if mobile::candidate(&name) {
            mobile_files.insert(name);
        } else if desktop_asset(&name) {
            ensure!(
                !name.contains(char::is_whitespace),
                "a file name with a space: {name:?}"
            );
            names.insert(name);
        }
    }
    mobile::verify_assets(out, &mobile_files)?;
    names.append(&mut mobile_files);
    ensure!(!names.is_empty(), "nothing to publish in {}", out.display());
    let given = given.trim_end_matches('/');
    let mut list = String::new();
    for name in &names {
        let _ = writeln!(list, "{given}/{name}");
    }
    Ok(list)
}
