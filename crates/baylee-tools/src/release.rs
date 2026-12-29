//! Release provenance checks and Windows executable icon verification.
//!
//! `release resolve|verify-run|write|verify|installer-sums` replaces
//! `scripts/release/ci_artifacts.py`, with the same positional arguments.
//! `release pe-icon FILE...` replaces `scripts/release/pe_icon.py`.
//! `release profile-notes|android-assets|assets` assemble client release
//! notes and the list `publish` uploads.
//! API reads use the authenticated `gh` CLI; these commands never publish,
//! tag, sign, or execute a downloaded package.

use anyhow::{Result, bail};
use std::{env, path::Path};

mod artifacts;
mod central;
mod check;
mod draft;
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
  resolve [EVIDENCE]              Find a trusted CI run for this commit
  verify-run [EVIDENCE] ID        Check CI identity, jobs and six artifacts; EVIDENCE
                                  --release [--profiled] also requires the version
                                  commit's release packages (and client profiles), each
                                  leg green where its row may build, --server the
                                  server package's parts and package
  write DIR VERSION TARGET PROFILE
                                  Write package manifest (naming the cargo PROFILE)
                                  and SHA-256 sidecars
  verify DIR VERSION TARGET RUN [PROFILE]
                                  Verify exact package contents and provenance, and
                                  that it was built in PROFILE
  legacy-archives DIR OUT VERSION RUN [TARGET]
                                  Rewrap verified x86 packages (or TARGET's alone)
                                  for pre-0.2.6 updaters
  verify-component DIR TARGET PACKAGES VERSION
                                  Check DIR holds one engine component of TARGET, named
                                  by its key, whose engine the row's package ships
  profiles-await DIR COMMIT       Keep the client profiles of COMMIT the run trained in DIR
                                  and wait for the others in the draft client-profiles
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
  android-upload [--unsigned] PRIVATE_ROOT
                                  Check the Android build of HEAD, signed by hand or still
                                  unsigned, and send it to the private draft
  preflight                       Verify main CI and every package before tagging HEAD
  android-assets INPUT OUT COMMIT VERSION [CERTIFICATE]
                                  Check the signed Android build and its signer, write the APK and its
                                  checksum to OUT and print the release notes' section; a CERTIFICATE
                                  that is not the pinned one is refused
  central-await MINUTES           Wait until the live Central has the revision HEAD links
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
        [
            "resolve" | "verify-run" | "write" | "verify" | "verify-component" | "profiles-await",
            ..,
        ] => provenance(root, &words)?,
        ["installer-sums", directory, version] => println!(
            "{}",
            artifacts::installer_sums(&root.join(directory), version)?
        ),
        ["legacy-archives", directory, out, version, run, only @ ..] if only.len() <= 1 => {
            legacy::write(
                &root.join(directory),
                &root.join(out),
                version,
                run,
                &policy::Identity::environment()?,
                only.first().copied(),
            )?;
        }
        ["profile-notes", directory, builds, commit, tag] => print!(
            "{}",
            profile::notes(&root.join(directory), &root.join(builds), commit, tag)?
        ),
        ["android-upload", "--unsigned", dir] => mobile::handoff::send(&root.join(dir))?,
        ["android-upload", dir] => mobile::handoff::upload(&root.join(dir))?,
        ["preflight"] => mobile::handoff::preflight()?,
        ["central-await", minutes] => central::wait(root, minutes)?,
        [
            "android-assets",
            input,
            out,
            commit,
            version,
            certificate @ ..,
        ] if certificate.len() <= 1 => print!(
            "{}",
            mobile::stage(
                &root.join(input),
                &root.join(out),
                commit,
                version,
                mobile::certificate(certificate.first().copied().unwrap_or_default())?,
                &mobile::signer
            )?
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
            "usage: release resolve [EVIDENCE]|verify-run [EVIDENCE] ID|write DIR VERSION TARGET PROFILE|verify DIR VERSION TARGET RUN [PROFILE]|verify-component DIR TARGET PACKAGES VERSION|profiles-await DIR COMMIT|installer-sums DIR VERSION|profile-notes DIR BUILDS COMMIT TAG|android-assets INPUT OUT COMMIT VERSION [CERTIFICATE]|central-await MINUTES|assets DIR|pe-icon FILE...|glibc-floor MAX FILE..."
        ),
    }
    Ok(())
}

/// The commands that prove where a release's packages come from: the CI run
/// they were built in, their manifests, their engine components and the
/// client profiles they were built from.
fn provenance(root: &Path, words: &[&str]) -> Result<()> {
    match words {
        ["resolve", evidence @ ..] => println!(
            "{}",
            policy::resolve_for(
                &policy::Identity::environment()?,
                &mut policy::gh,
                policy::Evidence::parse(evidence)?
            )?
        ),
        ["verify-run", evidence @ .., run] => policy::verify_run_for(
            run,
            &policy::Identity::environment()?,
            &mut policy::gh,
            policy::Evidence::parse(evidence)?,
        )?,
        ["write", directory, version, target, profile] => artifacts::write(
            &root.join(directory),
            version,
            target,
            &env::var("GITHUB_RUN_ID")?,
            &policy::Identity::environment()?,
            profile,
        )?,
        ["verify", directory, version, target, run, profile @ ..] if profile.len() <= 1 => {
            artifacts::verify_built_in(
                &root.join(directory),
                version,
                target,
                run,
                &policy::Identity::environment()?,
                profile.first().copied(),
            )?;
        }
        ["verify-component", directory, target, packages, version] => {
            engine::verify_component(&root.join(directory), target, &root.join(packages), version)?;
        }
        ["profiles-await", directory, commit] => {
            draft::await_profiles(&root.join(directory), commit)?;
        }
        _ => bail!(
            "usage: release resolve [EVIDENCE]|verify-run [EVIDENCE] ID|write DIR VERSION TARGET PROFILE|verify DIR VERSION TARGET RUN [PROFILE]|verify-component DIR TARGET PACKAGES VERSION|profiles-await DIR COMMIT"
        ),
    }
    Ok(())
}
