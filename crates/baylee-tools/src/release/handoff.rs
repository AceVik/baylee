//! Pass a package row's compiled programs between the jobs of one run
//! (`client-packages.yml`). The local engine and the renderer of a row are
//! built side by side, each on a runner of its own, and `package` packs what
//! both built; the Mac row builds both halves in one job (`all`) on the
//! owner's Mac and is packed on GitHub's.
//!
//! A part travels as one `tar.gz` with its programs (their modes kept), the
//! renderer's symbols, and who built it: target, profile, commit, run, the
//! engine key it was built with, and whether its job checked the client
//! crates for the target. `stage` takes only parts of this run and commit,
//! for its target and profile, one of each half or a whole, all built with
//! the same engine key: a renderer and an engine with different keys do not
//! speak to each other (`baylee-local-link`'s `Contract`), and a key differs
//! when the halves were built in different environments
//! (`engine::input_key`).
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    env, fs,
    path::{Path, PathBuf},
};

/// What a job built of its row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Part {
    /// The local engine alone.
    Engine,
    /// The renderer, its launcher and the seat bridge.
    Renderer,
    /// All four, in one job.
    All,
}

impl Part {
    fn parse(word: &str) -> Result<Self> {
        Ok(match word {
            "engine" => Self::Engine,
            "renderer" => Self::Renderer,
            "all" => Self::All,
            _ => bail!("a part is engine, renderer or all"),
        })
    }

    fn name(self) -> &'static str {
        match self {
            Self::Engine => "engine",
            Self::Renderer => "renderer",
            Self::All => "all",
        }
    }

    /// The programs it hands on, without the platform's suffix.
    fn programs(self) -> &'static [&'static str] {
        match self {
            Self::Engine => &["baylee-engine-local"],
            Self::Renderer => &[
                "baylee-client",
                "baylee-launch",
                "baylee-party",
                "baylee-seat",
            ],
            Self::All => &[
                "baylee-client",
                "baylee-launch",
                "baylee-party",
                "baylee-seat",
                "baylee-engine-local",
            ],
        }
    }

    /// The renderer's symbols where its build left them: the Mac's dSYM and
    /// MSVC's PDB (`package.rs` packs both).
    fn symbols(self) -> &'static [&'static str] {
        match self {
            Self::Engine => &[],
            Self::Renderer | Self::All => &["baylee-client.dSYM", "baylee_client.pdb"],
        }
    }
}

const IDENTITY: &str = "handoff.json";

/// Who built a part.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Build {
    target: String,
    profile: String,
    part: Part,
    commit: String,
    run: String,
    /// `BAYLEE_RELEASE_ENGINE_KEY` of the build: a release's, or none.
    engine_key: Option<String>,
    /// The job ran `cargo check-client` for the target.
    checked: bool,
}

/// The run and commit this job belongs to.
fn here() -> Result<(String, String)> {
    Ok((
        env::var("GITHUB_SHA").context("GITHUB_SHA")?,
        env::var("GITHUB_RUN_ID").context("GITHUB_RUN_ID")?,
    ))
}

fn exe(target: &str, program: &str) -> String {
    if target.contains("-windows-") {
        format!("{program}.exe")
    } else {
        program.to_owned()
    }
}

/// Where cargo left a target's programs in a profile.
fn bin(root: &Path, target: &str, profile: &str) -> PathBuf {
    super::engine::dist(root, target)
        .parent()
        .map_or_else(|| root.join("target").join(target), Path::to_path_buf)
        .join(profile)
}

fn checked_profile(target: &str, profile: &str) -> Result<()> {
    ensure!(
        super::policy::TARGETS
            .iter()
            .any(|(name, _)| name == &target),
        "unsupported package target"
    );
    ensure!(
        matches!(profile, "dist" | "package-check"),
        "a package is built in dist or package-check"
    );
    Ok(())
}

