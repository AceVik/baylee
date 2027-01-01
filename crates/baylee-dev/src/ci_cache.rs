//! The workspace's own crates, compiled once on main and reused by the next
//! CI run: `cargo dev ci-cache prepare|build <name>` (`ci.yml`, the test jobs).
//!
//! `rust-cache` keeps only third-party crates, so every run compiled all of
//! ours again: 20 minutes of each debug partition and 42 to 54 of
//! `test-release`, on a full cache hit (runs 46126600625 and 46137558980,
//! 28.11.2026), while most pushes change one or two crates at the top. The
//! jobs now also keep `target/<profile>/build/<our crates>` in a cache of
//! their own, saved by main for each commit, and restore the newest.
//!
//! What makes that safe is freshness. Cargo calls a crate fresh when none of
//! its sources is newer than its last build. `prepare` takes the commit the
//! restored crates were built from (`build` wrote it beside them) and sets
//! every tracked file that is the same in both trees, and every directory
//! none of whose entries changed, back to 2001-01-01, and everything else to
//! now. The two trees are compared by content (`git diff`), not by commit
//! dates, so a merged branch of older commits changes nothing about it.
//!
//! "Now" and not the checkout's own time: the restore comes after the
//! checkout, and what it restores may have been compiled after it too, by a
//! nightly or a main run saving while this job started. A changed file left
//! at the checkout's time would then be older than its crate's build, and
//! cargo would call that build fresh. Every file is written either way, and
//! whatever goes wrong (no stamp, a commit git cannot fetch, a git that
//! fails) sets every tracked file to now: a full build, as before this
//! existed. A file that should be new and cannot be set stops the job.
//!
//! `build` runs `cargo test --no-run` with the test step's own arguments and
//! profile, so the test step that follows finds everything fresh. After a
//! build that finished it removes the builds of our crates that this build no
//! longer has (a version bump renames every one of them, a feature change
//! some) and records the commit. Without that, a build left behind by an
//! older tree could be picked up again by a later one (a feature set that
//! comes back) while `prepare` calls its sources unchanged.
//!
//! Locally this has nothing to do: a developer's target directory is fresh
//! by its own mtimes, and `prepare` is for a checkout that was just cloned.
use crate::run;
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::{
    collections::BTreeSet,
    fs,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::Stdio,
    time::{Duration, SystemTime},
};

/// 2001-01-01T00:00:00Z (11 323 days after the epoch): older than any
/// build, so a file that has it is never newer than the crate built from it.
const UNCHANGED: Duration = Duration::from_hours(11_323 * 24);

/// Where `build` writes which commit a cache was built from, one file a
/// name. Inside `target`, saved and restored with the crates themselves.
const STAMPS: &str = "ci-ws";

/// Which of `target/<profile>/build/<package>` are ours, and so cached here:
/// every workspace package is `baylee-…`, but for `xtask`, and a patched copy
/// of somebody else's crate (`vendor/`) counts as ours. `rust-cache` keeps
/// nothing that lies in the repository, and cargo judges the copy by the
/// dates of its files: without this every run compiled wgpu and Bevy's
/// renderer again.
pub fn is_ours(package: &str) -> bool {
    package.starts_with("baylee-")
        || matches!(
            package,
            "xtask" | "bevy_image" | "opus-decoder" | "wgpu-hal" | "winit"
        )
}

/// What `prepare` dates: the tracked files and directories the two trees
/// share go back to 2001 (`old`), the rest to now (`new`). Paths are git's,
/// relative to the root, with `/`; the root itself is `""`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Dates {
    pub old: Vec<String>,
    pub new: Vec<String>,
}

/// Every directory above a path, the root (`""`) included.
fn parents(path: &str) -> impl Iterator<Item = &str> {
    path.match_indices('/')
        .map(|(at, _)| &path[..at])
        .chain(std::iter::once(""))
}

