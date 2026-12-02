//! Report elapsed workflow, queue, job and step times for one GitHub attempt.
use std::fmt::Write as _;

use anyhow::{Context, Result, ensure};
use serde_json::Value;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use super::policy::{gh, pages};

pub(super) fn write(repository: &str, run: &str, attempt: Option<&str>) -> Result<String> {
    let (owner, name) = repository.split_once('/').context("expected OWNER/REPO")?;
    ensure!(
        valid_part(owner) && valid_part(name),
        "invalid GitHub repository"
    );
    let run: u64 = run.parse().context("invalid workflow run ID")?;
    ensure!(run > 0, "invalid workflow run ID");
    let base = format!("repos/{repository}/actions/runs/{run}");
    let attempt = match attempt {
        Some(number) => number.parse().context("invalid attempt number")?,
        None => gh(&base)?["run_attempt"]
            .as_u64()
            .context("missing workflow attempt number")?,
    };
    ensure!(attempt > 0, "invalid attempt number");
    let path = format!("{base}/attempts/{attempt}");
    let workflow = gh(&path)?;
    let jobs = pages(&mut gh, &format!("{path}/jobs"), "jobs")?;
    report(&workflow, jobs, attempt)
}

fn valid_part(value: &str) -> bool {
    !value.is_empty()
        && !matches!(value, "." | "..")
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

fn report(workflow: &Value, mut jobs: Vec<Value>, attempt: u64) -> Result<String> {
    jobs.sort_by_cached_key(|job| std::cmp::Reverse(seconds(job, "started_at", "completed_at")));
    let mut out = String::new();
    let workflow_name = cell(&workflow["name"]);
    writeln!(out, "## {workflow_name} · attempt {attempt}")?;
    if workflow["status"] == "completed" {
        writeln!(
            out,
            "\nElapsed: {}",
            elapsed(seconds(workflow, "run_started_at", "updated_at")),
        )?;
    }
    writeln!(
        out,
        "\n| Job | Result | Queue | Runtime | Longest step |\n|---|---|---:|---:|---|"
    )?;
    for job in &jobs {
        let duration = seconds(job, "started_at", "completed_at");
        // GitHub fills started_at with created_at while the job is queued.
        let queue = match job["status"].as_str() {
            Some("in_progress" | "completed") => seconds(job, "created_at", "started_at"),
            _ => None,
        };
        let slowest = job["steps"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|step| Some((seconds(step, "started_at", "completed_at")?, step)))
            .max_by_key(|(duration, _)| *duration);
        let step = slowest.map_or_else(
            || "–".to_owned(),
            |(duration, step)| format!("{} · {}", cell(&step["name"]), elapsed(Some(duration))),
        );
        let result = job["conclusion"]
            .as_str()
            .map_or_else(|| cell(&job["status"]), |_| cell(&job["conclusion"]));
        writeln!(
            out,
            "| {} | {} | {} | {} | {} |",
            cell(&job["name"]),
            result,
            elapsed(queue),
            elapsed(duration),
            step,
        )?;
    }
    Ok(out)
}

fn seconds(item: &Value, from: &str, to: &str) -> Option<u64> {
    let timestamp = |field: &str| OffsetDateTime::parse(item[field].as_str()?, &Rfc3339).ok();
    (timestamp(to)? - timestamp(from)?)
        .whole_seconds()
        .try_into()
        .ok()
}

fn elapsed(seconds: Option<u64>) -> String {
    seconds.map_or_else(
        || "–".to_owned(),
        |seconds| {
            format!(
                "{:02}:{:02}:{:02}",
                seconds / 3600,
                seconds / 60 % 60,
                seconds % 60
            )
        },
    )
}

fn cell(value: &Value) -> String {
    value
        .as_str()
        .unwrap_or("–")
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('|', "&#124;")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::report;
    use serde_json::json;

    #[test]
    fn a_queued_job_has_no_measured_queue_time_until_it_starts() {
        let workflow = json!({"name": "release", "status": "in_progress"});
        let mut job = json!({
            "name": "Intel Mac",
            "status": "queued",
            "created_at": "2026-12-01T07:10:15Z",
            "started_at": "2026-12-01T07:10:15Z",
        });
        let queued = report(&workflow, vec![job.clone()], 1).unwrap();
        assert!(queued.contains("| Intel Mac | queued | – | – | – |"));

        job["status"] = json!("in_progress");
        job["started_at"] = json!("2026-12-01T08:13:52Z");
        let started = report(&workflow, vec![job], 1).unwrap();
        assert!(started.contains("| Intel Mac | in_progress | 01:03:37 | – | – |"));
    }
}