/// `handoff pack PART TARGET PROFILE`: `target/handoff-<part>-<target>.tar.gz`.
pub(super) fn pack(root: &Path, part: &str, target: &str, profile: &str) -> Result<()> {
    checked_profile(target, profile)?;
    let (commit, run) = here()?;
    let build = Build {
        target: target.to_owned(),
        profile: profile.to_owned(),
        part: Part::parse(part)?,
        commit,
        run,
        engine_key: env::var(super::engine::KEY).ok(),
        checked: env::var("BAYLEE_CLIENT_CHECKED").as_deref() == Ok("1"),
    };
    let archive = root.join(format!("target/handoff-{part}-{target}.tar.gz"));
    pack_into(&bin(root, target, profile), &archive, &build)?;
    println!("{}", archive.display());
    Ok(())
}

fn pack_into(bin: &Path, archive: &Path, build: &Build) -> Result<()> {
    let gzip = flate2::write::GzEncoder::new(
        fs::File::create(archive).with_context(|| format!("creating {}", archive.display()))?,
        flate2::Compression::fast(),
    );
    let mut tar = tar::Builder::new(gzip);
    for program in build.part.programs() {
        let name = exe(&build.target, program);
        tar.append_path_with_name(bin.join(&name), &name)
            .with_context(|| format!("packing {name}"))?;
    }
    for symbols in build.part.symbols() {
        let at = bin.join(symbols);
        if at.is_dir() {
            tar.append_dir_all(symbols, fs::canonicalize(&at)?)?;
        } else if at.is_file() {
            tar.append_path_with_name(&at, symbols)?;
        }
    }
    let identity = serde_json::to_vec(build)?;
    let mut header = tar::Header::new_gnu();
    header.set_mode(0o644);
    header.set_size(identity.len() as u64);
    header.set_cksum();
    tar.append_data(&mut header, IDENTITY, identity.as_slice())?;
    tar.into_inner()?.finish()?;
    Ok(())
}

/// `handoff await TARGET DIR`: the engine half's part of `target`'s row in
/// this run (`handoff-engine-<target>`), waited for and written to `DIR`, so
/// that the renderer half can pack the row itself rather than a job after
/// every half of every row.
pub(super) fn await_engine(target: &str, dir: &Path) -> Result<()> {
    let file = format!("handoff-engine-{target}.tar.gz");
    let zip = super::engine::await_engine_half(target, &format!("handoff-engine-{target}"))?;
    fs::create_dir_all(dir)?;
    unzip_part(&zip, &file, &dir.join(&file))
}

/// The one file `name` of an artifact's zip, written to `to`.
fn unzip_part(zip: &[u8], name: &str, to: &Path) -> Result<()> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(zip))?;
    ensure!(
        archive.len() == 1,
        "a part's artifact holds one file, not {}",
        archive.len()
    );
    let mut part = archive
        .by_name(name)
        .with_context(|| format!("no {name} in the artifact"))?;
    let mut out = fs::File::create(to).with_context(|| format!("creating {}", to.display()))?;
    std::io::copy(&mut part, &mut out)?;
    Ok(())
}

/// `handoff stage TARGET PROFILE FILE...`: the parts' programs where
/// `cargo build` would have left them, then, for a release, the engine
/// component from the key they were built with (`engine::component`, which
/// would compute the key of this runner instead). Prints what the following
/// steps need, for `$GITHUB_ENV`.
pub(super) fn stage(root: &Path, target: &str, profile: &str, archives: &[PathBuf]) -> Result<()> {
    checked_profile(target, profile)?;
    let (commit, run) = here()?;
    let bin = bin(root, target, profile);
    let (key, checked) = stage_into(&bin, archives, target, profile, &commit, &run)?;
    if let Some(key) = &key {
        super::engine::component_from_prepared(
            root,
            target,
            &root.join("target/engine-component"),
            key,
        )?;
        println!("{}={key}", super::engine::KEY);
    }
    println!("BAYLEE_CLIENT_CHECKED={}", u8::from(checked));
    Ok(())
}