impl Dates {
    /// From the tracked files of the new tree and every path that differs
    /// between the two (`git diff --name-only --no-renames`: added, changed
    /// and deleted ones, a rename as both of its paths).
    pub fn between(tracked: &[String], changed: &[String]) -> Self {
        let changed_files: BTreeSet<&str> = changed.iter().map(String::as_str).collect();
        // A deleted or added file changes its directory's listing, which a
        // build script watching that directory reads.
        let touched: BTreeSet<&str> = changed.iter().flat_map(|p| parents(p)).collect();
        let dirs: BTreeSet<&str> = tracked.iter().flat_map(|f| parents(f)).collect();
        let (mut new, mut old): (Vec<String>, Vec<String>) = tracked
            .iter()
            .cloned()
            .partition(|f| changed_files.contains(f.as_str()));
        for &dir in &dirs {
            if touched.contains(dir) {
                new.push(dir.to_owned());
            } else {
                old.push(dir.to_owned());
            }
        }
        // The directories of deleted files no tracked file is in any more,
        // where they are still there.
        new.extend(
            touched
                .iter()
                .filter(|dir| !dirs.contains(*dir))
                .map(|dir| (*dir).to_owned()),
        );
        Self { old, new }
    }

    /// Everything new: what nothing cached may be trusted against.
    pub fn all_new(tracked: &[String]) -> Self {
        Self::between(tracked, tracked)
    }
}

/// `prepare <name>`: see the module's note. It fails only when it could not
/// make every file that is to build again newer than any restored build.
pub fn prepare(name: &str) -> Result<i32> {
    let tracked = git_paths(&["ls-files", "-z"])?;
    let stamp = target().join(STAMPS).join(name);
    let (dates, said) = match fs::read_to_string(&stamp)
        .context("no stamp, so nothing cached to trust")
        .and_then(|text| {
            let built = text.trim().to_owned();
            settle(&built, &tracked).map(|(changed, dates)| (built, changed, dates))
        }) {
        Ok((built, changed, dates)) => (
            dates,
            format!(
                "{name} was built at {built}; {changed} paths differ from this tree and build \
                 again with what is above them"
            ),
        ),
        Err(error) => (
            Dates::all_new(&tracked),
            format!("{name}: {error:#}; every crate of ours builds"),
        ),
    };
    let missed = date(&dates.old, SystemTime::UNIX_EPOCH + UNCHANGED);
    let stuck = date(&dates.new, SystemTime::now());
    ensure!(
        stuck.is_empty(),
        "{} paths that must build again could not be dated now, first {}",
        stuck.len(),
        stuck[0]
    );
    println!(
        "ci-cache: {said}; {} paths set back, {} could not be, {} set to now",
        dates.old.len() - missed.len(),
        missed.len(),
        dates.new.len(),
    );
    Ok(0)
}

/// The commit's diff against `HEAD`, and the dates that gives the tree.
fn settle(built: &str, tracked: &[String]) -> Result<(usize, Dates)> {
    ensure!(
        matches!(built.len(), 40 | 64) && built.bytes().all(|b| b.is_ascii_hexdigit()),
        "the stamp holds no commit"
    );
    let have = |commit: &str| {
        run::succeeds(
            run::command("git", ["cat-file", "-e", &format!("{commit}^{{commit}}")])
                .stderr(Stdio::null()),
        )
    };
    // A CI checkout holds one commit; the diff needs the other tree too.
    if !have(built) {
        run::succeeds(&mut run::command(
            "git",
            [
                "fetch",
                "--quiet",
                "--no-tags",
                "--depth=1",
                "origin",
                built,
            ],
        ));
        ensure!(have(built), "git cannot fetch {built}");
    }
    let changed = git_paths(&["diff", "--name-only", "-z", "--no-renames", built, "HEAD"])?;
    Ok((changed.len(), Dates::between(tracked, &changed)))
}

/// A git command's NUL-separated paths.
fn git_paths(args: &[&str]) -> Result<Vec<String>> {
    let out = run::command("git", args)
        .stderr(Stdio::inherit())
        .output()
        .context("running git")?;
    ensure!(out.status.success(), "git {} failed", args.join(" "));
    String::from_utf8(out.stdout)
        .context("a path git printed is not UTF-8")?
        .split('\0')
        .filter(|p| !p.is_empty())
        .map(|p| Ok(p.to_owned()))
        .collect()
}

