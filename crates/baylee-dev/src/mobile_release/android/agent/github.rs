//! What the agent asks GitHub, all of it through the owner's signed-in `gh`.
use super::{
    children::{capture, child, run},
    releases::{candidate, is_branch},
};
use anyhow::{Context, Result, ensure};
use baylee_update::Version;
use serde_json::Value;

const REPO: &str = "AceVik/baylee";
const DRAFT: &str = "client-profiles";
pub(super) const URL: &str = "https://github.com/AceVik/baylee.git";

fn api(path: &str) -> Result<Value> {
    let json = capture(child("gh").args(["api", &format!("repos/{REPO}/{path}")]))?;
    Ok(serde_json::from_str(&json)?)
}

fn rows(answer: &Value) -> Result<&[Value]> {
    let rows = answer.as_array().context("unexpected answer from GitHub")?;
    Ok(rows)
}

pub(super) fn signed_in() -> Result<()> {
    let state = child("gh").args(["auth", "status"]).output()?;
    ensure!(state.status.success(), "run `gh auth login`");
    Ok(())
}

pub(super) fn latest(after: &Version) -> Result<Option<Version>> {
    Ok(candidate(rows(&api("releases?per_page=30")?)?, after))
}

/// The tag object, which a branch of the same name is not.
pub(super) fn tag_object(tag: &str) -> Result<String> {
    let answer = api(&format!("git/ref/tags/{tag}"))?;
    let object = answer["object"]["sha"].as_str();
    Ok(object.context("GitHub names no tag object")?.to_owned())
}

/// The files of the private draft.
pub(super) fn draft() -> Result<Vec<Value>> {
    let json = capture(child("gh").args([
        "release",
        "view",
        DRAFT,
        "--repo",
        REPO,
        "--json",
        "isDraft,assets",
    ]))?;
    let draft: Value = serde_json::from_str(&json)?;
    ensure!(draft["isDraft"] == true, "{DRAFT} is not a draft");
    Ok(rows(&draft["assets"])?.to_vec())
}

pub(super) fn record(name: &str) -> Result<Value> {
    let json = capture(child("gh").args([
        "release",
        "download",
        DRAFT,
        "--repo",
        REPO,
        "--pattern",
        name,
        "--output",
        "-",
    ]))?;
    Ok(serde_json::from_str(&json)?)
}

/// Whether a branch has the tag's name: the workflow would then be the
/// branch's, or nobody could say which.
pub(super) fn has_branch(tag: &str) -> Result<bool> {
    let answer = api(&format!("git/matching-refs/heads/{tag}"))?;
    Ok(is_branch(rows(&answer)?, tag))
}

pub(super) fn dispatch(tag: &str, certificate: &str) -> Result<()> {
    run(child("gh")
        .args(["workflow", "run", "android.yml", "--repo", REPO])
        .args(["--ref", tag, "-f"])
        .arg(format!("certificate={certificate}")))
}