/// Unpacks and checks the parts into `bin`; the engine key they share and
/// whether one of them checked the client crates.
fn stage_into(
    bin: &Path,
    archives: &[PathBuf],
    target: &str,
    profile: &str,
    commit: &str,
    run: &str,
) -> Result<(Option<String>, bool)> {
    let parent = bin.parent().context("missing build directory")?;
    fs::create_dir_all(parent)?;
    let unwrapped = tempfile::tempdir_in(parent)?;
    let merged = unwrapped.path().join("merged");
    fs::create_dir(&merged)?;
    let mut parts = BTreeSet::new();
    let mut keys = BTreeSet::new();
    let mut checked = false;
    for (index, archive) in archives.iter().enumerate() {
        let stage = unwrapped.path().join(index.to_string());
        fs::create_dir(&stage)?;
        baylee_update::archive::unpack(archive, baylee_update::archive::Format::TarGz, &stage)
            .with_context(|| format!("unpacking {}", archive.display()))?;
        let build: Build = serde_json::from_slice(&fs::read(stage.join(IDENTITY))?)?;
        ensure!(
            build.target == target
                && build.profile == profile
                && build.commit == commit
                && build.run == run,
            "{} is from another build, target or profile",
            archive.display()
        );
        ensure!(parts.insert(build.part), "two {} parts", build.part.name());
        keys.insert(build.engine_key);
        checked |= build.checked;
        fs::remove_file(stage.join(IDENTITY))?;
        for program in build.part.programs() {
            let name = exe(target, program);
            ensure!(
                fs::symlink_metadata(stage.join(&name))?.is_file(),
                "invalid binary {name}"
            );
        }
        for entry in fs::read_dir(&stage)? {
            let entry = entry?;
            let name = entry.file_name();
            ensure!(
                handed_on(build.part, target).any(|ours| ours == name),
                "{} holds {}, which no {} part hands on",
                archive.display(),
                name.to_string_lossy(),
                build.part.name()
            );
            let to = merged.join(&name);
            ensure!(!to.exists(), "two parts hold {}", to.display());
            fs::rename(entry.path(), to)?;
        }
    }
    let whole = [Part::All].into_iter().collect::<BTreeSet<_>>();
    let halves = [Part::Engine, Part::Renderer]
        .into_iter()
        .collect::<BTreeSet<_>>();
    ensure!(
        parts == whole || parts == halves,
        "a row is staged from its engine and its renderer, or from one whole build"
    );
    ensure!(
        keys.len() == 1,
        "the engine and the renderer were built with different engine keys: \
         their jobs ran in different environments (`release engine-key`)"
    );
    // The directory may be there already: the package job restores the row's
    // cache, and with it this profile's third-party builds, which stay. No
    // program or symbols of an older build may stay beside these parts'
    // (`package.rs` packs a PDB wherever one lies), so every name a part
    // hands on goes first.
    fs::create_dir_all(bin)?;
    for name in handed_on(Part::All, target) {
        let at = bin.join(name);
        match fs::symlink_metadata(&at) {
            Ok(meta) if meta.is_dir() => fs::remove_dir_all(&at)?,
            Ok(_) => fs::remove_file(&at)?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error).with_context(|| at.display().to_string()),
        }
    }
    for entry in fs::read_dir(&merged)? {
        let entry = entry?;
        fs::rename(entry.path(), bin.join(entry.file_name()))?;
    }
    Ok((keys.into_iter().next().flatten(), checked))
}