/// Dates every path that exists; returns those that exist and could not be
/// dated. A path that is gone (a deleted file's directory) is nothing to
/// date, and a symlink is left alone: cargo reads what it points at, which is
/// tracked itself.
fn date(paths: &[String], when: SystemTime) -> Vec<String> {
    let times = fs::FileTimes::new().set_modified(when).set_accessed(when);
    paths
        .iter()
        .filter(|path| {
            let at = Path::new(if path.is_empty() { "." } else { path.as_str() });
            match fs::symlink_metadata(at) {
                Err(_) => false,
                Ok(meta) if meta.file_type().is_symlink() => false,
                Ok(_) => for_dating(at).and_then(|f| f.set_times(times)).is_err(),
            }
        })
        .cloned()
        .collect()
}

/// A handle that may set `at`'s times. A read-only one does on unix, for a
/// directory too.
#[cfg(not(windows))]
fn for_dating(at: &Path) -> std::io::Result<fs::File> {
    fs::File::open(at)
}

/// A handle that may set `at`'s times. Windows wants the right to write
/// attributes, which a read-only `File::open` lacks, and opens a directory
/// only with backup semantics: without both, every path failed there.
#[cfg(windows)]
fn for_dating(at: &Path) -> std::io::Result<fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_WRITE_ATTRIBUTES: u32 = 0x0100;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
    fs::OpenOptions::new()
        .access_mode(FILE_WRITE_ATTRIBUTES)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(at)
}

/// `build <name> --profile <profile> [--group <group>] -- <cargo test
/// arguments>`: see the module's note. A group adds `-p` for each of its
/// packages (`ci_groups.rs`). Its exit code is cargo's.
pub fn build(name: &str, profile: &str, group: Option<&str>, args: &[String]) -> Result<i32> {
    ensure!(
        group.is_none() || !args.iter().any(|a| a == "--"),
        "`ci-cache build --group` takes no test arguments after `--`"
    );
    let selection = group
        .map(crate::ci_groups::selection)
        .transpose()?
        .unwrap_or_default();
    // The stamp goes first: crates rebuilt from this tree under a stamp
    // naming the tree they were restored from would let `prepare` call a
    // file unchanged that this tree had changed. With no stamp the next run
    // builds everything.
    let stamps = target().join(STAMPS);
    match fs::remove_file(stamps.join(name)) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error).context("removing the old stamp"),
    }
    let mut cargo = run::cargo();
    cargo
        .args(["test", "--no-run", "--profile", profile])
        .arg("--message-format=json-render-diagnostics")
        .args(args)
        .args(&selection)
        .stdout(Stdio::piped());
    let mut child = cargo.spawn().context("starting cargo")?;
    let stdout = child.stdout.take().context("cargo's output")?;
    let mut units = BTreeSet::new();
    let mut finished = false;
    for line in BufReader::new(stdout).lines() {
        let message: Value = match serde_json::from_str(&line?) {
            Ok(message) => message,
            Err(_) => continue,
        };
        match message["reason"].as_str() {
            Some("compiler-artifact") => {
                units.extend(
                    message["filenames"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(PathBuf::from),
                );
            }
            Some("build-script-executed") => {
                units.extend(message["out_dir"].as_str().map(PathBuf::from));
            }
            Some("build-finished") => finished = message["success"].as_bool() == Some(true),
            _ => {}
        }
    }
    let status = child.wait()?;
    if !status.success() || !finished {
        return Ok(run::code(Some(status)));
    }
    // The build itself is done and green; what follows only decides whether
    // the next run can use it, so a failure here costs that run its time and
    // never this job its verdict.
    match stamp(name, profile, &units) {
        Ok(line) => println!("ci-cache: {line}"),
        Err(error) => println!(
            "ci-cache: {name} not stamped ({error:#}); the next run builds every crate of ours"
        ),
    }
    Ok(0)
}

/// Prunes what this build does not have and writes the stamp.
fn stamp(name: &str, profile: &str, units: &BTreeSet<PathBuf>) -> Result<String> {
    let dir = target().join(profile).join("build");
    let dir = fs::canonicalize(&dir).unwrap_or(dir);
    let kept = unit_dirs(&dir, units);
    let (removed, bytes) = prune(&dir, &kept)?;
    let head = run::captured(&mut run::command("git", ["rev-parse", "HEAD"]))
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned())
        .context("reading HEAD")?;
    let stamps = target().join(STAMPS);
    fs::create_dir_all(&stamps)?;
    fs::write(stamps.join(name), format!("{head}\n"))?;
    #[allow(clippy::cast_precision_loss)]
    let gigabytes = bytes as f64 / 1e9;
    Ok(format!(
        "{name} built at {head}: {} builds of our crates, {gigabytes:.1} GB, {removed} older ones removed",
        kept.len(),
    ))
}

