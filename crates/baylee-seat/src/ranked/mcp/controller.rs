//! What a controller is asked besides a match: a question for its model
//! (`ask`), how its plan stands (`quota`).

use super::pilot::{GaveUp, Last};
use crate::ranked::Question;
use anyhow::Context as _;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

/// How long it may take.
const ASK: Duration = Duration::from_mins(10);
/// The most of an answer that is read.
const ANSWER: u64 = 256 * 1024;

/// Runs the controller for something that is no match, in an environment of
/// its own, and answers with what it printed.
///
/// # Errors
/// [`GaveUp`] where the controller ended without an answer.
pub async fn run(
    controller: &std::path::Path,
    what: &str,
    config: &std::path::Path,
    question: Option<&Question>,
) -> anyhow::Result<String> {
    let mut child = tokio::process::Command::new(controller)
        .arg(what)
        .arg("--config")
        .arg(config)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .context("the controller could not be started")?;
    let mut input = child.stdin.take().context("the controller has no input")?;
    if let Some(question) = question {
        let mut line = serde_json::to_vec(question)?;
        line.push(b'\n');
        input.write_all(&line).await?;
    }
    drop(input);
    let output = child
        .stdout
        .take()
        .context("the controller has no output")?;
    let mut said = String::new();
    let ended = tokio::time::timeout(ASK, async {
        output.take(ANSWER).read_to_string(&mut said).await?;
        child.wait().await
    })
    .await
    .context("the controller gave no answer in time")??;
    if ended.success() {
        return Ok(said);
    }
    let last: Option<Last> = said
        .lines()
        .find_map(|line| serde_json::from_str(line).ok());
    Err(GaveUp {
        why: "the program gave no answer".to_owned(),
        cause: last.map(|last| last.stopped),
        until: last.and_then(|last| last.until),
    }
    .into())
}
