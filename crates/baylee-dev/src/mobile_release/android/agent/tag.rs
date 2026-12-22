//! Whether a tag is a release.
use super::{REPO, capture, git};
use crate::mobile_release::commit;
use anyhow::{Result, ensure};
use baylee_update::Version;
use std::process::Command;

pub(super) fn verify_tag(tag: &str, version: &Version) -> Result<String> {
    let sha = git(&["rev-parse", &format!("refs/tags/{tag}^{{commit}}")])?;
    ensure!(
        git(&["cat-file", "-t", &format!("refs/tags/{tag}")])? == "tag",
        "expected an annotated release tag"
    );
    git(&[
        "merge-base",
        "--is-ancestor",
        &sha,
        "refs/remotes/origin/main",
    ])?;
    let subject = git(&["show", "-s", "--format=%s", &sha])?;
    ensure!(
        subject
            .split_once(", ")
            .map_or(subject.as_str(), |(prefix, _)| prefix)
            == format!("chore(release): {version}"),
        "unexpected release subject"
    );
    let remote = capture(Command::new("gh").args([
        "api",
        &format!("repos/{REPO}/commits/{tag}"),
        "--jq",
        ".sha",
    ]))?;
    ensure!(remote == sha && commit()? == sha, "tag or checkout moved");
    Ok(sha)
}