/// The unit directories (`<build>/<package>/<hash>`) of our crates a build's
/// files lie in, or were copied out of.
pub fn unit_dirs(build: &Path, files: &BTreeSet<PathBuf>) -> BTreeSet<PathBuf> {
    let mut dirs = BTreeSet::new();
    for file in files {
        let file = fs::canonicalize(file).unwrap_or_else(|_| file.clone());
        match file.strip_prefix(build) {
            Ok(rest) => {
                let mut parts = rest.components();
                let (Some(package), Some(hash)) = (parts.next(), parts.next()) else {
                    continue;
                };
                if package.as_os_str().to_str().is_some_and(is_ours) {
                    dirs.insert(build.join(package).join(hash));
                }
            }
            Err(_) => dirs.extend(uplifted_from(build, &file)),
        }
    }
    dirs
}

/// The units a file in `target/<profile>/` was copied out of. A binary that
/// an integration test starts (`CARGO_BIN_EXE_<name>`) is built once more,
/// not as a test, and cargo names it only by that copy, never by its unit's
/// own `out/<name, `-` as `_`>`. Until 16.12.2026 `prune` took the unit for
/// one this build did not have and removed it, so every build after it, the
/// test step's and the next run's, compiled the 20 such binaries again and
/// every test above them: the gateway's whole crate among them (`gateway`
/// has no library), most of a debug job's 8-minute build for a diff of three
/// documents (run 49501917390). The copy is a hard link where cargo could make one and
/// a copy where not, so the contents decide.
fn uplifted_from(build: &Path, file: &Path) -> BTreeSet<PathBuf> {
    let (Some(dir), Some(profile)) = (file.parent(), build.parent()) else {
        return BTreeSet::new();
    };
    let Some(name) = file.file_name().and_then(|n| n.to_str()) else {
        return BTreeSet::new();
    };
    if dir != profile {
        return BTreeSet::new();
    }
    let own = name.replace('-', "_");
    fs::read_dir(build)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|package| package.file_name().to_str().is_some_and(is_ours))
        .flat_map(|package| fs::read_dir(package.path()).into_iter().flatten().flatten())
        .map(|unit| unit.path())
        .filter(|unit| same_file(&unit.join("out").join(&own), file))
        .collect()
}

/// Whether two paths hold the same bytes: one file under two names, or two
/// files alike.
fn same_file(a: &Path, b: &Path) -> bool {
    let (Ok(left), Ok(right)) = (fs::metadata(a), fs::metadata(b)) else {
        return false;
    };
    if !left.is_file() || left.len() != right.len() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (left.dev(), left.ino()) == (right.dev(), right.ino()) {
            return true;
        }
    }
    same_bytes(a, b).unwrap_or(false)
}

fn same_bytes(a: &Path, b: &Path) -> std::io::Result<bool> {
    let (mut a, mut b) = (fs::File::open(a)?, fs::File::open(b)?);
    let (mut left, mut right) = (vec![0; 1 << 16], vec![0; 1 << 16]);
    loop {
        let n = fill(&mut a, &mut left)?;
        if n != fill(&mut b, &mut right)? || left[..n] != right[..n] {
            return Ok(false);
        }
        if n == 0 {
            return Ok(true);
        }
    }
}

/// Reads until `buf` is full or the file ends; how much it read.
fn fill(file: &mut fs::File, buf: &mut [u8]) -> std::io::Result<usize> {
    use std::io::Read;
    let mut read = 0;
    while read < buf.len() {
        match file.read(&mut buf[read..])? {
            0 => break,
            n => read += n,
        }
    }
    Ok(read)
}

