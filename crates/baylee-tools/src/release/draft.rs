//! The client profiles a version commit's run builds from (`ci.yml`, job
//! `client-profile`; `docs/releasing.md` §"The client's profile").
//!
//! Each profiled target's profile is trained at the version commit, either
//! in the run itself (`pgo (<target>)`, on a runner with a screen and a GPU,
//! while its switch is on) or by hand on such a machine, which uploads it to
//! the draft release `client-profiles` (`cargo tools pgo client --publish`).
//! `profiles-await` takes what the run trained, waits for the rest in the
//! draft, and stops with a profile of this commit for every target in one
//! directory, which the job then hands on as the artifact `client-profile`.
//!
//! The draft is visible only with write access, so the job that waits holds
//! `contents: write`; it compiles nothing and runs this program, built from
//! the same commit in a job without the token (`release-tools`), as
//! `release.yml`'s `sign` runs the signer.
use super::{artifacts::digest, policy::PROFILED_TARGETS};
use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
use std::{
    fs,
    path::Path,
    process::Command,
    time::{Duration, Instant},
};

const DRAFT: &str = "client-profiles";
/// How often the draft is read: one request a look.
const POLL: Duration = Duration::from_secs(60);
/// The longest the run waits for a profile trained by hand: five hours and
/// forty minutes, under the six hours a job on GitHub's runners may take, so
/// the wait ends with a message rather than a cancelled job. Training takes
/// 1 to 2.5 hours a target (0.3.2, 0.4.0); a re-run of the failed jobs
/// waits again.
const WAIT: Duration = Duration::from_mins(5 * 60 + 40);
/// Looks in a row the draft may fail to answer before the wait gives up.
const UNANSWERED: u32 = 10;

use crate::pgo::profile_name;

/// One asset of the draft as `gh release view --json assets` shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Asset {
    pub name: String,
    pub size: u64,
    /// `sha256:<hex>`, when GitHub has computed it.
    pub digest: Option<String>,
}

/// What the wait needs of GitHub and of time, so a test can stand in.
pub(super) trait Draft {
    /// The draft's uploaded assets.
    fn assets(&mut self) -> Result<Vec<Asset>>;
    /// Downloads the asset `name` into `dir`.
    fn download(&mut self, name: &str, dir: &Path) -> Result<()>;
    /// Waits one poll.
    fn sleep(&mut self);
    /// Whether the wait has run past its bound.
    fn expired(&self) -> bool;
}

/// The draft through the authenticated `gh` CLI (`GH_TOKEN`, `GH_REPO`).
struct Gh {
    started: Instant,
}

