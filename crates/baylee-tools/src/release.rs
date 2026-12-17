//! Release provenance checks and Windows executable icon verification.
//!
//! `release resolve|verify-run|write|verify|installer-sums` replaces
//! `scripts/release/ci_artifacts.py`, with the same positional arguments.
//! `release pe-icon FILE...` replaces `scripts/release/pe_icon.py`.
//! `release profile-notes|mobile-assets|assets` assemble client release
//! notes and the list `publish` uploads.
//! API reads use the authenticated `gh` CLI; these commands never publish,
//! tag, sign, or execute a downloaded package.

use anyhow::{Result, bail};
use std::{env, path::Path};

mod artifacts;
mod check;
mod engine;
mod glibc;
mod handoff;
mod legacy;
mod mobile;
mod pe;
mod policy;
pub(crate) mod profile;
#[cfg(test)]
mod tests;
mod timing;

const HELP: &str = "Usage: baylee-tools release <COMMAND>

Commands:
  resolve                         Find a trusted CI run for this commit
  verify-run ID                   Check CI identity, jobs and six artifacts
  write DIR VERSION TARGET        Write package manifest and SHA-256 sidecars
  verify DIR VERSION TARGET RUN   Verify exact package contents and provenance
  legacy-archives DIR OUT VERSION RUN
                                  Rewrap verified x86 packages for pre-0.2.6 updaters
  installer-sums DIR VERSION      Print all eight verified installer checksums
  engine-prepare TARGET           Prepare the dist engine and print its key for the release build
  engine-component TARGET DIR     Pack the prepared engine for reuse by later releases
  check-engine TARGET VERSION     Start the renderer and sibling engine from the package tree
  engine-key TARGET               Print the key an engine built on this runner will carry
  engine-key --await TARGET       Wait for this run's engine key artifact of TARGET and print it
  handoff pack PART TARGET PROFILE
                                  Archive a row's engine, renderer or all programs
                                  for the job that packs the row
  handoff await TARGET DIR        Wait for this run's engine part of TARGET's row and write it to DIR
  handoff stage TARGET PROFILE FILE...
                                  Restore a row's parts, check they belong together, pack
                                  a release's engine component and print their key
  profile-notes DIR BUILDS COMMIT TAG
                                  Check DIR's client profiles against the records of
                                  the rows built from them (under BUILDS), write their
                                  .sha256 and print the notes on rebuilding; an empty
                                  COMMIT is a release without a profile
  mobile-upload PRIVATE_ROOT       Verify the two local signed packages and stage public inputs
  preflight                       Verify main CI and all five platforms before tagging HEAD
  mobile-assets INPUT OUT COMMIT VERSION
                                  Verify both mobile builds, stage the APK and both
                                  checksums in OUT and print the mobile release notes
  assets DIR                      List what a release publishes from DIR, a path a line
  timings OWNER/REPO RUN [ATTEMPT] Show workflow, queue, job and step durations
  pe-icon FILE...                 Verify Windows executable icon resources
  glibc-floor MAX FILE...         Refuse a Linux program that needs a glibc newer than MAX
  check-installers [--install] TARGET VERSION
                                  Open the installers and check what a player gets

CI identity uses GITHUB_REPOSITORY and GITHUB_SHA; write also uses GITHUB_RUN_ID.
CI queries use the authenticated gh CLI. Relative paths use the repository root.";

/// Runs a release verification command relative to the repository root.
///
/// # Errors
/// Returns an error for invalid arguments, failed validation, or failed I/O.
pub fn run(root: &Path, args: &[String]) -> Result<()> {
    let words: Vec<_> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["--help" | "-h"] => println!("{HELP}"),
        ["engine-prepare", target] => engine::prepare(root, target)?,
        ["check-engine", target, version] => engine::check_pair(root, target, version)?,
        ["engine-key", target] => engine::key(root, target)?,
        ["engine-key", "--await", target] => engine::await_key(target)?,
        ["handoff", "pack", part, target, profile] => handoff::pack(root, part, target, profile)?,
        ["handoff", "await", target, dir] => handoff::await_engine(target, &root.join(dir))?,
        ["handoff", "stage", target, profile, archives @ ..] if !archives.is_empty() => {
            let archives: Vec<_> = archives.iter().map(|a| root.join(a)).collect();
            handoff::stage(root, target, profile, &archives)?;
        }
        ["engine-component", target, directory] => {
            engine::component(root, target, &root.join(directory))?;
        }
        ["resolve"] => println!(
            "{}",
            policy::resolve(&policy::Identity::environment()?, &mut policy::gh)?
        ),
        ["verify-run", run] => {
            policy::verify_run(run, &policy::Identity::environment()?, &mut policy::gh)?;
        }
        ["write", directory, version, target] => artifacts::write(
            &root.join(directory),
            version,
            target,
            &env::var("GITHUB_RUN_ID")?,
            &policy::Identity::environment()?,
        )?,
        ["verify", directory, version, target, run] => artifacts::verify(
            &root.join(directory),
            version,
            target,
            run,
            &policy::Identity::environment()?,
        )?,
        ["installer-sums", directory, version] => println!(
            "{}",
            artifacts::installer_sums(&root.join(directory), version)?
        ),
        ["legacy-archives", directory, out, version, run] => legacy::write(
            &root.join(directory),
            &root.join(out),
            version,
            run,
            &policy::Identity::environment()?,
        )?,
        ["profile-notes", directory, builds, commit, tag] => print!(
            "{}",
            profile::notes(&root.join(directory), &root.join(builds), commit, tag)?
        ),
        ["mobile-upload", dir] => mobile::handoff::upload(&root.join(dir))?,
        ["preflight"] => mobile::handoff::preflight()?,
        ["mobile-assets", input, out, commit, version] => print!(
            "{}",
            mobile::stage(&root.join(input), &root.join(out), commit, version)?
        ),
        ["assets", directory] => print!("{}", profile::assets(&root.join(directory), directory)?),
        ["timings", repository, run] => print!("{}", timing::write(repository, run, None)?),
        ["timings", repository, run, attempt] => {
            print!("{}", timing::write(repository, run, Some(attempt))?);
        }
        ["check-installers", "--install", target, version] => {
            check::run(root, true, target, version)?;
        }
        ["check-installers", target, version] => check::run(root, false, target, version)?,
        ["glibc-floor", max, paths @ ..] if !paths.is_empty() => {
            let files: Vec<_> = paths.iter().map(|p| root.join(p)).collect();
            glibc::floor(max, &files)?;
        }
        ["pe-icon", paths @ ..] if !paths.is_empty() => {
            for path in paths {
                pe::check_file(&root.join(path))?;
                println!("{path}: icon group 1 with 16, 24, 32, 48, 64, 128, 256 px");
            }
        }
        _ => bail!(
            "usage: release resolve|verify-run ID|write DIR VERSION TARGET|verify DIR VERSION TARGET RUN|installer-sums DIR VERSION|profile-notes DIR BUILDS COMMIT TAG|mobile-assets INPUT OUT COMMIT VERSION|assets DIR|pe-icon FILE...|glibc-floor MAX FILE..."
        ),
    }
    Ok(())
}
