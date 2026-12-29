//! `release central-await [MINUTES]`: waits until the live Central has the
//! revision this release links.
//!
//! Central installs its own releases. A gateway or a client published before
//! that would ask a Central that does not know its questions yet, so nothing of
//! a release goes out until `/health/release` names a commit that contains the
//! linked one. Whether it does is GitHub's to say (`compare`); Central is only
//! asked which commit it runs.

use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
use std::{
    fs,
    path::Path,
    thread,
    time::{Duration, Instant},
};

const CENTRAL: &str = "https://central.baylee.app/health/release";
/// Where the workspace says it links Central from.
const REPOSITORY: &str = "AceVik/baylee-central";
const POLL: Duration = Duration::from_mins(1);

pub(super) fn wait(root: &Path, minutes: &str) -> Result<()> {
    let minutes: u64 = minutes.parse().context("the minutes to wait")?;
    let linked = linked(&fs::read_to_string(root.join("Cargo.toml"))?)?;
    println!("this release links Central {linked}");
    let until = Instant::now() + Duration::from_mins(minutes);
    let mut said = String::new();
    loop {
        let why = match look(&linked, live, &mut super::policy::gh) {
            Ok(live) => {
                println!("the live Central runs {live}, which has it");
                return Ok(());
            }
            Err(why) => format!("{why:#}"),
        };
        if why != said {
            println!("not yet: {why}");
            said = why;
        }
        if Instant::now() >= until {
            bail!(
                "the live Central has not got {linked} within {minutes} minutes; release Central \
                 first (its docs/operations.md, \"Updates from signed packages\"), then re-run this job"
            );
        }
        thread::sleep(POLL);
    }
}

/// The one revision of Central the workspace links.
fn linked(manifest: &str) -> Result<String> {
    let mut found: Option<&str> = None;
    for line in manifest.lines() {
        let line = line.trim_start();
        if !(line.starts_with("central-api ") || line.starts_with("central-client ")) {
            continue;
        }
        let rev = line
            .split_once("rev = \"")
            .and_then(|(_, rest)| rest.split_once('"'))
            .map(|(rev, _)| rev)
            .filter(|rev| is_commit(rev))
            .with_context(|| format!("no whole revision in {line:?}"))?;
        ensure!(
            line.contains(&format!("github.com/{REPOSITORY}")),
            "Central is linked from elsewhere: {line:?}"
        );
        ensure!(
            found.is_none_or(|found| found == rev),
            "two revisions of Central are linked"
        );
        found = Some(rev);
    }
    found
        .map(str::to_owned)
        .context("Cargo.toml links no Central")
}

fn is_commit(text: &str) -> bool {
    text.len() == 40
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// The commit the live Central runs, if it contains `linked`; else why not.
fn look(
    linked: &str,
    live: impl FnOnce() -> Result<String>,
    gh: &mut impl FnMut(&str) -> Result<Value>,
) -> Result<String> {
    let live = live()?;
    let live = live.trim();
    // The answer becomes part of a path below.
    ensure!(
        is_commit(live),
        "the live Central runs a build that names no commit"
    );
    if live != linked {
        let compared = gh(&format!(
            "repos/{REPOSITORY}/compare/{linked}...{live}?per_page=1"
        ))?;
        let status = compared["status"].as_str().unwrap_or_default();
        ensure!(status == "ahead", "the live Central runs {live}, {status}");
    }
    Ok(live.to_owned())
}

fn live() -> Result<String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .into();
    agent
        .get(CENTRAL)
        .call()
        .context("asking the live Central")?
        .body_mut()
        .with_config()
        .limit(256)
        .read_to_string()
        .context("reading the live Central's answer")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    fn line(name: &str, repository: &str, rev: &str) -> String {
        format!("{name} = {{ git = \"https://github.com/{repository}.git\", rev = \"{rev}\" }}\n")
    }

    #[test]
    fn this_workspace_links_one_central() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
        assert!(is_commit(&linked(&manifest).unwrap()));
    }

    #[test]
    fn one_whole_revision_of_centrals_own_repository_is_linked() {
        let api = line("central-api", REPOSITORY, A);
        assert_eq!(linked(&api).unwrap(), A);
        assert_eq!(
            linked(&(api.clone() + &line("central-client", REPOSITORY, A))).unwrap(),
            A
        );
        for wrong in [
            String::new(),
            api + &line("central-client", REPOSITORY, B),
            line("central-api", "somebody/baylee-central", A),
            line("central-api", REPOSITORY, "main"),
            "central-api = { path = \"../central\" }\n".to_owned(),
        ] {
            assert!(linked(&wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn a_release_waits_for_a_central_that_contains_what_it_links() {
        let ask = |live: &str, status: &str| {
            let mut asked = Vec::new();
            let answer = look(A, || Ok(format!("{live}\n")), &mut |path| {
                asked.push(path.to_owned());
                Ok(json!({ "status": status }))
            });
            (answer.ok(), asked)
        };
        // The very one needs no question to GitHub.
        assert_eq!(ask(A, "behind"), (Some(A.to_owned()), vec![]));
        let (newer, asked) = ask(B, "ahead");
        assert_eq!(newer.as_deref(), Some(B));
        assert_eq!(
            asked,
            [format!("repos/{REPOSITORY}/compare/{A}...{B}?per_page=1")]
        );
        for status in ["behind", "diverged", ""] {
            assert_eq!(ask(B, status).0, None, "{status}");
        }
        // Nothing but a commit reaches GitHub's path.
        for odd in ["unreleased", "", "../../x", &B[1..], &format!("{B}/..")] {
            assert_eq!(ask(odd, "ahead"), (None, vec![]), "{odd}");
        }
    }

    #[test]
    fn a_central_that_does_not_answer_is_waited_for() {
        let silent = look(A, || bail!("404"), &mut |_| panic!("GitHub is asked"));
        assert!(silent.is_err());
    }
}