/// Removes every unit directory of our crates under `build` that is not in
/// `kept`; returns how many went and the size of what stayed.
fn prune(build: &Path, kept: &BTreeSet<PathBuf>) -> Result<(usize, u64)> {
    let (mut removed, mut bytes) = (0, 0);
    let Ok(packages) = fs::read_dir(build) else {
        return Ok((0, 0));
    };
    for package in packages {
        let package = package?;
        if !package.file_name().to_str().is_some_and(is_ours) {
            continue;
        }
        for unit in fs::read_dir(package.path())? {
            let unit = unit?.path();
            if kept.contains(&unit) {
                bytes += size(&unit);
            } else {
                if unit.is_dir() {
                    fs::remove_dir_all(&unit)
                } else {
                    fs::remove_file(&unit)
                }
                .with_context(|| format!("removing {}", unit.display()))?;
                removed += 1;
            }
        }
    }
    Ok((removed, bytes))
}

/// The bytes of the files under a path, links not followed.
fn size(path: &Path) -> u64 {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => fs::read_dir(path)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| size(&entry.path()))
            .sum(),
        Ok(meta) => meta.len(),
        Err(_) => 0,
    }
}

/// The target directory, as cargo would choose it from here.
fn target() -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| PathBuf::from("target"), PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(list: &[&str]) -> Vec<String> {
        list.iter().map(|p| (*p).to_owned()).collect()
    }

    #[test]
    fn only_what_both_trees_share_is_set_back_and_the_rest_is_new() {
        let tracked = paths(&[
            "Cargo.toml",
            "crates/a/src/lib.rs",
            "crates/a/src/b.rs",
            "crates/c/src/lib.rs",
            "crates/c/build.rs",
        ]);
        let changed = paths(&["crates/a/src/b.rs"]);
        let dates = Dates::between(&tracked, &changed);
        assert_eq!(
            dates.old,
            paths(&[
                "Cargo.toml",
                "crates/a/src/lib.rs",
                "crates/c/src/lib.rs",
                "crates/c/build.rs",
                "crates/c",
                "crates/c/src",
            ])
        );
        // The changed file and its directories, the root included.
        assert_eq!(
            dates.new,
            paths(&[
                "crates/a/src/b.rs",
                "",
                "crates",
                "crates/a",
                "crates/a/src"
            ])
        );
    }

    #[test]
    fn a_deleted_file_makes_its_directories_new() {
        let tracked = paths(&["crates/a/src/lib.rs", "crates/d/src/lib.rs"]);
        let changed = paths(&["crates/a/src/gone.rs", "gone/whole/dir.rs"]);
        let dates = Dates::between(&tracked, &changed);
        assert_eq!(
            dates.old,
            paths(&[
                "crates/a/src/lib.rs",
                "crates/d/src/lib.rs",
                "crates/d",
                "crates/d/src"
            ])
        );
        // A directory that went with its files is listed and later skipped.
        assert_eq!(
            dates.new,
            paths(&[
                "",
                "crates",
                "crates/a",
                "crates/a/src",
                "gone",
                "gone/whole"
            ])
        );
    }

    #[test]
    fn with_nothing_changed_everything_is_set_back() {
        let tracked = paths(&["README.md", "crates/a/src/lib.rs"]);
        let dates = Dates::between(&tracked, &[]);
        assert!(dates.new.is_empty());
        assert_eq!(
            dates.old,
            paths(&[
                "README.md",
                "crates/a/src/lib.rs",
                "",
                "crates",
                "crates/a",
                "crates/a/src"
            ])
        );
    }

    #[test]
    fn with_nothing_to_trust_everything_is_new() {
        let tracked = paths(&["README.md", "crates/a/src/lib.rs"]);
        let dates = Dates::all_new(&tracked);
        assert!(dates.old.is_empty());
        assert_eq!(
            dates.new,
            paths(&[
                "README.md",
                "crates/a/src/lib.rs",
                "",
                "crates",
                "crates/a",
                "crates/a/src"
            ])
        );
    }

    #[test]
    fn dating_sets_what_exists_and_skips_what_is_gone() {
        let root =
            std::env::temp_dir().join(format!("baylee-ci-cache-date-{}", std::process::id()));
        fs::create_dir_all(root.join("d")).unwrap();
        fs::write(root.join("d/f.rs"), b"x").unwrap();
        let when = SystemTime::UNIX_EPOCH + UNCHANGED;
        let list = [root.join("d/f.rs"), root.join("d"), root.join("gone.rs")]
            .map(|p| p.to_string_lossy().into_owned());
        assert!(date(&list, when).is_empty());
        for path in [root.join("d/f.rs"), root.join("d")] {
            assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), when);
        }
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn parents_run_from_the_nearest_to_the_root() {
        assert_eq!(parents("a/b/c.rs").collect::<Vec<_>>(), ["a", "a/b", ""]);
        assert_eq!(parents("top.rs").collect::<Vec<_>>(), [""]);
    }

    #[test]
    fn only_our_crates_units_are_kept_and_counted() {
        let build = Path::new("/t/ci-release/build");
        let files: BTreeSet<PathBuf> = [
            "/t/ci-release/build/baylee-engine/0fb7/out/libbaylee_engine-0fb7.rlib",
            "/t/ci-release/build/baylee-engine/84ca/out/baylee_engine-84ca",
            "/t/ci-release/build/xtask/11aa/out/xtask-11aa",
            "/t/ci-release/build/serde/22bb/out/libserde-22bb.rlib",
            "/t/ci-release/baylee-gateway",
        ]
        .into_iter()
        .map(PathBuf::from)
        .collect();
        let units: Vec<_> = unit_dirs(build, &files).into_iter().collect();
        assert_eq!(
            units,
            [
                PathBuf::from("/t/ci-release/build/baylee-engine/0fb7"),
                PathBuf::from("/t/ci-release/build/baylee-engine/84ca"),
                PathBuf::from("/t/ci-release/build/xtask/11aa"),
            ]
        );
    }

    /// `cargo test --tests` names a binary its integration tests start only
    /// by its copy beside the build directory (`target/gate/run-a`); the
    /// unit it came from (`build/baylee-a/<hash>/out/run_a`) is kept, and a
    /// unit with another binary of that name is not.
    #[test]
    fn a_binary_named_by_its_copy_keeps_its_unit() {
        let root =
            std::env::temp_dir().join(format!("baylee-ci-cache-uplift-{}", std::process::id()));
        let profile = root.join("gate");
        for (unit, bytes) in [
            ("baylee-a/this", &b"the binary"[..]),
            ("baylee-a/older", b"the binarY"),
            ("baylee-a/shorter", b"binary"),
            ("serde/same", b"the binary"),
        ] {
            let out = profile.join("build").join(unit).join("out");
            fs::create_dir_all(&out).unwrap();
            fs::write(out.join("run_a"), bytes).unwrap();
        }
        fs::write(profile.join("run-a"), b"the binary").unwrap();
        fs::create_dir_all(root.join("elsewhere")).unwrap();
        fs::write(root.join("elsewhere/run-a"), b"the binary").unwrap();
        let build = fs::canonicalize(profile.join("build")).unwrap();
        let kept = unit_dirs(&build, &BTreeSet::from([profile.join("run-a")]));
        assert_eq!(kept, BTreeSet::from([build.join("baylee-a/this")]));
        // Only a copy in the profile's own directory is one of cargo's.
        let elsewhere = unit_dirs(&build, &BTreeSet::from([root.join("elsewhere/run-a")]));
        assert!(elsewhere.is_empty());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_stamp_without_a_commit_is_refused_before_git_runs() {
        assert!(settle("", &[]).is_err());
        assert!(settle("not a commit", &[]).is_err());
        assert!(settle(&"g".repeat(40), &[]).is_err());
    }

    #[test]
    fn prune_removes_only_our_units_that_the_build_does_not_have() {
        let root = std::env::temp_dir().join(format!("baylee-ci-cache-{}", std::process::id()));
        let build = root.join("build");
        for unit in ["baylee-a/keep", "baylee-a/old", "serde/any", "xtask/old"] {
            fs::create_dir_all(build.join(unit)).unwrap();
            fs::write(build.join(unit).join("f"), b"1234").unwrap();
        }
        let kept: BTreeSet<_> = [build.join("baylee-a/keep")].into_iter().collect();
        let (removed, bytes) = prune(&build, &kept).unwrap();
        assert_eq!((removed, bytes), (2, 4));
        assert!(build.join("baylee-a/keep").exists());
        assert!(!build.join("baylee-a/old").exists());
        assert!(!build.join("xtask/old").exists());
        assert!(build.join("serde/any").exists(), "not ours: rust-cache's");
        fs::remove_dir_all(&root).unwrap();
    }
}