impl Draft for Gh {
    fn assets(&mut self) -> Result<Vec<Asset>> {
        let output = Command::new("gh")
            .args(["release", "view", DRAFT, "--json", "isDraft,assets"])
            .output()
            .context("running gh")?;
        ensure!(
            output.status.success(),
            "cannot read the draft {DRAFT}: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
        assets(&serde_json::from_slice(&output.stdout)?)
    }

    fn download(&mut self, name: &str, dir: &Path) -> Result<()> {
        let status = Command::new("gh")
            .args(["release", "download", DRAFT, "--pattern", name, "--clobber"])
            .arg("--dir")
            .arg(dir)
            .status()
            .context("running gh")?;
        ensure!(status.success(), "downloading {name} from {DRAFT} failed");
        Ok(())
    }

    fn sleep(&mut self) {
        std::thread::sleep(POLL);
    }

    fn expired(&self) -> bool {
        self.started.elapsed() > WAIT
    }
}

/// The uploaded assets of a draft's `gh release view` answer. Anything but
/// a draft is refused: the profiles are not meant for the public list.
fn assets(view: &Value) -> Result<Vec<Asset>> {
    ensure!(view["isDraft"] == true, "{DRAFT} must be a draft");
    Ok(view["assets"]
        .as_array()
        .context("the draft lists no assets")?
        .iter()
        .filter(|asset| asset["state"] == "uploaded")
        .filter_map(|asset| {
            Some(Asset {
                name: asset["name"].as_str()?.to_owned(),
                size: asset["size"].as_u64()?,
                digest: asset["digest"].as_str().map(str::to_owned),
            })
        })
        .collect())
}

/// `profiles-await DIR COMMIT`: every profiled target's profile of `commit`
/// in `dir`, taken from what the run trained there or waited for in the
/// draft.
pub(super) fn await_profiles(dir: &Path, commit: &str) -> Result<()> {
    await_with(
        dir,
        commit,
        &mut Gh {
            started: Instant::now(),
        },
    )
}

pub(super) fn await_with(dir: &Path, commit: &str, draft: &mut impl Draft) -> Result<()> {
    ensure!(
        commit.len() == 40
            && commit
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "invalid commit {commit:?}"
    );
    fs::create_dir_all(dir)?;
    let wanted: Vec<String> = PROFILED_TARGETS
        .iter()
        .map(|target| profile_name(target, commit))
        .collect();
    // What the run's own training left (`pgo (<target>)`): only this
    // commit's profiles, each a file with something in it.
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        ensure!(
            entry.file_type()?.is_file() && wanted.contains(&name),
            "{name} is no profile of this commit's targets"
        );
        ensure!(entry.metadata()?.len() > 0, "{name} is empty");
        println!("{name}: trained in this run");
    }
    let mut missing: Vec<&String> = wanted
        .iter()
        .filter(|name| !dir.join(name).is_file())
        .collect();
    if !missing.is_empty() {
        println!(
            "waiting for the draft {DRAFT} to hold {}: train each target at {commit} \
             (`cargo tools pgo client --publish`, docs/releasing.md §\"The client's profile\")",
            missing
                .iter()
                .map(|name| name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    let mut unanswered = 0;
    while !missing.is_empty() {
        // A listing GitHub did not answer, and a download that failed or
        // came short (a 502 on 100 MB, a `--clobber` re-upload racing the
        // listing), are tried again at the next look: only `UNANSWERED` of
        // them in a row end a wait that may have lasted hours.
        let trouble = match draft.assets() {
            Ok(assets) => {
                let mut trouble = None;
                for asset in assets {
                    let Some(at) = missing.iter().position(|name| **name == asset.name) else {
                        continue;
                    };
                    if asset.size == 0 {
                        continue;
                    }
                    match take(draft, &asset, dir)? {
                        Ok(()) => {
                            println!("{}: trained by hand, from the draft", asset.name);
                            missing.remove(at);
                        }
                        Err(why) => trouble = Some(why),
                    }
                }
                trouble
            }
            Err(why) => Some(why),
        };
        match trouble {
            None => unanswered = 0,
            Some(why) => {
                unanswered += 1;
                eprintln!("the draft did not answer ({unanswered}/{UNANSWERED}): {why:#}");
                if unanswered >= UNANSWERED {
                    return Err(why.context("the draft stopped answering"));
                }
            }
        }
        if missing.is_empty() {
            break;
        }
        if draft.expired() {
            bail!(
                "no profile of {commit} for {} in time; upload it and re-run the failed jobs",
                missing
                    .iter()
                    .map(|name| name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        draft.sleep();
    }
    Ok(())
}

/// Downloads one asset of the draft into `dir`. The outer error refuses the
/// profile: a whole file whose digest is not the draft's. The inner one is a
/// try to repeat: a download that failed or came short, whose leftover is
/// removed so the next try starts clean.
fn take(draft: &mut impl Draft, asset: &Asset, dir: &Path) -> Result<Result<()>> {
    let path = dir.join(&asset.name);
    let fetched = draft.download(&asset.name, dir).and_then(|()| {
        let size = fs::metadata(&path)
            .with_context(|| format!("{} was not downloaded", asset.name))?
            .len();
        ensure!(
            size == asset.size,
            "{} came {size} bytes of the draft's {}",
            asset.name,
            asset.size
        );
        Ok(())
    });
    if let Err(why) = fetched {
        let _ = fs::remove_file(&path);
        return Ok(Err(why));
    }
    if let Some(expected) = &asset.digest {
        let got = format!("sha256:{}", digest(&path)?);
        if *expected != got {
            let _ = fs::remove_file(&path);
            bail!("{} does not match the draft's digest", asset.name);
        }
    }
    Ok(Ok(()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::VecDeque;

    /// One look at the draft: its assets, by name and content.
    type Look = Result<Vec<(String, Vec<u8>)>>;

    /// A draft whose assets change from look to look.
    struct Fake {
        looks: VecDeque<Look>,
        current: Vec<(String, Vec<u8>)>,
        sleeps: usize,
        bound: usize,
        downloads: Vec<String>,
    }

    impl Fake {
        fn new(looks: Vec<Look>, bound: usize) -> Self {
            Self {
                looks: looks.into(),
                current: Vec::new(),
                sleeps: 0,
                bound,
                downloads: Vec::new(),
            }
        }
    }

    impl Draft for Fake {
        fn assets(&mut self) -> Result<Vec<Asset>> {
            if let Some(look) = self.looks.pop_front() {
                self.current = look?;
            }
            Ok(self
                .current
                .iter()
                .map(|(name, bytes)| Asset {
                    name: name.clone(),
                    size: bytes.len() as u64,
                    digest: Some(format!("sha256:{}", sha(bytes))),
                })
                .collect())
        }

        fn download(&mut self, name: &str, dir: &Path) -> Result<()> {
            let (_, bytes) = self
                .current
                .iter()
                .find(|(n, _)| n == name)
                .context("no such asset")?;
            fs::write(dir.join(name), bytes)?;
            self.downloads.push(name.to_owned());
            Ok(())
        }

        fn sleep(&mut self) {
            self.sleeps += 1;
        }

        fn expired(&self) -> bool {
            self.sleeps >= self.bound
        }
    }

    fn sha(bytes: &[u8]) -> String {
        use sha2::{Digest, Sha256};
        super::super::artifacts::hex(&Sha256::digest(bytes))
    }

    fn commit() -> String {
        "c".repeat(40)
    }

    fn asset(target: &str) -> (String, Vec<u8>) {
        (profile_name(target, &commit()), b"counts".to_vec())
    }

    #[test]
    fn a_profile_trained_in_the_run_is_kept_and_the_rest_awaited_in_the_draft() {
        let dir = tempfile::tempdir().unwrap();
        let [mac, linux, windows] = PROFILED_TARGETS;
        fs::write(dir.path().join(profile_name(mac, &commit())), b"trained").unwrap();
        // The draft holds the Linux profile at once and the Windows one two
        // looks later; another commit's is no use.
        let mut draft = Fake::new(
            vec![
                Ok(vec![
                    asset(linux),
                    (profile_name(windows, &"d".repeat(40)), b"x".to_vec()),
                ]),
                Ok(vec![asset(linux)]),
                Ok(vec![asset(linux), asset(windows)]),
            ],
            100,
        );
        await_with(dir.path(), &commit(), &mut draft).unwrap();
        assert_eq!(draft.sleeps, 2);
        assert_eq!(
            draft.downloads,
            [
                profile_name(linux, &commit()),
                profile_name(windows, &commit())
            ]
        );
        assert_eq!(
            fs::read(dir.path().join(profile_name(mac, &commit()))).unwrap(),
            b"trained",
            "the run's own profile is not replaced by the draft's"
        );
    }

    #[test]
    fn the_wait_ends_with_what_is_missing() {
        let dir = tempfile::tempdir().unwrap();
        let mut draft = Fake::new(vec![Ok(vec![asset(PROFILED_TARGETS[0])])], 3);
        let error = await_with(dir.path(), &commit(), &mut draft)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains(&profile_name(PROFILED_TARGETS[1], &commit()))
                && error.contains(&profile_name(PROFILED_TARGETS[2], &commit()))
                && !error.contains(&profile_name(PROFILED_TARGETS[0], &commit())),
            "{error}"
        );
        assert_eq!(draft.sleeps, 3);
    }

    #[test]
    fn a_draft_that_stops_answering_ends_the_wait_and_a_short_outage_does_not() {
        let all: Vec<_> = PROFILED_TARGETS.iter().map(|t| asset(t)).collect();
        let dir = tempfile::tempdir().unwrap();
        let mut looks: Vec<Result<_>> = (0..UNANSWERED - 1)
            .map(|_| Err(anyhow::anyhow!("502")))
            .collect();
        looks.push(Ok(all));
        await_with(dir.path(), &commit(), &mut Fake::new(looks, 100)).unwrap();

        let dir = tempfile::tempdir().unwrap();
        let looks = (0..UNANSWERED)
            .map(|_| Err(anyhow::anyhow!("502")))
            .collect();
        assert!(await_with(dir.path(), &commit(), &mut Fake::new(looks, 100)).is_err());
    }

    #[test]
    fn nothing_but_this_commits_profiles_lies_in_the_directory() {
        for stray in [
            profile_name(PROFILED_TARGETS[0], &"d".repeat(40)),
            profile_name("aarch64-unknown-linux-gnu", &commit()),
            "notes.txt".to_owned(),
        ] {
            let dir = tempfile::tempdir().unwrap();
            fs::write(dir.path().join(&stray), b"x").unwrap();
            let mut draft = Fake::new(vec![], 0);
            assert!(
                await_with(dir.path(), &commit(), &mut draft).is_err(),
                "{stray}"
            );
        }
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path()
                .join(profile_name(PROFILED_TARGETS[0], &commit())),
            b"",
        )
        .unwrap();
        assert!(await_with(dir.path(), &commit(), &mut Fake::new(vec![], 0)).is_err());
        assert!(await_with(dir.path(), "HEAD", &mut Fake::new(vec![], 0)).is_err());
    }

    #[test]
    fn a_profile_that_differs_from_the_drafts_digest_is_refused() {
        struct Corrupt(Fake);
        impl Draft for Corrupt {
            fn assets(&mut self) -> Result<Vec<Asset>> {
                self.0.assets()
            }
            fn download(&mut self, name: &str, dir: &Path) -> Result<()> {
                Ok(fs::write(dir.join(name), b"COUNTS")?)
            }
            fn sleep(&mut self) {}
            fn expired(&self) -> bool {
                true
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let all: Vec<_> = PROFILED_TARGETS.iter().map(|t| asset(t)).collect();
        let mut draft = Corrupt(Fake::new(vec![Ok(all)], 0));
        let error = await_with(dir.path(), &commit(), &mut draft)
            .unwrap_err()
            .to_string();
        assert!(error.contains("digest"), "{error}");
    }

    /// A draft whose downloads fail or come short as `faults` says, one a
    /// download, and then work.
    struct Flaky {
        inner: Fake,
        faults: VecDeque<&'static str>,
    }

    impl Draft for Flaky {
        fn assets(&mut self) -> Result<Vec<Asset>> {
            self.inner.assets()
        }
        fn download(&mut self, name: &str, dir: &Path) -> Result<()> {
            match self.faults.pop_front() {
                Some("fail") => anyhow::bail!("HTTP 502"),
                Some("short") => Ok(fs::write(dir.join(name), b"cou")?),
                _ => self.inner.download(name, dir),
            }
        }
        fn sleep(&mut self) {
            self.inner.sleep();
        }
        fn expired(&self) -> bool {
            self.inner.expired()
        }
    }

    /// A download that fails or comes short is a look to repeat, not the end
    /// of a wait of hours; only `UNANSWERED` troubled looks in a row end it.
    #[test]
    fn a_failed_or_short_download_is_tried_again() {
        let all =
            || -> Vec<(String, Vec<u8>)> { PROFILED_TARGETS.iter().map(|t| asset(t)).collect() };
        let dir = tempfile::tempdir().unwrap();
        let mut draft = Flaky {
            inner: Fake::new(vec![Ok(all())], 100),
            faults: VecDeque::from(["fail", "short", "short"]),
        };
        await_with(dir.path(), &commit(), &mut draft).unwrap();
        for target in PROFILED_TARGETS {
            assert_eq!(
                fs::read(dir.path().join(profile_name(target, &commit()))).unwrap(),
                b"counts"
            );
        }
        assert!(
            draft.inner.sleeps >= 1,
            "the troubled looks waited before trying again"
        );

        let dir = tempfile::tempdir().unwrap();
        let mut draft = Flaky {
            inner: Fake::new(vec![Ok(all())], 100),
            faults: std::iter::repeat_n("fail", 3 * UNANSWERED as usize).collect(),
        };
        let error = format!(
            "{:#}",
            await_with(dir.path(), &commit(), &mut draft).unwrap_err()
        );
        assert!(
            error.contains("stopped answering") && error.contains("502"),
            "{error}"
        );
        assert_eq!(
            fs::read_dir(dir.path()).unwrap().count(),
            0,
            "no partial file stays behind"
        );
    }

    #[test]
    fn only_uploaded_assets_of_a_draft_count() {
        let view = json!({"isDraft": true, "assets": [
            {"name": "a", "size": 3, "state": "uploaded", "digest": "sha256:00"},
            {"name": "b", "size": 3, "state": "starter"},
        ]});
        assert_eq!(
            assets(&view).unwrap(),
            [Asset {
                name: "a".into(),
                size: 3,
                digest: Some("sha256:00".into())
            }]
        );
        assert!(assets(&json!({"isDraft": false, "assets": []})).is_err());
    }
}