/// Every name a part of `part` puts into the build directory: its programs
/// with the target's suffix and the symbols it may carry.
fn handed_on(part: Part, target: &str) -> impl Iterator<Item = std::ffi::OsString> + '_ {
    part.programs()
        .iter()
        .map(move |program| exe(target, program).into())
        .chain(part.symbols().iter().map(Into::into))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build(part: Part, key: Option<&str>, checked: bool) -> Build {
        Build {
            target: "x86_64-unknown-linux-gnu".into(),
            profile: "dist".into(),
            part,
            commit: "a".repeat(40),
            run: "7".into(),
            engine_key: key.map(str::to_owned),
            checked,
        }
    }

    /// A build directory with every program and the renderer's symbols.
    fn built(root: &Path) -> PathBuf {
        let bin = root.join("built");
        fs::create_dir_all(bin.join("baylee-client.dSYM/Contents")).unwrap();
        fs::write(bin.join("baylee-client.dSYM/Contents/Info.plist"), b"plist").unwrap();
        for program in Part::All.programs() {
            fs::write(bin.join(program), program.as_bytes()).unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(bin.join(program), fs::Permissions::from_mode(0o755)).unwrap();
            }
        }
        bin
    }

    fn packed(root: &Path, build: &Build) -> PathBuf {
        let archive = root.join(format!("{}.tar.gz", build.part.name()));
        pack_into(&built(root), &archive, build).unwrap();
        archive
    }

    fn stage(root: &Path, archives: &[PathBuf]) -> Result<(Option<String>, bool)> {
        let bin = root.join("target/x86_64-unknown-linux-gnu/dist");
        let _ = fs::remove_dir_all(&bin);
        stage_into(
            &bin,
            archives,
            "x86_64-unknown-linux-gnu",
            "dist",
            &"a".repeat(40),
            "7",
        )
    }

    #[test]
    fn the_halves_meet_where_cargo_would_have_left_them() {
        let root = tempfile::tempdir().unwrap();
        let key = "f".repeat(64);
        let engine = packed(root.path(), &build(Part::Engine, Some(&key), true));
        let renderer = packed(root.path(), &build(Part::Renderer, Some(&key), false));
        assert_eq!(
            stage(root.path(), &[renderer, engine]).unwrap(),
            (Some(key), true)
        );
        let bin = root.path().join("target/x86_64-unknown-linux-gnu/dist");
        for program in Part::All.programs() {
            assert_eq!(fs::read(bin.join(program)).unwrap(), program.as_bytes());
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = fs::metadata(bin.join(program))
                    .unwrap()
                    .permissions()
                    .mode();
                assert_eq!(mode & 0o111, 0o111, "{program} stays executable");
            }
        }
        assert!(bin.join("baylee-client.dSYM/Contents/Info.plist").is_file());
        assert!(!bin.join(IDENTITY).exists());
    }

    /// The package job restores the row's cache before it stages (run
    /// 49895543620 refused every row: "already in use"): the cache's builds
    /// stay, an older program is replaced, and older symbols no part brought
    /// are gone rather than packed.
    #[test]
    fn a_directory_a_cache_filled_keeps_its_builds_but_no_older_program() {
        let root = tempfile::tempdir().unwrap();
        let bin = root.path().join("target/x86_64-unknown-linux-gnu/dist");
        fs::create_dir_all(bin.join("deps")).unwrap();
        fs::write(bin.join("deps/libserde.rlib"), b"cached").unwrap();
        fs::write(bin.join("baylee-client"), b"older").unwrap();
        fs::write(bin.join("baylee_client.pdb"), b"older").unwrap();
        let key = "f".repeat(64);
        let engine = packed(root.path(), &build(Part::Engine, Some(&key), true));
        let renderer = packed(root.path(), &build(Part::Renderer, Some(&key), false));
        stage_into(
            &bin,
            &[engine, renderer],
            "x86_64-unknown-linux-gnu",
            "dist",
            &"a".repeat(40),
            "7",
        )
        .unwrap();
        assert_eq!(fs::read(bin.join("deps/libserde.rlib")).unwrap(), b"cached");
        assert_eq!(
            fs::read(bin.join("baylee-client")).unwrap(),
            b"baylee-client"
        );
        assert!(
            !bin.join("baylee_client.pdb").exists(),
            "no part brought one"
        );
        assert!(bin.join("baylee-client.dSYM/Contents/Info.plist").is_file());
    }

    /// A part holds what its kind hands on and nothing else: an engine part
    /// with the renderer in it is no engine part.
    #[test]
    fn a_part_holding_what_its_kind_does_not_hand_on_is_refused() {
        let root = tempfile::tempdir().unwrap();
        let bin = built(root.path());
        // An engine part's identity over the whole build's files.
        let relabelled = root.path().join("engine.tar.gz");
        let gzip = flate2::write::GzEncoder::new(
            fs::File::create(&relabelled).unwrap(),
            flate2::Compression::fast(),
        );
        let mut tar = tar::Builder::new(gzip);
        for program in Part::All.programs() {
            tar.append_path_with_name(bin.join(program), program)
                .unwrap();
        }
        let identity = serde_json::to_vec(&build(Part::Engine, None, false)).unwrap();
        let mut header = tar::Header::new_gnu();
        header.set_mode(0o644);
        header.set_size(identity.len() as u64);
        header.set_cksum();
        tar.append_data(&mut header, IDENTITY, identity.as_slice())
            .unwrap();
        tar.into_inner().unwrap().finish().unwrap();
        let renderer = packed(root.path(), &build(Part::Renderer, None, false));
        let error = stage(root.path(), &[relabelled, renderer]).unwrap_err();
        assert!(
            error.to_string().contains("which no engine part hands on"),
            "{error}"
        );
    }

    /// The engine part comes as GitHub serves an artifact: a zip around the
    /// one archive the engine half uploaded, and nothing else.
    #[test]
    fn an_awaited_engine_part_is_the_one_file_of_its_artifact() {
        use std::io::Write as _;
        let zip_of = |files: &[(&str, &[u8])]| {
            let mut out = std::io::Cursor::new(Vec::new());
            let mut zip = zip::ZipWriter::new(&mut out);
            for (name, body) in files {
                zip.start_file(*name, zip::write::SimpleFileOptions::default())
                    .unwrap();
                zip.write_all(body).unwrap();
            }
            zip.finish().unwrap();
            out.into_inner()
        };
        let root = tempfile::tempdir().unwrap();
        let to = root.path().join("part.tar.gz");
        let name = "handoff-engine-x86_64-unknown-linux-gnu.tar.gz";
        unzip_part(&zip_of(&[(name, b"part")]), name, &to).unwrap();
        assert_eq!(fs::read(&to).unwrap(), b"part");
        assert!(unzip_part(&zip_of(&[(name, b"part"), ("extra", b"x")]), name, &to).is_err());
        assert!(unzip_part(&zip_of(&[("other.tar.gz", b"part")]), name, &to).is_err());
    }

    #[test]
    fn a_whole_build_stages_alone() {
        let root = tempfile::tempdir().unwrap();
        let all = packed(root.path(), &build(Part::All, None, false));
        assert_eq!(stage(root.path(), &[all]).unwrap(), (None, false));
    }

    #[test]
    fn halves_of_different_keys_runs_or_rows_are_refused() {
        let root = tempfile::tempdir().unwrap();
        let engine = packed(
            root.path(),
            &build(Part::Engine, Some(&"e".repeat(64)), true),
        );
        let renderer = packed(
            root.path(),
            &build(Part::Renderer, Some(&"f".repeat(64)), false),
        );
        let error = stage(root.path(), &[engine.clone(), renderer]).unwrap_err();
        assert!(
            error.to_string().contains("different engine keys"),
            "{error}"
        );
        // A release renderer and an engine built without a key are no pair.
        let plain = packed(root.path(), &build(Part::Renderer, None, false));
        assert!(stage(root.path(), &[engine.clone(), plain]).is_err());
        // Another run's part.
        let mut other = build(Part::Renderer, Some(&"e".repeat(64)), false);
        other.run = "8".into();
        let other = packed(root.path(), &other);
        let error = stage(root.path(), &[engine.clone(), other]).unwrap_err();
        assert!(error.to_string().contains("another build"), "{error}");
        // One half alone, or a half beside a whole build.
        assert!(stage(root.path(), std::slice::from_ref(&engine)).is_err());
        let all = packed(root.path(), &build(Part::All, Some(&"e".repeat(64)), false));
        assert!(stage(root.path(), &[engine, all]).is_err());
    }

    #[test]
    fn a_part_without_its_program_is_not_packed() {
        let root = tempfile::tempdir().unwrap();
        let bin = built(root.path());
        fs::remove_file(bin.join("baylee-seat")).unwrap();
        let archive = root.path().join("renderer.tar.gz");
        let error = pack_into(&bin, &archive, &build(Part::Renderer, None, false)).unwrap_err();
        assert!(format!("{error:#}").contains("baylee-seat"), "{error:#}");
    }

    #[test]
    fn windows_programs_carry_their_suffix() {
        assert_eq!(
            exe("x86_64-pc-windows-msvc", "baylee-seat"),
            "baylee-seat.exe"
        );
        assert_eq!(exe("aarch64-apple-darwin", "baylee-seat"), "baylee-seat");
        assert!(checked_profile("x86_64-pc-windows-msvc", "dist").is_ok());
        assert!(checked_profile("x86_64-pc-windows-msvc", "release").is_err());
        assert!(checked_profile("wasm32-unknown-unknown", "dist").is_err());
    }
}
